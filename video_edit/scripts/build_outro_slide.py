#!/usr/bin/env python3
"""
Genera la tarjeta final de cierre (Outro, 1280x720 PNG) del Checkpoint 2
con el mismo estilo visual cartón-carbón/ámbar del Checkpoint 1.
"""

import functools
import http.server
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
    return "/" + p.resolve().relative_to(ROOT.resolve()).as_posix()


def outro_html() -> str:
    return f"""<!DOCTYPE html>
<html lang="es"><head><meta charset="utf-8"><style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  html, body {{
    width: 1280px; height: 720px; overflow: hidden;
    background: #08080a; color: #f4efe6;
    font-family: "DejaVu Sans", "Liberation Sans", sans-serif;
  }}
  .frame {{ position: relative; width: 1280px; height: 720px; overflow: hidden; }}
  .bg-img {{
    position: absolute; inset: -20px; width: 1320px; height: 760px;
    object-fit: cover; filter: blur(6px) brightness(0.24) saturate(1.1);
  }}
  .wash {{
    position: absolute; inset: 0;
    background:
      radial-gradient(circle at 28% 50%, rgba(220,140,50,0.22) 0%, transparent 52%),
      radial-gradient(circle at 80% 50%, rgba(190,36,28,0.18) 0%, transparent 50%),
      linear-gradient(180deg, rgba(6,6,8,0.72), rgba(4,4,6,0.92));
  }}
  .scanlines {{
    position: absolute; inset: 0;
    background: repeating-linear-gradient(to bottom, rgba(255,255,255,0.024) 0px, rgba(255,255,255,0.024) 1px, transparent 1px, transparent 4px);
  }}
  .corner {{ position: absolute; width: 44px; height: 44px; border-color: rgba(216,156,78,0.55); border-style: solid; }}
  .tl {{ top: 24px; left: 24px; border-width: 3px 0 0 3px; }}
  .tr {{ top: 24px; right: 24px; border-width: 3px 3px 0 0; }}
  .bl {{ bottom: 24px; left: 24px; border-width: 0 0 3px 3px; }}
  .br {{ bottom: 24px; right: 24px; border-width: 0 3px 3px 0; }}
  .layout {{
    position: relative; z-index: 2;
    width: 100%; height: 100%;
    display: flex; align-items: center; justify-content: center;
    gap: 60px; padding: 60px 80px;
  }}
  .logo-box {{
    width: 310px; height: 310px; border-radius: 26px; padding: 7px; flex-shrink: 0;
    background: linear-gradient(145deg, #f2b45a 0%, #6b4720 45%, #2b1d10 100%);
    box-shadow: 0 24px 60px rgba(0,0,0,0.9), 0 0 55px rgba(242,180,90,0.24);
  }}
  .logo-box img {{ width: 100%; height: 100%; border-radius: 20px; object-fit: cover; display: block; }}
  .info {{ max-width: 680px; }}
  .tag {{
    display: inline-block;
    font-family: "DejaVu Sans Mono", monospace;
    font-size: 15px; font-weight: 800; letter-spacing: 3px;
    color: #16100a; background: #f2b45a;
    padding: 6px 14px; border-radius: 5px; margin-bottom: 18px;
  }}
  h1 {{
    font-size: 62px; font-weight: 900; line-height: 1.04;
    color: #fff6e8; text-shadow: 0 6px 24px rgba(0,0,0,0.9);
    margin-bottom: 16px;
  }}
  p {{ font-size: 24px; line-height: 1.4; color: #ddd2c3; margin-bottom: 28px; }}
  p strong {{ color: #ffcb7a; }}
  .cta-row {{ display: flex; gap: 16px; flex-wrap: nowrap; }}
  .cta {{
    display: flex; align-items: center; gap: 10px;
    padding: 13px 22px; border-radius: 9px;
    font-size: 18px; font-weight: 800; white-space: nowrap;
    box-shadow: 0 10px 24px rgba(0,0,0,0.6);
  }}
  .cta.red {{ background: #c9342b; border: 1.5px solid #ff7c72; color: #fff7ef; }}
  .cta.dark {{ background: rgba(25,21,18,0.95); border: 1.5px solid rgba(242,180,90,0.58); color: #f6e7d1; }}
  .cta img {{ width: 22px; height: 22px; display: block; }}
  .foot {{
    position: absolute; bottom: 34px; left: 50%; transform: translateX(-50%); z-index: 2;
    font-family: "DejaVu Sans Mono", monospace;
    font-size: 14px; letter-spacing: 3px; color: rgba(235,215,185,0.65);
  }}
</style></head><body>
<div class="frame">
  <img class="bg-img" src="{uri(STILLS_DIR / 'still_attic.png')}">
  <div class="wash"></div>
  <div class="scanlines"></div>
  <div class="corner tl"></div><div class="corner tr"></div>
  <div class="corner bl"></div><div class="corner br"></div>
  <div class="layout">
    <div class="logo-box"><img src="{uri(LOGO_PATH)}"></div>
    <div class="info">
      <div class="tag">LA PALA · VERSIÓN 1.0</div>
      <h1>¿Te atrevés a<br>agarrarla?</h1>
      <p>Próximamente <strong>v1.1</strong>: más eventos en la ciudad, vibración real y mejoras continuas.</p>
      <div class="cta-row">
        <div class="cta red"><img src="{uri(SVG_DIR / 'icon_spade_alert.svg')}"><span>SUSCRIBITE Y DEJÁ LIKE</span></div>
        <div class="cta dark"><img src="{uri(SVG_DIR / 'icon_phone.svg')}"><span>Comentá qué le agregarías</span></div>
      </div>
    </div>
  </div>
  <div class="foot">NO TE DUERMAS A LAS 3:33 AM · HECHO 100% DESDE UN TELÉFONO</div>
</div></body></html>"""


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, format, *args):
        pass


def main():
    handler = functools.partial(QuietHandler, directory=str(ROOT))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    port = server.server_address[1]
    threading.Thread(target=server.serve_forever, daemon=True).start()

    html_path = SLIDES_DIR / "slide_06_outro.html"
    png_path = SLIDES_DIR / "slide_06_outro.png"
    html_path.write_text(outro_html(), encoding="utf-8")

    session = "pala_outro"
    try:
        subprocess.run(["playwright-cli", f"-s={session}", "open", "about:blank"], check=True)
        subprocess.run(["playwright-cli", f"-s={session}", "resize", "1280", "720"], check=True)
        subprocess.run(
            ["playwright-cli", f"-s={session}", "goto", f"http://127.0.0.1:{port}{uri(html_path)}"],
            check=True,
        )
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
    main()
