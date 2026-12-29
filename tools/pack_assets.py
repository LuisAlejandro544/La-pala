"""Empaquetador sólido `.tar.zst` para modelos 3D (`.glb`) y audios (`.wav`, `.ogg`).

Propósito:
    Agrupa todos los archivos `assets/models/*.glb` y `assets/audio/**/*.{wav,ogg}` en un
    único archivo sólido `assets/game_pack.tar.zst` comprimido con Zstandard en
    un solo frame, para reducir el tamaño del APK Android y evitar que los `.glb`
    y `.wav` queden sueltos dentro del paquete.

Uso:
    python3 tools/pack_assets.py
    python3 tools/pack_assets.py --level 19 --output assets/game_pack.tar.zst

Requisitos:
    Usa la librería Python `zstandard` (BSD-3-Clause) si está instalada, o el
    binario `zstd` (BSD) disponible en el sistema (p. ej. en GitHub Actions).
    No modifica ni borra los archivos originales `.glb` ni `.wav`.
"""

from __future__ import annotations

import argparse
import io
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS_DIR = os.path.join(ROOT, "assets")
DEFAULT_OUTPUT = os.path.join(ASSETS_DIR, "game_pack.tar.zst")

# Empaquetamos .glb (models/) y .wav/.ogg (audio/, incl. voices/*.ogg Opus), conservando
# LICENSES.txt, scene_manifest.json, textures_gpu/*.ktx y ui/* sin cambios fuera del paquete.
PACK_SPECS = (
    ("models", ".glb"),
    ("audio", ".wav"),
    ("audio", ".ogg"),
)


def collect_pack_entries(assets_dir: str = ASSETS_DIR) -> list[tuple[str, str]]:
    """Devuelve pares ordenados `(ruta_en_tar, ruta_absoluta)` de `.glb` y `.wav` (recursivo)."""
    entries: list[tuple[str, str]] = []
    for subdir, ext in PACK_SPECS:
        folder = os.path.join(assets_dir, subdir)
        if not os.path.isdir(folder):
            continue
        for dirpath, dirnames, filenames in os.walk(folder):
            dirnames.sort()
            for name in sorted(filenames):
                if not name.lower().endswith(ext):
                    continue
                full_path = os.path.join(dirpath, name)
                if os.path.isfile(full_path):
                    rel = os.path.relpath(full_path, assets_dir).replace(os.sep, "/")
                    entries.append((rel, full_path))
    entries.sort(key=lambda item: item[0])
    return entries


def build_tar_bytes(entries: list[tuple[str, str]]) -> tuple[bytes, int]:
    """Construye un archivo TAR reproducible en memoria y devuelve `(tar_bytes, raw_bytes)`."""
    if not entries:
        raise ValueError("No se encontraron archivos .glb ni .wav para empaquetar.")

    buf = io.BytesIO()
    raw_bytes = 0
    # Usamos formato USTAR/PAX estándar y metadatos normalizados para builds reproducibles.
    with tarfile.open(fileobj=buf, mode="w", format=tarfile.PAX_FORMAT) as tf:
        for arcname, full_path in entries:
            with open(full_path, "rb") as f:
                data = f.read()
            raw_bytes += len(data)
            info = tarfile.TarInfo(name=arcname)
            info.size = len(data)
            info.mode = 0o644
            info.mtime = 0
            info.uid = 0
            info.gid = 0
            info.uname = ""
            info.gname = ""
            tf.addfile(info, io.BytesIO(data))
    return buf.getvalue(), raw_bytes


