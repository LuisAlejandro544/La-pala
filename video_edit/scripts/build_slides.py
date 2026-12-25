#!/usr/bin/env python3
"""
Genera las 5 tarjetas visuales (1280x720 PNG) para la Fase 1 (Introducción)
del video editado de "La pala", usando HTML/CSS/SVG + playwright-cli.

Reutiliza imágenes reales del repositorio y capturas del video crudo
(recortando la esquina superior derecha para ocultar el botón LOG de debug).
"""

import functools
import http.server
import os
import subprocess
import threading
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SLIDES_DIR = ROOT / "video_edit" / "assets_overlays" / "slides"
STILLS_DIR = ROOT / "video_edit" / "assets_overlays" / "stills"
SVG_DIR = ROOT / "assets" / "ui" / "svg"
LOGO_PATH = ROOT / "store_assets" / "la_pala_store_logo_1024.png"

SLIDES_DIR.mkdir(parents=True, exist_ok=True)


def uri(p: Path) -> str:
    rel = p.resolve().relative_to(ROOT.resolve()).as_posix()
    return f"/{rel}"


COMMON_CSS = """
  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body {
    width: 1280px;
    height: 720px;
    overflow: hidden;
    background: #08080a;
    color: #f4efe6;
    font-family: "DejaVu Sans", "Liberation Sans", sans-serif;
    -webkit-font-smoothing: antialiased;
  }
  .frame {
    position: relative;
    width: 1280px;
    height: 720px;
    overflow: hidden;
  }
  .bg-img {
    position: absolute;
    inset: -20px;
    width: 1320px;
    height: 760px;
    object-fit: cover;
    object-position: center;
  }
  .vignette {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(ellipse at center, rgba(8,8,10,0.22) 0%, rgba(5,5,7,0.82) 72%, rgba(2,2,4,0.97) 100%);
  }
  .scanlines {
    position: absolute;
    inset: 0;
    background: repeating-linear-gradient(
      to bottom,
      rgba(255,255,255,0.025) 0px,
      rgba(255,255,255,0.025) 1px,
      transparent 1px,
      transparent 4px
    );
    pointer-events: none;
  }
  .corner {
    position: absolute;
    width: 44px;
    height: 44px;
    border-color: rgba(216,156,78,0.55);
    border-style: solid;
    pointer-events: none;
  }
  .tl { top: 24px; left: 24px; border-width: 3px 0 0 3px; }
  .tr { top: 24px; right: 24px; border-width: 3px 3px 0 0; }
  .bl { bottom: 24px; left: 24px; border-width: 0 0 3px 3px; }
  .br { bottom: 24px; right: 24px; border-width: 0 3px 3px 0; }
"""


def slide_01_hook() -> str:
    return f"""<!DOCTYPE html>
<html lang="es"><head><meta charset="utf-8"><style>{COMMON_CSS}
  .bg-img {{ filter: blur(5px) brightness(0.32) saturate(1.1); }}
  .red-wash {{
    position: absolute; inset: 0;
    background: radial-gradient(circle at 50% 42%, rgba(190,26,26,0.36) 0%, transparent 62%);
  }}
  .center {{
    position: relative; z-index: 2;
    width: 100%; height: 100%;
    display: flex; flex-direction: column;
    align-items: center; justify-content: center;
    text-align: center;
    padding: 48px;
  }}
  .clock {{
    font-family: "DejaVu Sans Mono", "Liberation Mono", monospace;
    font-size: 138px;
    font-weight: 900;
    letter-spacing: 12px;
    color: #ff3b30;
    text-shadow:
      0 0 28px rgba(255,59,48,0.85),
      0 0 70px rgba(180,0,0,0.65),
      0 6px 0 rgba(50,0,0,0.9);
    margin-bottom: 18px;
  }}
  .line {{
    width: 360px; height: 3px;
    background: linear-gradient(90deg, transparent, #e85b48, #f2b45a, #e85b48, transparent);
    margin: 6px auto 26px;
  }}
  h1 {{
    font-size: 62px;
    font-weight: 900;
    letter-spacing: 5px;
    color: #fff6ea;
    text-shadow: 0 6px 24px rgba(0,0,0,0.95);
    margin-bottom: 22px;
  }}
  .sub {{
    font-size: 26px;
    font-weight: 600;
    letter-spacing: 2px;
    color: #f0c27b;
    background: rgba(12,10,9,0.78);
    border: 1px solid rgba(240,194,123,0.45);
    padding: 12px 30px;
    border-radius: 6px;
    box-shadow: 0 10px 28px rgba(0,0,0,0.6);
  }}
  .top-tag {{
    position: absolute; top: 36px; left: 50%; transform: translateX(-50%);
    font-family: "DejaVu Sans Mono", monospace;
    font-size: 15px; letter-spacing: 4px; color: rgba(255,220,180,0.78);
  }}
</style></head><body>
<div class="frame">
  <img class="bg-img" src="{uri(STILLS_DIR / 'still_bedroom_dark.png')}">
  <div class="red-wash"></div>
  <div class="vignette"></div>
  <div class="scanlines"></div>
  <div class="corner tl"></div><div class="corner tr"></div>
  <div class="corner bl"></div><div class="corner br"></div>
  <div class="top-tag">● REC · MADRUGADA · 03:33</div>
  <div class="center">
    <div class="clock">3:33 AM</div>
    <div class="line"></div>
    <h1>TOCAN A TU PUERTA...</h1>
    <div class="sub">No abras sin saber qué dejaron afuera</div>
  </div>
</div></body></html>"""


