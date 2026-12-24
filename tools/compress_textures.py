"""Compresor offline de texturas PNG -> KTX1 (ASTC / ETC2) para Android Vulkan 1.1.

Propósito:
    Convertir las texturas de ``assets/textures/`` a formato nativo de GPU
    (por defecto **ASTC 6x6 SRGB** para albedos y **ASTC 4x4 UNORM** para
    mapas normales ``*_n`` y metallic-roughness ``*_mr``), con cadena completa
    de mipmaps pre-horneada dentro de contenedores estándar **KTX1** (``.ktx``)
    en ``assets/textures_gpu/``.

Ventajas en Android (arm64-v8a / Vulkan 1.1):
    - 4x a 9x menos VRAM y ancho de banda de muestreo que RGBA8.
    - Sin decodificación PNG ni generación de mipmaps por blit al arrancar.
    - Compatible con ``astcenc`` (Arm ASTC Encoder, Apache-2.0) y respaldo
      opcional ETC2 vía ``toktx`` (KTX-Software, Apache-2.0).

Uso:
    python3 tools/compress_textures.py --format astc
    python3 tools/compress_textures.py --format astc --optional
    python3 tools/compress_textures.py --format etc2
"""

from __future__ import annotations

import argparse
import json
import math
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import zlib
from typing import Dict, List, Optional, Tuple

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Constantes Khronos KTX1
KTX1_MAGIC = b"\xabKTX 11\xbb\r\n\x1a\n"
GL_RGBA = 0x1908

GL_COMPRESSED_RGBA_ASTC_4x4_KHR = 0x93B0
GL_COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR = 0x93D0
GL_COMPRESSED_RGBA_ASTC_6x6_KHR = 0x93B4
GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR = 0x93D4
GL_COMPRESSED_RGBA8_ETC2_EAC = 0x9278
GL_COMPRESSED_SRGB8_ALPHA8_ETC2_EAC = 0x9279

ASTC_FILE_MAGIC = b"\x13\xab\xa1\x5c"


# ---------------------------------------------------------------------------
# Lectura / escritura PNG mínima en Python stdlib (sin dependencias externas)
# ---------------------------------------------------------------------------

def _paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def load_png_rgba(path: str) -> Tuple[int, int, bytearray]:
    """Lee un PNG de 8 bits (RGB/RGBA/Gray/GrayAlpha, no entrelazado) a RGBA8."""
    with open(path, "rb") as f:
        data = f.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"PNG inválido: {path}")

    pos = 8
    width = height = bit_depth = color_type = interlace = 0
    idat = bytearray()
    while pos < len(data):
        length = struct.unpack_from(">I", data, pos)[0]
        ctype = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if ctype == b"IHDR":
            width, height, bit_depth, color_type, _comp, _filt, interlace = struct.unpack(">IIBBBBB", chunk)
        elif ctype == b"IDAT":
            idat.extend(chunk)
        elif ctype == b"IEND":
            break

    if bit_depth != 8 or interlace != 0:
        raise ValueError(f"Solo se soportan PNG 8-bit sin entrelazado ({path}: depth={bit_depth}, interlace={interlace})")

    channels_map = {0: 1, 2: 3, 4: 2, 6: 4}
    if color_type not in channels_map:
        raise ValueError(f"Tipo de color PNG no soportado ({color_type}) en {path}")
    bpp = channels_map[color_type]
    stride = width * bpp
    raw = zlib.decompress(bytes(idat))

    recon = bytearray(height * stride)
    src = 0
    for y in range(height):
        flt = raw[src]
        src += 1
        row_out = y * stride
        prev_out = (y - 1) * stride
        for x in range(stride):
            val = raw[src + x]
            left = recon[row_out + x - bpp] if x >= bpp else 0
            up = recon[prev_out + x] if y > 0 else 0
            ul = recon[prev_out + x - bpp] if (y > 0 and x >= bpp) else 0
            if flt == 0:
                out = val
            elif flt == 1:
                out = (val + left) & 0xFF
            elif flt == 2:
                out = (val + up) & 0xFF
            elif flt == 3:
                out = (val + ((left + up) >> 1)) & 0xFF
            elif flt == 4:
                out = (val + _paeth(left, up, ul)) & 0xFF
            else:
                raise ValueError(f"Filtro PNG desconocido {flt} en {path}")
            recon[row_out + x] = out
        src += stride

    rgba = bytearray(width * height * 4)
    if bpp == 4:
        rgba[:] = recon
    elif bpp == 3:
        di = 0
        for si in range(0, len(recon), 3):
            rgba[di] = recon[si]
            rgba[di + 1] = recon[si + 1]
            rgba[di + 2] = recon[si + 2]
            rgba[di + 3] = 255
            di += 4
    elif bpp == 2:
        di = 0
        for si in range(0, len(recon), 2):
            v = recon[si]
            rgba[di] = v
            rgba[di + 1] = v
            rgba[di + 2] = v
            rgba[di + 3] = recon[si + 1]
            di += 4
    else:
        di = 0
        for v in recon:
            rgba[di] = v
            rgba[di + 1] = v
            rgba[di + 2] = v
            rgba[di + 3] = 255
            di += 4
    return width, height, rgba