def compress_zstd_single_frame(tar_bytes: bytes, level: int) -> tuple[bytes, str]:
    """Comprime bytes TAR en un único frame Zstandard compatible con `ruzstd::StreamingDecoder`.

    Intenta primero con el paquete Python `zstandard` y, si no está disponible,
    recurre al binario `zstd` en modo monohilo (`-T1`) para garantizar un solo frame.
    """
    try:
        import zstandard  # type: ignore[import-not-found]

        cctx = zstandard.ZstdCompressor(
            level=level,
            threads=0,
            write_content_size=True,
            write_checksum=True,
        )
        return cctx.compress(tar_bytes), f"python-zstandard (nivel {level})"
    except ImportError:
        pass

    zstd_bin = shutil.which("zstd")
    if zstd_bin is None:
        raise RuntimeError(
            "Se requiere el paquete Python 'zstandard' o el binario 'zstd' en PATH "
            "para generar assets/game_pack.tar.zst."
        )

    proc = subprocess.run(
        [zstd_bin, "-q", f"-{level}", "-T1", "--check", "-c"],
        input=tar_bytes,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=False,
    )
    if proc.returncode != 0:
        err = proc.stderr.decode("utf-8", errors="replace").strip()
        raise RuntimeError(f"Falló zstd al comprimir (código {proc.returncode}): {err}")
    return proc.stdout, f"zstd CLI -T1 (nivel {level})"


def write_pack_atomic(output_path: str, data: bytes) -> None:
    """Escribe el archivo `.tar.zst` de forma atómica usando un temporal en el mismo directorio."""
    out_dir = os.path.dirname(os.path.abspath(output_path))
    os.makedirs(out_dir, exist_ok=True)
    fd, tmp_path = tempfile.mkstemp(prefix=".game_pack_", suffix=".tmp", dir=out_dir)
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(data)
        os.replace(tmp_path, output_path)
    except Exception:
        if os.path.exists(tmp_path):
            os.remove(tmp_path)
        raise


def pack_game_assets(
    assets_dir: str = ASSETS_DIR,
    output_path: str = DEFAULT_OUTPUT,
    level: int = 19,
) -> tuple[int, int, int, str]:
    """Empaqueta `.glb` y `.wav` en `output_path` y devuelve `(cantidad, raw_bytes, zst_bytes, backend)`."""
    if not (1 <= level <= 19):
        raise ValueError(f"Nivel Zstd fuera de rango (1..19): {level}")
    entries = collect_pack_entries(assets_dir)
    glb_count = sum(1 for name, _ in entries if name.endswith(".glb"))
    wav_count = sum(1 for name, _ in entries if name.endswith(".wav"))
    if glb_count == 0:
        print(
            "[pack] Aviso: no se encontraron modelos .glb en assets/models/ "
            "(ejecuta tools/build_assets.py primero).",
            file=sys.stderr,
        )
    if wav_count == 0:
        print(
            "[pack] Aviso: no se encontraron audios .wav en assets/audio/.",
            file=sys.stderr,
        )

    tar_bytes, raw_bytes = build_tar_bytes(entries)
    zst_bytes, backend = compress_zstd_single_frame(tar_bytes, level=level)
    write_pack_atomic(output_path, zst_bytes)
    return len(entries), raw_bytes, len(zst_bytes), backend


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Empaqueta assets/models/*.glb y assets/audio/*.wav en assets/game_pack.tar.zst."
    )
    parser.add_argument(
        "--output",
        default=DEFAULT_OUTPUT,
        help="Ruta de salida del paquete .tar.zst (por defecto: assets/game_pack.tar.zst).",
    )
    parser.add_argument(
        "--level",
        type=int,
        default=19,
        help="Nivel de compresión Zstandard (1..19, por defecto: 19).",
    )
    args = parser.parse_args()

    count, raw_bytes, zst_bytes, backend = pack_game_assets(
        assets_dir=ASSETS_DIR,
        output_path=args.output,
        level=args.level,
    )
    ratio = (1.0 - (zst_bytes / raw_bytes)) * 100.0 if raw_bytes > 0 else 0.0
    print(
        f"[pack] {args.output}: {count} archivos empaquetados con {backend} | "
        f"original={raw_bytes / (1024 * 1024):.2f} MB -> "
        f"comprimido={zst_bytes / (1024 * 1024):.2f} MB (ahorro {ratio:.1f}%)"
    )


if __name__ == "__main__":
    main()
