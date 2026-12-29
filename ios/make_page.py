"""Puts the game page for the app together: python3 ios/make_page.py SOURCE WASM OUT"""
import pathlib, sys, shutil, glob, os
sys.path.insert(0, str(pathlib.Path(__file__).parent / "page")); import privacy
S, W, O = map(pathlib.Path, sys.argv[1:4]); P = pathlib.Path(__file__).parent / "page"
shutil.rmtree(O, ignore_errors=True); O.mkdir(parents=True)
C = os.environ.get("CARGO_HOME", str(pathlib.Path.home() / ".cargo"))
f = lambda p: pathlib.Path(sorted(glob.glob(f"{C}/registry/src/*/{p}"))[0]).read_text("utf-8")
js = f("miniquad-0.4.11/js/gl.js") + f("quad-snd-0.2.8/js/audio.js") + (S / "web/bridge.js").read_text("utf-8")
js = js.replace('alert("Cant initialize', 'console.warn("Cant initialize').replace('gl = canvas.getContext("webgl2");', 'gl = canvas.getContext("webgl2"); if (gl === null) return init_webgl(1);')
(O / "game.js").write_text(js + (P / "end.js").read_text("utf-8"), "utf-8")
shutil.copy(P / "app.js", O / "app.js"); shutil.copy(W, O / "game.wasm"); shutil.copy(S / "web/img/baloo2.woff2", O / "baloo2.woff2")
text = privacy.body("Please use the contact on the App Store page of this game (\"App Support\").", "Vui lòng dùng liên hệ trên trang App Store của game này (mục \"Hỗ trợ ứng dụng\").")
(O / "index.html").write_text(f"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no,viewport-fit=cover"><title>The Beagle Game</title>
<style>
@font-face{{font-family:B;src:url(baloo2.woff2)}}
*{{-webkit-tap-highlight-color:transparent}}
html,body{{margin:0;height:100%;background:#4b3f63;overflow:hidden;-webkit-user-select:none;user-select:none;-webkit-touch-callout:none}}
#stage{{position:fixed;inset:0;box-sizing:border-box}}
@media (orientation:portrait){{#stage{{padding:env(safe-area-inset-top,0) 0 env(safe-area-inset-bottom,0)}}}}
#glcanvas{{display:block;width:100%;height:100%;outline:none;touch-action:none;opacity:0;transition:opacity .4s}}
.ready #glcanvas{{opacity:1}}
.wait{{position:fixed;inset:0;display:grid;place-items:center}}.ready .wait{{display:none}}
.wait i{{width:44px;height:44px;border-radius:50%;border:6px solid #fff3;border-top-color:#ffd23f;animation:r 1s linear infinite}}@keyframes r{{to{{transform:rotate(1turn)}}}}
#privacy{{position:fixed;inset:0;overflow:auto;-webkit-overflow-scrolling:touch;background:#fff7e3;color:#3b2a38;font:17px/1.5 -apple-system,sans-serif;padding:calc(env(safe-area-inset-top,0px) + 16px) max(20px,env(safe-area-inset-right)) calc(env(safe-area-inset-bottom,0px) + 40px) max(20px,env(safe-area-inset-left))}}
#privacy[hidden]{{display:none}}#privacy>*{{max-width:680px;margin-left:auto;margin-right:auto}}
#privacy h1{{font-size:28px;line-height:1.2;margin:28px 0 4px}}#privacy h2{{font-size:19px;margin:22px 0 2px}}#privacy p,#privacy ul{{margin:4px 0}}.d{{color:#7a6573}}.big{{font-weight:600;font-size:19px}}
.bk{{position:sticky;top:0;text-align:right}}#back{{width:52px;height:52px;border:0;border-radius:50%;background:#ffd23f;color:#3b2a38;font:700 26px/1 -apple-system}}
</style></head>
<body class="beagle" data-game="beagle-game" data-wasm="game.wasm">
<div id="stage"><canvas id="glcanvas" tabindex="1"></canvas></div><div class="wait"><i></i></div><button id="play" hidden></button>
<div id="privacy" hidden><div class="bk"><button id="back" aria-label="Back">✕</button></div>{text}</div>
<script src="app.js"></script><script src="game.js"></script></body></html>
""", "utf-8")
print(sum(p.stat().st_size for p in O.iterdir()) // 1024, "KB")