def _png_chunk(ctype: bytes, payload: bytes) -> bytes:
    crc = zlib.crc32(ctype + payload) & 0xFFFFFFFF
    return struct.pack(">I", len(payload)) + ctype + payload + struct.pack(">I", crc)


def save_png_rgba(path: str, width: int, height: int, rgba: bytes | bytearray) -> None:
    """Guarda un buffer RGBA8 como PNG válido sin dependencias externas."""
    stride = width * 4
    raw = bytearray((stride + 1) * height)
    dst = 0
    for y in range(height):
        raw[dst] = 0
        dst += 1
        src = y * stride
        raw[dst : dst + stride] = rgba[src : src + stride]
        dst += stride
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=1)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n")
        f.write(_png_chunk(b"IHDR", ihdr))
        f.write(_png_chunk(b"IDAT", idat))
        f.write(_png_chunk(b"IEND", b""))


# ---------------------------------------------------------------------------
# Generación de mipmaps (lineal para sRGB, renormalizado para normal maps)
# ---------------------------------------------------------------------------

def _srgb_to_lin(u: int) -> float:
    x = u / 255.0
    return x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4


def _lin_to_srgb(x: float) -> int:
    x = 0.0 if x < 0.0 else (1.0 if x > 1.0 else x)
    s = x * 12.92 if x <= 0.0031308 else 1.055 * (x ** (1.0 / 2.4)) - 0.055
    return int(round(s * 255.0))


_SRGB_TO_LIN = [_srgb_to_lin(i) for i in range(256)]


