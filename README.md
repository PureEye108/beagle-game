# The Beagle Game

> [!IMPORTANT]
> **Not distributed in Vietnam.** This game is not offered to people in Vietnam. Please do not download, play or share it there. The browser version is closed for Vietnamese addresses.
>
> **Không phát hành tại Việt Nam.** Trò chơi này không dành cho người chơi ở Việt Nam. Vui lòng không tải về, không chơi và không chia sẻ tại Việt Nam.

Snoopy, Joy, Winnie, Jenny and Puppy live with a man and a woman. Twelve small cartoon games about five beagles, 360 levels, free, no ads, no internet needed.

**[Play in the browser](https://pureeye.art/games/beagle-game)** · **[Download](https://github.com/PureEye108/beagle-game/releases/latest)**

![The Beagle Game](docs/beagle.webp)

| All five together | Tết Road Trip |
|---|---|
| ![Seven games with all five dogs](docs/together.webp) | ![Drive the car, each dog has a power](docs/trip.webp) |

Each dog has a game of its own: **Winnie** steals sausages, **Snoopy** guards the family, **Joy** warms the floor and cuddles everyone, **Jenny** flies with her tail, **Puppy** runs. In seven more games all five play together: an adventure, bath day, a road trip for the Vietnamese New Year, pulling together, dinner, a stormy night, and a choir that howls 30 famous songs.

On a phone hold it upright or sideways: the game changes its layout by itself.

![On a phone held upright](docs/phone.webp)

Languages: English, Tiếng Việt, Español, Français, Deutsch, Български, Русский, 简体中文, 日本語, 한국어. The game starts in the language of your computer; the blue button changes it. The translations were made with AI and not checked by native speakers. Corrections are welcome: `assets/words/`.

## Downloads

| For | File |
|---|---|
| Windows 10 and 11 | [Beagle-Game-Windows.zip](https://github.com/PureEye108/beagle-game/releases/latest/download/Beagle-Game-Windows.zip). Unpack, double-click. If a blue warning appears: More info, Run anyway. |
| Android 7 and newer | [Beagle-Game-Android.apk](https://github.com/PureEye108/beagle-game/releases/latest/download/Beagle-Game-Android.apk). Allow the installation from your browser when asked. |
| Mac, Intel and Apple chip | [Beagle-Game-Mac.zip](https://github.com/PureEye108/beagle-game/releases/latest/download/Beagle-Game-Mac.zip). Not signed: the first time, open System Settings, Privacy & Security, and press Open Anyway. |
| Linux | [x64](https://github.com/PureEye108/beagle-game/releases/latest/download/Beagle-Game-Linux-x64.tar.gz), [arm64](https://github.com/PureEye108/beagle-game/releases/latest/download/Beagle-Game-Linux-arm64.tar.gz). Desktop with OpenGL and ALSA. |
| iPhone, iPad | Open [pureeye.art/games/beagle-game](https://pureeye.art/games/beagle-game) in Safari, Share, Add to Home Screen. Open it once with internet; when it says "Saved", it also works offline. |

## Tiếng Việt

**Gia Đình Beagle**: mười hai trò chơi nhỏ về năm chú beagle, 360 màn, miễn phí, không quảng cáo, chơi được khi không có mạng. Trên điện thoại cầm dọc hay ngang đều chơi được.

## Build it yourself

```
cargo run --release
cargo test --release --lib     # bots win every level
```

On Linux install `libasound2-dev` first. `web/build.sh OUT` makes the browser version, `android/build.sh` the Android app.

- `src/bg/`: rules and pictures of the games, with the bots. `src/bin/BeagleGame.rs`, `src/beagle_together.rs`: the screens
- `src/kit.rs`: drawing, text, buttons, saves, languages. `src/synth.rs`: all music and sounds, made in code
- `assets/words/`: translations, one line per text

Pictures and sounds are drawn and played by code. The songs are old ones in the public domain.

Code: MIT License. Fonts: Baloo 2, ZCOOL KuaiLe, M PLUS Rounded 1c, Jua, Nunito, all SIL Open Font License (`assets/Baloo2-LICENSE.txt`, `assets/words/FONT-LICENSES.txt`).

Made by Phùng Quang Hưng, [pureeye.art](https://pureeye.art)
