#!/usr/bin/env python3
"""Writes the web pages of the games. Usage: make_pages.py OUT_FOLDER
Texts in EN, VN, ES and 中文 are here. The Beagle Game speaks ten languages, the other games English and Vietnamese.
GAMES=beagle-game python3 make_pages.py OUT makes a folder with this one game only (index.html = the game)."""
import html, json, os, pathlib, re, shutil, sys

VERSION = "1.1.0"
HERE = pathlib.Path(__file__).parent
OUT = pathlib.Path(sys.argv[1])
E = html.escape
LANGS = [("en", "EN"), ("vn", "VN"), ("es", "ES"), ("zh", "中文")]

COMMON = {
    "en": dict(play="Play", wait="Getting the game ready…", turn="Turn your phone sideways for a bigger picture", back="All games", site="pureeye.art", ask="Name of this beagle:", dl="Download"),
    "vn": dict(play="Chơi", wait="Đang chuẩn bị trò chơi…", turn="Xoay ngang điện thoại để hình to hơn", back="Tất cả trò chơi", site="pureeye.art", ask="Tên của chú beagle này:", dl="Tải về"),
    "es": dict(play="Jugar", wait="Preparando el juego…", turn="Gira el teléfono para ver más grande", back="Todos los juegos", site="pureeye.art", ask="Nombre de este beagle:", dl="Descargar"),
    "zh": dict(play="开始", wait="正在准备游戏…", turn="把手机横过来，画面更大", back="所有游戏", site="pureeye.art", ask="这只比格犬的名字：", dl="下载"),
}
OFFLINE = {
    "en": dict(oh="Play without internet", osave="Saving the game on this device…", ook="Saved on this device. It works without internet now.", ono="This browser cannot save the game. Please try Safari or Chrome.", oios="On iPhone and iPad", oi1="In Safari, tap Share (the square with the arrow). If you don’t see it, tap ••• first.", oi2="Choose “Add to Home Screen”, then “Add”.", oi3="Open the game once from its new picture while you have internet. When it says “Saved”, it also plays in airplane mode.", inst="Install on this device", okeep="Keep it on my iPhone or iPad"),
    "vn": dict(oh="Chơi khi không có mạng", osave="Đang lưu trò chơi vào máy…", ook="Đã lưu vào máy. Giờ chơi được khi không có mạng.", ono="Trình duyệt này không lưu được trò chơi. Hãy thử Safari hoặc Chrome.", oios="Trên iPhone và iPad", oi1="Trong Safari, bấm Chia sẻ (hình vuông có mũi tên). Nếu không thấy, bấm ••• trước.", oi2="Chọn “Thêm vào MH chính”, rồi bấm “Thêm”.", oi3="Mở trò chơi một lần từ biểu tượng mới khi còn mạng. Khi thấy chữ “Đã lưu”, bạn chơi được cả ở chế độ máy bay.", inst="Cài vào máy này", okeep="Lưu vào iPhone hoặc iPad"),
    "es": dict(oh="Juega sin internet", osave="Guardando el juego en este dispositivo…", ook="Guardado en este dispositivo. Ya funciona sin internet.", ono="Este navegador no puede guardar el juego. Prueba con Safari o Chrome.", oios="En iPhone y iPad", oi1="En Safari, toca Compartir (el cuadrado con la flecha). Si no lo ves, toca antes •••.", oi2="Elige “Añadir a pantalla de inicio” y luego “Añadir”.", oi3="Abre el juego una vez desde su nuevo icono mientras tengas internet. Cuando diga “Guardado”, funciona también en modo avión.", inst="Instalar en este dispositivo", okeep="Guardarlo en mi iPhone o iPad"),
    "zh": dict(oh="离线也能玩", osave="正在把游戏保存到本机…", ook="已保存到本机，现在没有网络也能玩。", ono="此浏览器无法保存游戏，请用 Safari 或 Chrome。", oios="在 iPhone 和 iPad 上", oi1="在 Safari 中点“分享”（带箭头的方框）。如果没看到，请先点 •••。", oi2="选择“添加到主屏幕”，再点“添加”。", oi3="趁有网络时，从新图标打开一次游戏。看到“已保存”后，飞行模式下也能玩。", inst="安装到本机", okeep="保存到我的 iPhone 或 iPad"),
}
for _l in COMMON:
    COMMON[_l].update(OFFLINE[_l])