def slide_02_title() -> str:
    return f"""<!DOCTYPE html>
<html lang="es"><head><meta charset="utf-8"><style>{COMMON_CSS}
  .frame {{
    background: radial-gradient(circle at 36% 50%, #2a1d11 0%, #100e0d 48%, #050507 100%);
  }}
  .layout {{
    position: relative; z-index: 2;
    width: 100%; height: 100%;
    display: flex; align-items: center; justify-content: center;
    gap: 64px;
    padding: 60px 76px;
  }}
  .logo-wrap {{
    position: relative;
    width: 390px; height: 390px;
    border-radius: 28px;
    padding: 8px;
    background: linear-gradient(145deg, #f2b45a 0%, #6b4720 45%, #2b1d10 100%);
    box-shadow: 0 24px 65px rgba(0,0,0,0.9), 0 0 60px rgba(242,180,90,0.28);
    flex-shrink: 0;
  }}
  .logo-wrap img {{
    width: 100%; height: 100%;
    border-radius: 22px;
    object-fit: cover;
    display: block;
  }}
  .info {{ max-width: 610px; }}
  .eyebrow {{
    font-family: "DejaVu Sans Mono", monospace;
    font-size: 16px; font-weight: 700; letter-spacing: 5px;
    color: #f2b45a; margin-bottom: 14px;
  }}
  h1 {{
    font-size: 104px;
    font-weight: 900;
    line-height: 0.96;
    letter-spacing: 3px;
    color: #fff6e8;
    text-shadow: 0 8px 0 #3a2614, 0 18px 36px rgba(0,0,0,0.85);
    margin-bottom: 20px;
  }}
  .desc {{
    font-size: 28px;
    line-height: 1.38;
    color: #dfd5c7;
    margin-bottom: 34px;
  }}
  .desc strong {{ color: #f6c470; }}
  .features {{
    display: flex; gap: 18px; flex-wrap: nowrap;
  }}
  .feat {{
    display: flex; align-items: center; gap: 10px;
    background: rgba(25,21,18,0.92);
    border: 1.5px solid rgba(216,156,78,0.45);
    border-radius: 8px;
    padding: 11px 16px;
    font-size: 16px; font-weight: 700; color: #f4eadc;
    white-space: nowrap;
    box-shadow: 0 8px 20px rgba(0,0,0,0.55);
  }}
  .feat img {{ width: 26px; height: 26px; display: block; }}
</style></head><body>
<div class="frame">
  <div class="scanlines"></div>
  <div class="corner tl"></div><div class="corner tr"></div>
  <div class="corner bl"></div><div class="corner br"></div>
  <div class="layout">
    <div class="logo-wrap">
      <img src="{uri(LOGO_PATH)}">
    </div>
    <div class="info">
      <div class="eyebrow">TERROR · COMEDIA · ANDROID</div>
      <h1>LA PALA</h1>
      <p class="desc">El juego 3D basado en el meme viral de <strong>«agarrar la pala»</strong>.</p>
      <div class="features">
        <div class="feat"><img src="{uri(SVG_DIR / 'icon_door.svg')}"><span>Casa de 3 pisos</span></div>
        <div class="feat"><img src="{uri(SVG_DIR / 'icon_spade_alert.svg')}"><span>Sustos reales</span></div>
        <div class="feat"><img src="{uri(SVG_DIR / 'icon_phone.svg')}"><span>100% español</span></div>
      </div>
    </div>
  </div>
</div></body></html>"""


