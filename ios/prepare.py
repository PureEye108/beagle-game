"""Makes the App Store version of the source: touch texts instead of key texts, another name for the father dog.
python3 ios/prepare.py SOURCE OUT [NAME]"""
import pathlib, shutil, sys
S, O = map(pathlib.Path, sys.argv[1:3]); NAME = sys.argv[3] if len(sys.argv) > 3 else "Bruno"
shutil.rmtree(O, ignore_errors=True); O.mkdir(parents=True)
for a in ["src", "assets", "web"]: shutil.copytree(S / a, O / a)
for a in ["Cargo.toml", "Cargo.lock", "build.rs"]: shutil.copy(S / a, O / a)
L = ["en", "vi", "es", "fr", "de", "bg", "ru", "zh", "ja", "ko"]
# beginning of the old English text: the new text in every language (order as in L)
T = {
"Arrow keys, or hold mouse or": ["Hold your finger where Winnie should go. Bring the sausages to the basket!", "Giữ ngón tay ở chỗ muốn Winnie đi tới. Mang xúc xích về ổ!", "Mantén el dedo donde deba ir Winnie. ¡Lleva las salchichas a la cesta!", "Garde le doigt là où Winnie doit aller. Rapporte les saucisses au panier !", "Halte den Finger dorthin, wo Winnie hin soll. Bring die Würstchen ins Körbchen!", "Задръж пръст там, където да иде Winnie. Носи наденичките в коша!", "Держи палец там, куда идти Winnie. Неси сосиски в корзину!", "手指按住想让 Winnie 去的地方。把香肠带回狗窝！", "Winnie の行き先に指を置いたままに。ソーセージをベッドへ運ぼう！", "Winnie가 갈 곳을 손가락으로 누르고 있어요. 소시지를 바구니로!"],
"Drag your finger, or use": ["Drag your finger over the tiles. Go back the same way to undo.", "Kéo ngón tay qua các ô. Đi lùi lại để sửa.", "Arrastra el dedo por las losas. Vuelve atrás para deshacer.", "Glisse le doigt sur les cases. Reviens en arrière pour annuler.", "Zieh den Finger über die Felder. Zurück geht es auf demselben Weg.", "Плъзгай пръст по плочките. Върни се назад, за да поправиш.", "Веди пальцем по плиткам. Чтобы исправить, вернись назад.", "手指在格子上拖动。原路返回可以撤销。", "指でタイルをなぞろう。来た道をもどるとやり直せるよ。", "손가락으로 타일을 끌어요. 되돌아가면 취소돼요."],
"Hold Up (or Space": ["Hold your finger above Jenny and her tail spins: she flies!", "Giữ ngón tay phía trên Jenny: đuôi quay tít và bay!", "Mantén el dedo sobre Jenny y su cola gira: ¡vuela!", "Garde le doigt au-dessus de Jenny : sa queue tourne, elle vole !", "Halte den Finger über Jenny: Ihr Schwanz dreht sich, sie fliegt!", "Задръж пръст над Jenny: опашката се върти и тя лети!", "Держи палец над Jenny: хвост закрутится, и она полетит!", "手指放在 Jenny 上方，尾巴一转就飞起来！", "Jenny の上に指を置くと、しっぽが回って飛ぶよ！", "Jenny 위에 손가락을 대면 꼬리가 돌아 날아요!"],
"Jump: Space, Up": ["Jump: tap the right side. Hold for a higher jump.", "Nhảy: chạm bên phải. Giữ lâu nhảy cao hơn.", "Saltar: toca a la derecha. Mantén para saltar más.", "Sauter : touche à droite. Maintiens pour sauter plus haut.", "Springen: rechts tippen. Lang halten = höher.", "Скок: докосни вдясно. Задръж за по-висок скок.", "Прыжок: касание справа. Держи дольше, чтобы выше.", "跳：点右边。按久一点跳更高。", "ジャンプ：右側をタップ。長く押すと高く。", "점프: 오른쪽 터치. 오래 누르면 더 높이."],
"Slide: Down, or": ["Slide: hold the left side.", "Trượt: giữ bên trái.", "Deslizarse: mantén a la izquierda.", "Glisser : maintiens à gauche.", "Rutschen: links halten.", "Плъзгане: задръж вляво.", "Подкат: держи слева.", "滑：按住左边。", "スライディング：左側を長押し。", "미끄러지기: 왼쪽을 길게."],
"Joy, comfort the scared": ["Joy, comfort the scared friend at the door. Tap a dog, then where to go.", "Joy ơi, dỗ bạn đang sợ ở cửa. Chạm vào cún rồi chạm chỗ muốn đi.", "Joy, consuela al amigo asustado de la puerta. Toca un perro y luego adónde ir.", "Joy, console l'ami apeuré à la porte. Touche un chien, puis où aller.", "Joy, tröste den ängstlichen Freund an der Tür. Tippe auf einen Hund, dann auf das Ziel.", "Joy, утеши уплашения приятел на вратата. Докосни куче, после къде да иде.", "Joy, утешь испуганного друга у двери. Нажми на собаку, потом на место.", "Joy，去安慰门口害怕的朋友。点一只狗，再点要去的地方。", "Joy、ドアでこわがる友だちをなぐさめて。犬をタップし、行き先をタップ。", "Joy, 문 앞의 겁먹은 친구를 달래 줘요. 개를 누르고 갈 곳을 눌러요."],
"Click to go on": ["Tap to go on", "Chạm để tiếp tục", "Toca para seguir", "Touche pour continuer", "Tippen zum Weitermachen", "Докосни за напред", "Нажми, чтобы продолжить", "点击继续", "タップで次へ", "누르면 계속"],
"Up and down: steer": ["Hold your finger to steer. Tap a dog to use its power.", "Giữ ngón tay để lái xe. Chạm vào cún để dùng tài năng.", "Mantén el dedo para girar. Toca un perro para usar su poder.", "Garde le doigt pour tourner. Touche un chien pour son pouvoir.", "Finger halten zum Lenken. Tippe auf einen Hund für seine Kraft.", "Задръж пръст, за да въртиш волана. Докосни куче за силата му.", "Держи палец, чтобы рулить. Нажми на собаку: её сила.", "手指按住来转向。点狗狗使用它的绝招。", "指を置いてハンドル操作。犬をタップで力を使うよ。", "손가락을 대고 운전해요. 개를 누르면 능력을 써요."],
"Click two seats": ["Tap two seats to swap them. A heart means the wish is fulfilled.", "Chạm vào hai chỗ để đổi cho nhau. Có trái tim là mong muốn đã thành.", "Toca dos asientos para cambiarlos. Un corazón: deseo cumplido.", "Touche deux places pour les échanger. Un cœur : souhait exaucé.", "Tippe auf zwei Plätze, um zu tauschen. Ein Herz heißt: Wunsch erfüllt.", "Докосни две места, за да ги размениш. Сърце: желанието е изпълнено.", "Нажми на два места, чтобы поменять. Сердце: желание исполнено.", "点两个座位来交换。出现爱心就是愿望实现了。", "席を2つタップして入れかえよう。ハートは願いがかなったしるし。", "두 자리를 눌러 바꿔요. 하트는 소원이 이뤄졌다는 뜻."],
"Click the dogs who": ["Tap the dogs who should pull. The strength must be the weight, or up to 2 more.", "Chạm chọn cún kéo dây. Sức kéo phải bằng sức nặng, hoặc hơn tối đa 2.", "Toca los perros que tiran. La fuerza debe ser igual al peso, o hasta 2 más.", "Touche les chiens qui tirent. La force doit égaler le poids, ou 2 de plus au maximum.", "Tippe an, wer ziehen soll. Kraft = Gewicht, höchstens 2 mehr.", "Докосни кучетата, които да дърпат. Силата трябва да е колкото тежестта или най-много с 2 повече.", "Выбери, кто тянет. Сила должна равняться весу или быть больше максимум на 2.", "点选要拉的狗。力气要等于重量，最多可多 2。", "引く犬をタップ。力は重さと同じか、2つ上まで。", "당길 개를 눌러요. 힘은 무게와 같거나 2까지 더 커도 돼요."],
"Arrow keys, or hold the mouse": ["Hold your finger where Joy should go. Find your family by their voices.", "Giữ ngón tay ở chỗ muốn Joy đi tới. Tìm cả nhà theo tiếng gọi.", "Mantén el dedo donde deba ir Joy. Encuentra a tu familia por la voz.", "Garde le doigt là où Joy doit aller. Trouve ta famille à la voix.", "Halte den Finger dorthin, wo Joy hin soll. Finde deine Familie an der Stimme.", "Задръж пръст там, където да иде Joy. Намери семейството по гласовете.", "Держи палец там, куда идти Joy. Найди семью по голосам.", "手指按住想让 Joy 去的地方。循着声音找家人。", "Joy の行き先に指を置いたままに。声をたよりに家族をさがそう。", "Joy가 갈 곳을 누르고 있어요. 목소리로 가족을 찾아요."],
"When a bubble reaches": ["When a bubble reaches the ring, tap that dog.", "Khi bong bóng chạm vòng tròn, chạm vào chú cún đó.", "Cuando la burbuja llegue al aro, toca ese perro.", "Quand la bulle atteint l'anneau, touche ce chien.", "Erreicht die Blase den Ring, tippe auf den Hund.", "Щом мехурът стигне кръга, докосни кучето.", "Когда пузырь дойдёт до кольца, нажми на собаку.", "泡泡到圆圈时，点那只狗。", "あわが輪に来たら、その犬をタップ。", "방울이 고리에 닿으면 그 개를 눌러요."],
}
import re
files = [O / "src/bin/BeagleGame.rs", O / "src/beagle_together.rs"]
code = {f: f.read_text("utf-8") for f in files}
for old, new in T.items():
    n = 0
    for f in files:
        code[f], c = re.subn(r'k\.tr\("' + re.escape(old) + r'[^"]*",\s*"[^"]*"\)', lambda m: f'k.tr("{new[0]}", "{new[1]}")', code[f]); n += c
    assert n == 1, (old, n)
for f in files: f.write_text(code[f].replace("Snoopy", NAME), "utf-8")
for i, l in enumerate(L[2:], 2):
    p = O / f"assets/words/{l}.txt"; out = []; seen = set()
    for line in p.read_text("utf-8").split("\n"):
        for old, new in T.items():
            if line.startswith(old): line = new[0] + "\t" + new[i]; seen.add(old)
        out.append(line)
    assert len(seen) == len(T), (l, set(T) - seen)
    p.write_text("\n".join(out).replace("Snoopy", NAME), "utf-8")
left = [str(f) for f in [*files, *(O / "assets/words").glob("*.txt")] if "Snoopy" in f.read_text("utf-8")]
assert not left, left
print("App Store source ready, the father dog is called", NAME)