FLOWER3D = "https://github.com/PureEye108/seven-flowers-3d"
BEAGLE = "https://github.com/PureEye108/beagle-game"  # downloads of The Beagle Game are on GitHub
GAMES = {
    # its own project (Z:\\software\\Cartoon Games\\Seven Flowers 3D): web/make.py there writes seven-flowers-3d.html and .bin; here is only its card
    "beagle-game": dict(cls="beagle", wasm="BeagleGame", c="#ffd9a8", t={
        "en": dict(name="The Beagle Game", lead="Snoopy, Joy, Winnie, Jenny and Puppy. Five beagles, twelve games, one family.", h1="Choose a dog. Each one has its own game. In seven more, all five play together.", h2="On a computer: arrow keys or mouse. On a phone: hold it upright and use the round pad, or turn it sideways.", h3="Be kind on the way: share, cuddle, help. New friends move in with you.", short="Steal sausages with Winnie, guard with Snoopy, cuddle with Joy, fly with Jenny and run with Puppy. 360 levels."),
        "vn": dict(name="Gia Đình Beagle", lead="Snoopy, Joy, Winnie, Jenny và Puppy. Năm chú beagle, mười hai trò chơi, một gia đình.", h1="Chọn một chú cún. Mỗi chú có trò chơi riêng. Thêm bảy trò cả năm cùng chơi.", h2="Trên máy tính: phím mũi tên hoặc chuột. Trên điện thoại: cứ cầm dọc và dùng nút tròn, hoặc xoay ngang.", h3="Hãy tử tế trên đường đi: chia sẻ, ôm ấp, giúp đỡ. Bạn mới sẽ dọn về ở cùng.", short="Trộm xúc xích với Winnie, canh gác với Snoopy, ôm ấp với Joy, bay với Jenny và chạy với Puppy. 360 màn."),
        "es": dict(name="The Beagle Game", lead="Snoopy, Joy, Winnie, Jenny y Puppy. Cinco beagles, doce juegos, una familia.", h1="Elige un perro. Cada uno tiene su juego. En otros siete juegan los cinco juntos.", h2="En el ordenador: flechas o ratón. En el teléfono: sujétalo en vertical y usa el mando redondo, o gíralo.", h3="Sé amable por el camino: comparte, abraza, ayuda. Los nuevos amigos se mudan contigo.", short="Roba salchichas con Winnie, vigila con Snoopy, abraza con Joy, vuela con Jenny y corre con Puppy. 360 niveles."),
        "zh": dict(name="The Beagle Game", lead="Snoopy、Joy、Winnie、Jenny 和 Puppy。五只比格犬，十二个游戏，一个家。", h1="选一只狗狗。每只都有自己的游戏，另有七个五只一起玩的游戏。", h2="电脑：方向键或鼠标。手机：竖着拿，用圆形按钮；也可以横过来玩。", h3="一路上要友善：分享、拥抱、帮助。新朋友会搬来一起住。", short="和 Winnie 偷香肠，和 Snoopy 守护家人，和 Joy 拥抱，和 Jenny 飞翔，和 Puppy 奔跑。共 360 关。"),
    }),
}
HOME = {
    "en": dict(title="Games · Pure Eye", h="Little cartoon games", sub="Four small games I made. Free, no ads. Play here, or take them with you.", get="Take the games with you", getp="The Beagle Game is one download. Sausage Heist, Little Wind and Snail Mail come together in another. They all work without internet.", pack="Three games",
               win="Windows", winp="Unpack the folder and double-click a game. If Windows shows a blue warning, press “More info”, then “Run anyway”.",
               andr="Android phone and tablet", andrp="Open the file and allow the installation from your browser when Android asks.",
               mac="Mac", macp="Intel and Apple chip. Not signed: the first time, open System Settings, Privacy & Security, and press “Open Anyway”. For the other games: Safari, File, “Add to Dock”.", ios="iPhone, iPad", iosp="No download needed. Open a game in Safari, press Share, then “Add to Home Screen”. Open it once with internet, then it also works offline.",
               lin="Linux", linp="Unpack and start a game. Needs a desktop with OpenGL.", inst="Install from this browser", foot="Made in Rust by Phùng Quang Hưng"),
    "vn": dict(title="Trò chơi · Pure Eye", h="Trò chơi hoạt hình nho nhỏ", sub="Bốn trò chơi nhỏ tôi làm. Miễn phí, không quảng cáo. Chơi ngay ở đây, hoặc tải về máy.", get="Tải trò chơi về máy", getp="Gia Đình Beagle là một bản tải riêng. Vụ Trộm Xúc Xích, Làn Gió Nhỏ và Ốc Sên Đưa Thư nằm chung trong một bản khác. Tất cả chơi được khi không có mạng.", pack="Ba trò chơi",
               win="Windows", winp="Giải nén rồi bấm đúp vào trò chơi. Nếu Windows hiện cảnh báo màu xanh, bấm “More info” rồi “Run anyway”.",
               andr="Điện thoại và máy tính bảng Android", andrp="Mở file vừa tải và cho phép cài đặt từ trình duyệt khi Android hỏi.",
               mac="Mac", macp="Cho máy Intel và chip Apple. Chưa có chữ ký: lần đầu, mở Cài đặt hệ thống, Quyền riêng tư & Bảo mật, rồi bấm “Vẫn mở”. Các trò khác: Safari, Tệp, “Thêm vào Dock”.", ios="iPhone, iPad", iosp="Không cần tải. Mở một trò chơi bằng Safari, bấm Chia sẻ rồi “Thêm vào MH chính”. Mở một lần khi có mạng, sau đó chơi được khi không có mạng.",
               lin="Linux", linp="Giải nén rồi chạy trò chơi. Cần máy có màn hình và OpenGL.", inst="Cài từ trình duyệt này", foot="Làm bằng Rust bởi Phùng Quang Hưng"),
    "es": dict(title="Juegos · Pure Eye", h="Pequeños juegos de dibujos", sub="Cuatro juegos que hice yo. Gratis y sin anuncios. Juega aquí o llévatelos.", get="Llévate los juegos", getp="The Beagle Game va en una descarga. Sausage Heist, Little Wind y Snail Mail van juntos en otra. Todos funcionan sin internet.", pack="Tres juegos",
               win="Windows", winp="Descomprime la carpeta y haz doble clic en un juego. Si Windows muestra un aviso azul, pulsa “Más información” y “Ejecutar de todas formas”.",
               andr="Teléfono y tableta Android", andrp="Abre el archivo y permite la instalación desde el navegador cuando Android lo pida.",
               mac="Mac", macp="Intel y chip de Apple. Sin firma: la primera vez abre Ajustes del Sistema, Privacidad y seguridad, y pulsa “Abrir igualmente”. Para los otros juegos: Safari, Archivo, “Añadir al Dock”.", ios="iPhone, iPad", iosp="No hace falta descargar. Abre un juego en Safari, pulsa Compartir y “Añadir a pantalla de inicio”. Ábrelo una vez con internet y después funciona sin conexión.",
               lin="Linux", linp="Descomprime y abre un juego. Necesita escritorio con OpenGL.", inst="Instalar desde este navegador", foot="Hecho en Rust por Phùng Quang Hưng"),
    "zh": dict(title="游戏 · Pure Eye", h="卡通小游戏", sub="我做的四个小游戏。免费，无广告。可以在这里玩，也可以下载。", get="把游戏带走", getp="The Beagle Game 单独下载。Sausage Heist、Little Wind 和 Snail Mail 在另一个下载包里。都不需要网络。", pack="三个游戏",
               win="Windows", winp="解压后双击游戏。如果 Windows 出现蓝色提示，请点“更多信息”，再点“仍要运行”。",
               andr="Android 手机和平板", andrp="打开文件，Android 询问时允许从浏览器安装。",
               mac="Mac", macp="支持 Intel 和 Apple 芯片。未签名：第一次请打开“系统设置”的“隐私与安全性”，点“仍要打开”。其他游戏：Safari，文件，“添加到程序坞”。", ios="iPhone、iPad", iosp="不用下载。用 Safari 打开一个游戏，点“分享”，再点“添加到主屏幕”。联网打开一次后，离线也能玩。",
               lin="Linux", linp="解压后运行游戏。需要支持 OpenGL 的桌面。", inst="从此浏览器安装", foot="由 Phùng Quang Hưng 用 Rust 制作"),
}