def slide_03_story() -> str:
    return f"""<!DOCTYPE html>
<html lang="es"><head><meta charset="utf-8"><style>{COMMON_CSS}
  .frame {{
    background: linear-gradient(160deg, #14110f 0%, #09090c 55%, #190d0c 100%);
    padding: 46px 56px;
    display: flex; flex-direction: column; justify-content: space-between;
  }}
  .head {{ position: relative; z-index: 2; text-align: center; }}
  .eyebrow {{
    font-family: "DejaVu Sans Mono", monospace;
    font-size: 16px; letter-spacing: 5px; color: #e89b4a; margin-bottom: 8px;
  }}
  h1 {{
    font-size: 50px; font-weight: 900; letter-spacing: 2px;
    color: #fff5e6; text-shadow: 0 5px 18px rgba(0,0,0,0.85);
  }}
  .grid {{
    position: relative; z-index: 2;
    display: flex; gap: 28px; align-items: stretch; justify-content: center;
    margin: 26px 0 18px;
  }}
  .card {{
    flex: 1;
    background: #171412;
    border: 2px solid rgba(216,156,78,0.48);
    border-radius: 14px;
    overflow: hidden;
    box-shadow: 0 20px 44px rgba(0,0,0,0.85);
    display: flex; flex-direction: column;
  }}
  .card.danger {{
    border-color: rgba(232,91,72,0.72);
    box-shadow: 0 20px 44px rgba(0,0,0,0.85), 0 0 26px rgba(232,91,72,0.2);
  }}
  .shot {{
    position: relative;
    width: 100%; height: 248px;
    overflow: hidden;
    background: #000;
  }}
  /* Recorta bordes de HUD y LOG debug, centrando la acción real de cada escena */
  .shot img {{
    position: absolute;
    width: 116%; height: 132%;
    left: -8%; top: -16%;
    object-fit: cover;
    object-position: center center;
  }}
  .shot img.pos-gamer {{ left: -14%; top: -10%; width: 124%; height: 128%; object-position: right center; }}
  .shot img.pos-spade {{ left: -8%; top: -16%; width: 116%; height: 134%; object-position: center center; }}
  .shot img.pos-blackout {{ left: -6%; top: -14%; width: 118%; height: 132%; object-position: center center; }}
  .num {{
    position: absolute; top: 12px; left: 12px;
    background: rgba(12,10,9,0.9);
    border: 1px solid rgba(242,180,90,0.75);
    color: #f6c470;
    font-family: "DejaVu Sans Mono", monospace;
    font-size: 13px; font-weight: 800; letter-spacing: 2px;
    padding: 5px 10px; border-radius: 4px;
  }}
  .card.danger .num {{ border-color: #ff6054; color: #ff8c82; }}
  .body {{
    padding: 18px 20px 22px;
    flex: 1;
    display: flex; flex-direction: column; gap: 6px;
  }}
  .body h2 {{
    font-size: 25px; font-weight: 900; color: #fff6e8;
    display: flex; align-items: center; gap: 10px;
  }}
  .body h2 img {{ width: 24px; height: 24px; flex-shrink: 0; }}
  .body p {{
    font-size: 18px; line-height: 1.38; color: #cbbfae;
  }}
  .foot {{
    position: relative; z-index: 2;
    text-align: center;
    font-size: 20px; font-weight: 700; color: #e8c99a;
    letter-spacing: 1px;
  }}
</style></head><body>
<div class="frame">
  <div class="scanlines"></div>
  <div class="corner tl"></div><div class="corner tr"></div>
  <div class="corner bl"></div><div class="corner br"></div>
  <div class="head">
    <div class="eyebrow">LA HISTORIA EN 3 SEGUNDOS</div>
    <h1>¿QUÉ TE ESPERA ADENTRO?</h1>
  </div>
  <div class="grid">
    <div class="card">
      <div class="shot">
        <img class="pos-gamer" src="{uri(STILLS_DIR / 'still_gamer.png')}">
        <div class="num">01 · INICIO</div>
      </div>
      <div class="body">
        <h2><img src="{uri(SVG_DIR / 'icon_door.svg')}">Tu cuarto gamer</h2>
        <p>En directo a las 3:33 AM con PC RGB y banquito de plástico.</p>
      </div>
    </div>
    <div class="card danger">
      <div class="shot">
        <img class="pos-spade" src="{uri(STILLS_DIR / 'still_spade.png')}">
        <div class="num">02 · REVELACIÓN</div>
      </div>
      <div class="body">
        <h2><img src="{uri(SVG_DIR / 'icon_spade_alert.svg')}">¡Es una pala!</h2>
        <p>Abrís la caja en la cocina y luego suena tu celular...</p>
      </div>
    </div>
    <div class="card danger">
      <div class="shot">
        <img class="pos-blackout" src="{uri(STILLS_DIR / 'still_blackout.png')}">
        <div class="num">03 · PERSECUCIÓN</div>
      </div>
      <div class="body">
        <h2><img src="{uri(SVG_DIR / 'icon_window.svg')}">Solicitud de Empleo</h2>
        <p>Se corta la luz y te persigue hasta que saltás por la ventana.</p>
      </div>
    </div>
  </div>
  <div class="foot">¡Y después te espera una ciudad entera a oscuras + un ático escondido!</div>
</div></body></html>"""


