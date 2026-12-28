#!/bin/bash
# Builds the web games into a folder (default: ../site/games). Needs: rustup target add wasm32-unknown-unknown
set -e
cd "$(dirname "$0")/.."
OUT="${1:-../site/games}"
# new Rust versions need this flag for the functions that the web page supplies
RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release --target wasm32-unknown-unknown
mkdir -p "$OUT/wasm" "$OUT/img" "$OUT/download"
for g in BeagleGame; do cp "target/wasm32-unknown-unknown/release/$g.wasm" "$OUT/wasm/"; done
# the browser side: miniquad's loader + the sound player + our bridge (versions must match Cargo.lock)
GL=$(ls ~/.cargo/registry/src/*/miniquad-0.4.11/js/gl.js | head -1)
SND=$(ls ~/.cargo/registry/src/*/quad-snd-0.2.8/js/audio.js | head -1)
# (a missing extra of the graphics card is only noted: a message box would stop the game for nothing, it draws in 2D)
cat "$GL" "$SND" web/bridge.js | sed 's/alert("Cant initialize/console.warn("Cant initialize/; s/gl = canvas.getContext("webgl2");/& if (gl === null) return init_webgl(1);/' > "$OUT/play.js"
cp web/img/* "$OUT/img/"
# The Valley of Seven Flowers has its own project (Seven Flowers\source): put its SevenFlowers.wasm into $OUT/wasm/
GAMES=beagle-game python3 web/make_pages.py "$OUT"