# Only these games are on the pages.
LIVE = os.environ.get("GAMES", "beagle-game").split(",")
GAMES = {k: v for k, v in GAMES.items() if k in LIVE}
NUM = {"en": {1: "one", 2: "two", 3: "three", 4: "four", 5: "five", 6: "six"}, "vn": {1: "một", 2: "hai", 3: "ba", 4: "bốn", 5: "năm", 6: "sáu"}, "es": {1: "un", 2: "dos", 3: "tres", 4: "cuatro", 5: "cinco", 6: "seis"}, "zh": {1: "一", 2: "两", 3: "三", 4: "四", 5: "五", 6: "六"}}
for _l, _h in HOME.items():
    _n = NUM[_l][len(GAMES)]
    for _k in ("sub", "getp"):
        _h[_k] = _h[_k].replace(NUM[_l][4].capitalize(), _n.capitalize()).replace(NUM[_l][4], _n)
SOURCE = "https://github.com/PureEye108/cartoon-games"


ONE = len(GAMES) == 1


def head(title, desc, pic, path, cls, game=""):
    # some games have their own icon and name on the home screen
    icon, man, short = {"beagle": ("beagle", "beagle.json", "Beagle Game"), "flower": ("flower", "flower.json", "Seven Flowers")}.get(cls, ("icon", "manifest.json", "Cartoon Games"))
    url = f"https://pureeye.art/games/{path}"
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>{E(title)}</title>
<meta name="description" content="{E(desc)}">
<link rel="canonical" href="{url}">
<meta property="og:type" content="website"><meta property="og:url" content="{url}">
<meta property="og:title" content="{E(title)}"><meta property="og:description" content="{E(desc)}">
<meta property="og:image" content="https://pureeye.art/games/img/{pic}"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="750">
<meta name="twitter:card" content="summary_large_image">
<meta name="theme-color" content="#332130">
<meta name="mobile-web-app-capable" content="yes"><meta name="apple-mobile-web-app-capable" content="yes"><meta name="apple-mobile-web-app-title" content="{short}">
<meta name="apple-mobile-web-app-status-bar-style" content="black-translucent">
<link rel="manifest" href="{man}"><link rel="icon" href="img/{icon}-192.png"><link rel="apple-touch-icon" href="img/{icon}-180.png">
<link rel="stylesheet" href="games.css?v={VERSION}">
</head>
<body class="{cls}"{game}>
"""


def bar(back):
    b = "".join(f'<button type="button" data-lang="{l}">{n}</button>' for l, n in LANGS)
    return f'<header class="bar">{back}<div class="lang" role="group" aria-label="Language">{b}</div></header>\n'


def words(d):
    return '<script type="application/json" id="words">' + json.dumps(d, ensure_ascii=False).replace("</", "<\\/") + "</script>\n"


OUT.mkdir(parents=True, exist_ok=True)
for path, g in GAMES.items():
    if g.get("own"):
        continue
    t = g["t"]
    d = {l: {**COMMON[l], **t[l], "title": t[l]["name"] + " · Pure Eye"} for l in COMMON}
    for l in d:
        d[l].pop("short")
    en = {**COMMON["en"], **t["en"]}
    title = f'{t["en"]["name"]} · {t["vn"]["name"]}'
    desc = f'{t["en"]["short"]} {t["vn"]["short"]}'
    li = "".join(f'<li data-t="h{i}">{E(en[f"h{i}"])}</li>' for i in (1, 2, 3))
    s = head(title, desc, g["cls"] + ".jpg", path, g["cls"], f' data-game="{path}" data-wasm="wasm/{g["wasm"]}.wasm?v={VERSION}"')
    s += bar('<a class="web" href="https://pureeye.art/games/">← pureeye.art</a>' if ONE else '<a href="./">← <span data-t="back">All games</span></a>')
    dl = BEAGLE + "/releases/latest" if ONE else "./#download"
    off = "".join(f'<li data-t="oi{i}">{E(en[f"oi{i}"])}</li>' for i in (1, 2, 3))
    s += f"""<main class="start">