def downsample_mip(
    w: int, h: int, rgba: bytearray, kind: str
) -> Tuple[int, int, bytearray]:
    """Reduce un nivel mip a la mitad respetando espacio de color o vectores normales."""
    nw = max(1, w // 2)
    nh = max(1, h // 2)
    out = bytearray(nw * nh * 4)

    for y in range(nh):
        y0 = min(h - 1, y * 2)
        y1 = min(h - 1, y0 + 1)
        for x in range(nw):
            x0 = min(w - 1, x * 2)
            x1 = min(w - 1, x0 + 1)
            idxs = (
                (y0 * w + x0) * 4,
                (y0 * w + x1) * 4,
                (y1 * w + x0) * 4,
                (y1 * w + x1) * 4,
            )
            di = (y * nw + x) * 4
            if kind == "albedo":
                r = sum(_SRGB_TO_LIN[rgba[i]] for i in idxs) * 0.25
                g = sum(_SRGB_TO_LIN[rgba[i + 1]] for i in idxs) * 0.25
                b = sum(_SRGB_TO_LIN[rgba[i + 2]] for i in idxs) * 0.25
                a = sum(rgba[i + 3] for i in idxs) * 0.25
                out[di] = _lin_to_srgb(r)
                out[di + 1] = _lin_to_srgb(g)
                out[di + 2] = _lin_to_srgb(b)
                out[di + 3] = int(round(a))
            elif kind == "normal":
                nx = sum((rgba[i] / 127.5) - 1.0 for i in idxs) * 0.25
                ny = sum((rgba[i + 1] / 127.5) - 1.0 for i in idxs) * 0.25
                nz = sum((rgba[i + 2] / 127.5) - 1.0 for i in idxs) * 0.25
                ln = math.sqrt(nx * nx + ny * ny + nz * nz)
                if ln > 1e-6:
                    nx /= ln
                    ny /= ln
                    nz /= ln
                else:
                    nx, ny, nz = 0.0, 0.0, 1.0
                out[di] = max(0, min(255, int(round((nx * 0.5 + 0.5) * 255.0))))
                out[di + 1] = max(0, min(255, int(round((ny * 0.5 + 0.5) * 255.0))))
                out[di + 2] = max(0, min(255, int(round((nz * 0.5 + 0.5) * 255.0))))
                out[di + 3] = 255
            else:
                out[di] = (rgba[idxs[0]] + rgba[idxs[1]] + rgba[idxs[2]] + rgba[idxs[3]]) >> 2
                out[di + 1] = (rgba[idxs[0] + 1] + rgba[idxs[1] + 1] + rgba[idxs[2] + 1] + rgba[idxs[3] + 1]) >> 2
                out[di + 2] = (rgba[idxs[0] + 2] + rgba[idxs[1] + 2] + rgba[idxs[2] + 2] + rgba[idxs[3] + 2]) >> 2
                out[di + 3] = (rgba[idxs[0] + 3] + rgba[idxs[1] + 3] + rgba[idxs[2] + 3] + rgba[idxs[3] + 3]) >> 2
    return nw, nh, out


def classify_texture(stem: str) -> str:
    if stem.endswith("_n"):
        return "normal"
    if stem.endswith("_mr"):
        return "mr"
    return "albedo"


# ---------------------------------------------------------------------------
# Escritor estándar KTX1 (compatible con nuestro loader Rust en engine/src/assets/ktx.rs)
# ---------------------------------------------------------------------------

def write_ktx1(
    out_path: str,
    gl_internal_format: int,
    width: int,
    height: int,
    mip_payloads: List[bytes],
) -> None:
    """Empaqueta una cadena de mipmaps comprimidos en un archivo KTX1 little-endian."""
    header = KTX1_MAGIC + struct.pack(
        "<13I",
        0x04030201,            # endianness (little-endian)
        0,                     # glType (comprimido)
        1,                     # glTypeSize
        0,                     # glFormat (comprimido)
        gl_internal_format,    # glInternalFormat
        GL_RGBA,               # glBaseInternalFormat
        width,                 # pixelWidth
        height,                # pixelHeight
        0,                     # pixelDepth (2D)
        0,                     # numberOfArrayElements
        1,                     # numberOfFaces
        len(mip_payloads),     # numberOfMipmapLevels
        0,                     # bytesOfKeyValueData
    )
    assert len(header) == 64
    with open(out_path, "wb") as f:
        f.write(header)
        for blob in mip_payloads:
            f.write(struct.pack("<I", len(blob)))
            f.write(blob)
            rem = len(blob) % 4
            if rem:
                f.write(b"\x00" * (4 - rem))


# ---------------------------------------------------------------------------
# Invocación de codificadores ASTC (`astcenc`) / ETC2 (`toktx`)
# ---------------------------------------------------------------------------

def find_astcenc() -> Optional[str]:
    for cand in (
        "astcenc",
        "astcenc-avx2",
        "astcenc-sse4.1",
        "astcenc-sse2",
        "astcenc-neon",
    ):
        found = shutil.which(cand)
        if found:
            return found
    return None


def encode_astc_ktx(
    astcenc_bin: str,
    src_png: str,
    out_ktx: str,
    kind: str,
    tmp_dir: str,
    quality: str,
) -> Dict[str, object]:
    """Codifica un PNG + todos sus mipmaps a KTX1 ASTC (6x6 sRGB o 4x4 lineal)."""
    w, h, rgba = load_png_rgba(src_png)
    if kind == "albedo":
        bx, by = 6, 6
        mode_flag = "-cs"
        gl_fmt = GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR
        vk_name = "ASTC_6x6_SRGB"
    else:
        # Importante: usar -cl (no -normal) para conservar canales RGB estándar en normal maps.
        bx, by = 4, 4
        mode_flag = "-cl"
        gl_fmt = GL_COMPRESSED_RGBA_ASTC_4x4_KHR
        vk_name = "ASTC_4x4_UNORM"

    mip_payloads: List[bytes] = []
    cw, ch, cur = w, h, rgba
    level = 0
    while True:
        mip_png = os.path.join(tmp_dir, f"mip_{level}.png")
        mip_astc = os.path.join(tmp_dir, f"mip_{level}.astc")
        if level == 0:
            mip_png = src_png
        else:
            save_png_rgba(mip_png, cw, ch, cur)

        cmd = [astcenc_bin, mode_flag, mip_png, mip_astc, f"{bx}x{by}", f"-{quality}", "-silent"]
        res = subprocess.run(cmd, capture_output=True, text=True)
        if res.returncode != 0:
            raise RuntimeError(
                f"astcenc falló en {src_png} (mip {level}, {cw}x{ch}): {res.stderr.strip() or res.stdout.strip()}"
            )
        with open(mip_astc, "rb") as af:
            raw_astc = af.read()
        if len(raw_astc) < 16 or raw_astc[:4] != ASTC_FILE_MAGIC:
            raise RuntimeError(f"Archivo .astc inválido generado para {src_png} mip {level}")
        payload = raw_astc[16:]
        expected = ((cw + bx - 1) // bx) * ((ch + by - 1) // by) * 16
        if len(payload) != expected:
            raise RuntimeError(
                f"Tamaño ASTC inesperado en {src_png} mip {level}: {len(payload)} != {expected}"
            )
        mip_payloads.append(payload)

        if cw == 1 and ch == 1:
            break
        cw, ch, cur = downsample_mip(cw, ch, cur, kind)
        level += 1

    write_ktx1(out_ktx, gl_fmt, w, h, mip_payloads)
    return {
        "file": os.path.basename(out_ktx),
        "format": vk_name,
        "kind": kind,
        "width": w,
        "height": h,
        "mip_levels": len(mip_payloads),
        "bytes": os.path.getsize(out_ktx),
    }


def encode_etc2_ktx(
    toktx_bin: str,
    src_png: str,
    out_ktx: str,
    kind: str,
) -> Dict[str, object]:
    """Alternativa ETC2 RGBA8 usando `toktx` (KTX-Software) generando mipmaps offline."""
    w, h, _ = load_png_rgba(src_png)
    color_flag = ["--srgb"] if kind == "albedo" else ["--linear"]
    cmd = [
        toktx_bin,
        "--genmipmap",
        "--target_type",
        "RGBA",
        *color_flag,
        "--encode",
        "etc1s",
        out_ktx,
        src_png,
    ]
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(
            f"toktx falló en {src_png}: {res.stderr.strip() or res.stdout.strip()}"
        )
    vk_name = "ETC2_R8G8B8A8_SRGB" if kind == "albedo" else "ETC2_R8G8B8A8_UNORM"
    return {
        "file": os.path.basename(out_ktx),
        "format": vk_name,
        "kind": kind,
        "width": w,
        "height": h,
        "bytes": os.path.getsize(out_ktx),
    }


def main() -> None:
    parser = argparse.ArgumentParser(description="Comprime texturas PNG a KTX1 GPU (ASTC/ETC2).")
    parser.add_argument("--format", choices=("astc", "etc2"), default="astc")
    parser.add_argument("--quality", choices=("fastest", "fast", "medium", "thorough"), default="medium")
    parser.add_argument("--optional", action="store_true", help="No falla si el codificador externo no está instalado.")
    parser.add_argument("--input-dir", default=os.path.join(ROOT, "assets", "textures"))
    parser.add_argument("--output-dir", default=os.path.join(ROOT, "assets", "textures_gpu"))
    args = parser.parse_args()

    if not os.path.isdir(args.input_dir):
        msg = f"Directorio de entrada inexistente: {args.input_dir}"
        if args.optional:
            print(f"[gpu-tex] Omitido: {msg}")
            return
        raise SystemExit(msg)

    pngs = sorted(fn for fn in os.listdir(args.input_dir) if fn.lower().endswith(".png"))
    if not pngs:
        print("[gpu-tex] No hay archivos PNG para comprimir.")
        return

    fmt = args.format
    astcenc_bin = find_astcenc() if fmt == "astc" else None
    toktx_bin = shutil.which("toktx") if fmt == "etc2" else None

    if fmt == "astc" and not astcenc_bin:
        msg = "No se encontró 'astcenc' en PATH (instala ARM-software/astc-encoder)."
        if args.optional:
            print(f"[gpu-tex] Omitido: {msg}")
            return
        raise SystemExit(msg)
    if fmt == "etc2" and not toktx_bin:
        msg = "No se encontró 'toktx' en PATH (instala KTX-Software)."
        if args.optional:
            print(f"[gpu-tex] Omitido: {msg}")
            return
        raise SystemExit(msg)

    os.makedirs(args.output_dir, exist_ok=True)
    # Limpia KTX previos para evitar archivos obsoletos
    for old in os.listdir(args.output_dir):
        if old.endswith(".ktx"):
            os.remove(os.path.join(args.output_dir, old))

    src_total = 0
    dst_total = 0
    entries: Dict[str, Dict[str, object]] = {}

    with tempfile.TemporaryDirectory(prefix="pala_ktx_") as tmp_dir:
        for fn in pngs:
            stem = os.path.splitext(fn)[0]
            kind = classify_texture(stem)
            src_png = os.path.join(args.input_dir, fn)
            out_ktx = os.path.join(args.output_dir, f"{stem}.ktx")
            src_total += os.path.getsize(src_png)

            if fmt == "astc":
                info = encode_astc_ktx(astcenc_bin, src_png, out_ktx, kind, tmp_dir, args.quality)  # type: ignore[arg-type]
            else:
                info = encode_etc2_ktx(toktx_bin, src_png, out_ktx, kind)  # type: ignore[arg-type]

            dst_total += int(info["bytes"])
            entries[stem] = info

    manifest_path = os.path.join(args.output_dir, "manifest.json")
    with open(manifest_path, "w", encoding="utf-8") as mf:
        json.dump(
            {
                "format": fmt,
                "count": len(entries),
                "source_png_bytes": src_total,
                "compressed_ktx_bytes": dst_total,
                "textures": entries,
            },
            mf,
            indent=2,
            ensure_ascii=False,
        )

    print(
        f"[gpu-tex] {len(entries)} texturas comprimidas a {fmt.upper()} KTX1 "
        f"({src_total / 1024:.1f} KB PNG -> {dst_total / 1024:.1f} KB KTX con mipmaps)."
    )


if __name__ == "__main__":
    main()