def slide_04_phase() -> str:
    return f"""<!DOCTYPE html>
<html lang="es"><head><meta charset="utf-8"><style>{COMMON_CSS}
  .frame {{
    background: radial-gradient(circle at 75% 30%, #241911 0%, #0e0d0d 55%, #070709 100%);
    padding: 52px 68px;
    display: flex; align-items: center; justify-content: space-between;
    gap: 50px;
  }}
  .photo-col {{
    position: relative; z-index: 2;
    width: 470px; flex-shrink: 0;
  }}
  .polaroid {{
    background: #1b1714;
    border: 2px solid #c99249;
    border-radius: 14px;
    padding: 14px 14px 20px;
    box-shadow: 0 26px 56px rgba(0,0,0,0.9);
    transform: rotate(-2deg);
  }}
  .polaroid-img {{
    position: relative;
    width: 100%; height: 300px;
    overflow: hidden; border-radius: 8px; background: #000;
  }}
  .polaroid-img img {{
    position: absolute;
    width: 132%; height: 132%;
    left: -13%; top: -15%;
    object-fit: cover;
  }}
  .polaroid-cap {{
    margin-top: 14px;
    display: flex; justify-content: space-between; align-items: center;
    font-family: "DejaVu Sans Mono", monospace;
    font-size: 16px; font-weight: 700; color: #f0c27b;
    padding: 0 4px;
  }}
  .stamp {{
    display: inline-block;
    background: #c9342b;
    color: #fff6ed;
    font-size: 14px; font-weight: 900; letter-spacing: 2px;
    padding: 6px 12px; border-radius: 4px;
    transform: rotate(2deg);
    box-shadow: 0 6px 16px rgba(0,0,0,0.6);
  }}
  .info-col {{
    position: relative; z-index: 2;
    flex: 1;
  }}
  .badge {{
    display: inline-block;
    font-family: "DejaVu Sans Mono", monospace;
    font-size: 15px; font-weight: 800; letter-spacing: 3px;
    color: #16100a;
    background: #f2b45a;
    padding: 6px 14px; border-radius: 5px;
    margin-bottom: 16px;
  }}
  h1 {{
    font-size: 54px; font-weight: 900; color: #fff6e8;
    line-height: 1.04; margin-bottom: 24px;
  }}
  .rows {{ display: flex; flex-direction: column; gap: 13px; }}
  .row {{
    display: flex; align-items: center; justify-content: space-between;
    background: rgba(25,21,18,0.88);
    border-left: 4px solid #e09a43;
    border-radius: 6px;
    padding: 13px 18px;
  }}
  .row.highlight {{
    border-left-color: #ff5b4f;
    background: rgba(54,20,18,0.72);
  }}
  .k {{
    font-family: "DejaVu Sans Mono", monospace;
    font-size: 15px; font-weight: 700; color: #b8aa98;
    letter-spacing: 1px;
  }}
  .v {{
    font-size: 20px; font-weight: 800; color: #fff5e6;
    text-align: right;
  }}
  .row.highlight .v {{ color: #ffca80; }}
</style></head><body>
<div class="frame">
  <div class="scanlines"></div>
  <div class="corner tl"></div><div class="corner tr"></div>
  <div class="corner bl"></div><div class="corner br"></div>
  <div class="photo-col">
    <div class="polaroid">
      <div class="polaroid-img">
        <img src="{uri(STILLS_DIR / 'still_horde.png')}">
      </div>
      <div class="polaroid-cap">
        <span>CAPTURA REAL · v1.0</span>
        <span class="stamp">EN DESARROLLO</span>
      </div>
    </div>
  </div>
  <div class="info-col">
    <div class="badge">ESTADO DEL PROYECTO</div>
    <h1>Versión 1.0<br>ya jugable</h1>
    <div class="rows">
      <div class="row">
        <span class="k">PLATAFORMA</span>
        <span class="v">Android 10+ · 64 bits · Vulkan 1.1</span>
      </div>
      <div class="row">
        <span class="k">MOTOR PROPIO</span>
        <span class="v">Rust + Lua 5.5 + SVG 2</span>
      </div>
      <div class="row highlight">
        <span class="k">DESARROLLO</span>
        <span class="v">100% desde un teléfono</span>
      </div>
      <div class="row">
        <span class="k">PRÓXIMA FASE (v1.1)</span>
        <span class="v">Más ciudad, vibración y eventos</span>
      </div>
    </div>
  </div>
</div></body></html>"""