<img class="shot" src="img/{g['cls']}.webp" width="1200" height="750" alt="{E(en['name'])}" data-alt="name">
<div>
<h1 data-t="name">{E(en['name'])}</h1>
<p class="lead" data-t="lead">{E(en['lead'])}</p>
<div class="go"><button type="button" class="btn big" id="play" data-t="play">Play</button>{'' if g['cls'] == 'flower' else f'<a class="btn soft web" href="{dl}" data-t="dl">Download</a>'}<a class="btn soft web" id="keep" href="#offline" data-t="okeep" hidden>{E(en['okeep'])}</a></div>
<ul class="how">{li}</ul>
</div>
<section class="offline web" id="offline"><h2 data-t="oh">{E(en['oh'])}</h2>
<p id="saved" role="status"><i></i><span data-t="osave">{E(en['osave'])}</span></p>
<button type="button" class="btn soft" id="install" data-t="inst" hidden>{E(en['inst'])}</button>
<details id="ios"><summary data-t="oios">{E(en['oios'])}</summary><ol>{off}</ol></details></section>
</main>
<div id="stage"><canvas id="glcanvas" tabindex="1"></canvas><div class="wait"><div><i></i><span data-t="wait">{E(en['wait'])}</span></div></div><div class="turn" data-t="turn">{E(en['turn'])}</div></div>
"""
    s += words(d) + f'<script src="page.js?v={VERSION}"></script>\n<script src="play.js?v={VERSION}"></script>\n</body>\n</html>\n'
    (OUT / f"{path}.html").write_text(s, encoding="utf-8")
    if ONE:
        (OUT / "index.html").write_text(s, encoding="utf-8")

d = {l: dict(HOME[l], site=COMMON[l]["site"], play=COMMON[l]["play"], dl=COMMON[l]["dl"]) for l in HOME}
for path, g in GAMES.items():
    for l in d:
        d[l]["n_" + g["cls"]] = g["t"][l]["name"]
        d[l]["s_" + g["cls"]] = g["t"][l]["short"]
en = d["en"]
cards = "".join(f"""<a class="card" style="--c:{g['c']}" href="{p}"><img src="img/{g['cls']}.webp" width="1200" height="750" alt=""><div><h2 data-t="n_{g['cls']}">{E(en['n_' + g['cls']])}</h2><p data-t="s_{g['cls']}">{E(en['s_' + g['cls']])}</p><span class="btn soft" data-t="play">Play</span></div></a>
""" for p, g in GAMES.items())


def size(f):
    p = OUT / "download" / f
    return f" · {p.stat().st_size / 1e6:.1f} MB" if p.exists() else ""


def row(k, *links):
    b = ""
    for n, f in links:
        if f.startswith("Seven"):
            b += f'<a class="btn soft" href="{FLOWER3D}/releases/latest{'' if 'Mac' in f else '/download/' + f}"><span data-t="n_flower3d">The Valley of Seven Flowers 3D</span>{n}</a>'
        elif f.startswith("Beagle"):
            b += f'<a class="btn soft beagle-dl" href="{BEAGLE}/releases/latest/download/{f}"><span data-t="n_beagle">The Beagle Game</span>{n}</a>'
        else:
            b += f'<a class="btn soft" href="download/{f}" download><span data-t="pack">Three games</span>{n}{size(f)}</a>'
    if not links:
        b = f'<button type="button" class="btn soft" id="install" data-t="inst" hidden>{E(en["inst"])}</button>'
    return f'<div class="row"><div><h3 data-t="{k}">{E(en[k])}</h3><p data-t="{k}p">{E(en[k + "p"])}</p></div><div class="btns">{b}</div></div>\n'


s = head("Little cartoon games · Trò chơi hoạt hình nho nhỏ", HOME["en"]["sub"] + " " + HOME["vn"]["sub"], "beagle.jpg", "", "home")
s += bar('<a class="web" href="/software/#g-games">← pureeye.art</a>')
s += f"""<main>
<div class="top"><h1 data-t="h">{E(en['h'])}</h1><p data-t="sub">{E(en['sub'])}</p></div>
<div class="cards">
{cards}</div>
<section class="get web" id="download"><h2 data-t="get">{E(en['get'])}</h2><p data-t="getp">{E(en['getp'])}</p>
<div class="rows">
{row('ios')}{row('andr', ('', 'Beagle-Game-Android.apk'), ('', 'Cartoon-Games-Android.apk'))}{row('win', ('', 'Seven-Flowers-3D-Windows.zip'), ('', 'Beagle-Game-Windows.zip'), ('', 'Cartoon-Games-Windows.zip'))}{row('mac', ('', 'Seven-Flowers-3D-Mac.zip'), ('', 'Beagle-Game-Mac.zip'))}{row('lin', (' · x64', 'Seven-Flowers-3D-Linux-x64.tar.gz'), (' · ARM64', 'Seven-Flowers-3D-Linux-arm64.tar.gz'), (' · x64', 'Beagle-Game-Linux-x64.tar.gz'), (' · ARM64', 'Beagle-Game-Linux-arm64.tar.gz'), (' · x64', 'Cartoon-Games-Linux-x64.tar.gz'), (' · ARM64', 'Cartoon-Games-Linux-arm64.tar.gz'))}</div></section>
</main>
<footer><span data-t="foot">{E(en['foot'])}</span><span class="web"> · GitHub: <a href="{FLOWER3D}">The Valley of Seven Flowers 3D</a>, <a href="{BEAGLE}">The Beagle Game</a>, <a href="{SOURCE}">Little Wind + Snail Mail</a></span></footer>
"""
s += words(d) + f'<script src="page.js?v={VERSION}"></script>\n</body>\n</html>\n'
if not ONE:
    (OUT / "index.html").write_text(s, encoding="utf-8")

shutil.copy(HERE / "games.css", OUT)
shutil.copy(HERE / "page.js", OUT)
(OUT / "sw.js").write_text((HERE / "sw.js").read_text().replace("VERSION", VERSION).replace("PAGES", ", ".join(f"'{p}', 'wasm/{g['wasm']}.wasm?v={VERSION}', 'img/{g['cls']}.webp'" for p, g in GAMES.items() if not g.get("own"))))
(OUT / "manifest.json").write_text(json.dumps({"name": "Cartoon Games · Pure Eye", "short_name": "Cartoon Games", "start_url": "./", "scope": "./", "display": "fullscreen", "orientation": "landscape", "background_color": "#332130", "theme_color": "#332130", "icons": [{"src": "img/icon-192.png", "sizes": "192x192", "type": "image/png"}, {"src": "img/icon-512.png", "sizes": "512x512", "type": "image/png"}, {"src": "img/icon-mask.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable"}]}, ensure_ascii=False, indent=1))
(OUT / "beagle.json").write_text(json.dumps({"id": "/games/beagle-game", "name": "The Beagle Game", "short_name": "Beagle Game", "start_url": "./beagle-game", "scope": "./", "display": "fullscreen", "orientation": "any", "background_color": "#332130", "theme_color": "#332130", "icons": [{"src": "img/beagle-192.png", "sizes": "192x192", "type": "image/png"}, {"src": "img/beagle-512.png", "sizes": "512x512", "type": "image/png"}, {"src": "img/beagle-mask.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable"}]}, ensure_ascii=False, indent=1))
print("pages written to", OUT)
