"""Elimina únicamente los assets 3D regenerables para mantener liviano el repositorio.

Propósito:
    Borrar los artefactos generados por ``tools/build_assets.py`` (modelos 3D,
    texturas PNG y el manifiesto de escena) una vez terminadas las pruebas y
    previews locales, evitando sobrecargar el repositorio y el explorador de
    archivos. Los workflows de GitHub Actions (``android-build.yml`` y
    ``android-release.yml``) vuelven a ejecutar ``tools/build_assets.py`` antes
    de compilar el APK, por lo que no se pierde ningún recurso.

Garantía de seguridad:
    Nunca toca ``assets/audio/`` (grabaciones CC0 reales y ``LICENSES.txt``),
    ``assets/ui/`` (Lua, SVG, textos y atlas de fuente) ni ``tools/``.
"""

from __future__ import annotations

import os
import shutil

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Rutas regenerables por tools/build_assets.py (relativas a la raíz del proyecto).
# Se incluyen .glb, .obj, .mtl (dentro de assets/models/), PNGs (assets/textures/)
# y el manifiesto JSON de escena.
TARGET_DIRS = (
    os.path.join("assets", "models"),
    os.path.join("assets", "textures"),
    os.path.join("assets", "textures_gpu"),
)
TARGET_FILES = (
    os.path.join("assets", "scene_manifest.json"),
    os.path.join("assets", "game_pack.tar.zst"),
)


def dir_stats(path: str) -> tuple[int, int]:
    """Cuenta archivos y bytes totales dentro de un directorio."""
    file_count = 0
    total_bytes = 0
    for dirpath, _dirnames, filenames in os.walk(path):
        for name in filenames:
            full = os.path.join(dirpath, name)
            try:
                total_bytes += os.path.getsize(full)
                file_count += 1
            except OSError:
                pass
    return file_count, total_bytes


def clean_generated_assets() -> tuple[int, int]:
    """Borra las carpetas y archivos regenerables y devuelve (archivos, bytes)."""
    removed_files = 0
    freed_bytes = 0

    for rel_dir in TARGET_DIRS:
        abs_dir = os.path.join(ROOT, rel_dir)
        if os.path.isdir(abs_dir):
            count, size = dir_stats(abs_dir)
            shutil.rmtree(abs_dir)
            removed_files += count
            freed_bytes += size
            print(f"[limpieza] Eliminado directorio {rel_dir}/ ({count} archivos, {size / (1024 * 1024):.2f} MB)")
        elif os.path.exists(abs_dir):
            size = os.path.getsize(abs_dir)
            os.remove(abs_dir)
            removed_files += 1
            freed_bytes += size
            print(f"[limpieza] Eliminado archivo inesperado {rel_dir} ({size / 1024:.1f} KB)")

    for rel_file in TARGET_FILES:
        abs_file = os.path.join(ROOT, rel_file)
        if os.path.isfile(abs_file):
            size = os.path.getsize(abs_file)
            os.remove(abs_file)
            removed_files += 1
            freed_bytes += size
            print(f"[limpieza] Eliminado {rel_file} ({size / 1024:.1f} KB)")

    return removed_files, freed_bytes


def main() -> None:
    """Punto de entrada CLI."""
    removed_files, freed_bytes = clean_generated_assets()
    if removed_files == 0:
        print("[limpieza] No había assets 3D regenerables para eliminar.")
    else:
        print(
            f"[limpieza] Listo: {removed_files} archivos eliminados "
            f"({freed_bytes / (1024 * 1024):.2f} MB liberados). "
            "assets/audio/ y assets/ui/ permanecen intactos."
        )


if __name__ == "__main__":
    main()