def slide_05_start() -> str:
    return f"""<!DOCTYPE html>
<html lang="es"><head><meta charset="utf-8"><style>{COMMON_CSS}
  .bg-img {{ filter: blur(3px) brightness(0.28) saturate(1.2); }}
  .glow {{
    position: absolute; inset: 0;
    background: radial-gradient(circle at center, rgba(220,130,45,0.22) 0%, transparent 60%);
  }}
  .center {{
    position: relative; z-index: 2;
    width: 100%; height: 100%;
    display: flex; flex-direction: column;
    align-items: center; justify-content: center;
    text-align: center;
  }}
  .cp {{
    font-family: "DejaVu Sans Mono", monospace;
    font-size: 16px; letter-spacing: 5px;
    color: #f2b45a;
    border: 1px solid rgba(242,180,90,0.5);
    padding: 7px 18px; border-radius: 4px;
    background: rgba(12,10,8,0.8);
    margin-bottom: 24px;
  }}
  h1 {{
    font-size: 74px; font-weight: 900; letter-spacing: 4px;
    color: #fff6e8;
    text-shadow: 0 8px 30px rgba(0,0,0,0.95), 0 0 40px rgba(242,180,90,0.3);
    margin-bottom: 18px;
  }}
  p {{
    font-size: 28px; color: #dfd4c3; font-weight: 600;
    letter-spacing: 1px;
  }}
  .bar {{
    margin-top: 32px;
    width: 240px; height: 5px; border-radius: 3px;
    background: linear-gradient(90deg, #ff3b30, #f2b45a);
  }}
</style></head><body>
<div class="frame">
  <img class="bg-img" src="{uri(STILLS_DIR / 'still_attic.png')}">
  <div class="glow"></div>
  <div class="vignette"></div>
  <div class="scanlines"></div>
  <div class="corner tl"></div><div class="corner tr"></div>
  <div class="corner bl"></div><div class="corner br"></div>
  <div class="center">
    <div class="cp">PARTE 1 · EL COMIENZO</div>
    <h1>QUE EMPIECE<br>LA PARTIDA</h1>
    <p>Apagá las luces y subí el volumen...</p>
    <div class="bar"></div>
  </div>
</div></body></html>"""


SLIDES = [
    ("slide_01_hook", slide_01_hook),
    ("slide_02_title", slide_02_title),
    ("slide_03_story", slide_03_story),
    ("slide_04_phase", slide_04_phase),
    ("slide_05_start", slide_05_start),
]


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, format, *args):
        pass


def render_with_playwright():
    # Servidor local temporal en loopback para evitar el bloqueo de file:// en playwright-cli.
    handler = functools.partial(QuietHandler, directory=str(ROOT))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    port = server.server_address[1]
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()

    session = "pala_slides"
    try:
        subprocess.run(["playwright-cli", f"-s={session}", "open", "about:blank"], check=True)
        subprocess.run(["playwright-cli", f"-s={session}", "resize", "1280", "720"], check=True)
        for name, fn in SLIDES:
            html_path = SLIDES_DIR / f"{name}.html"
            png_path = SLIDES_DIR / f"{name}.png"
            html_path.write_text(fn(), encoding="utf-8")
            url = f"http://127.0.0.1:{port}{uri(html_path)}"
            subprocess.run(["playwright-cli", f"-s={session}", "goto", url], check=True)
            subprocess.run(
                ["playwright-cli", f"-s={session}", "screenshot", f"--filename={png_path}"],
                check=True,
            )
            print(f"[OK] {png_path.name} ({png_path.stat().st_size // 1024} KB)")
    finally:
        subprocess.run(["playwright-cli", f"-s={session}", "close"], check=False)
        server.shutdown()
        server.server_close()


if __name__ == "__main__":
    render_with_playwright()
