#!/bin/bash
# On a Mac with Xcode and Rust: makes the game page, the Xcode project, the .ipa (not signed) and the zip for the friend.
set -e
cd "$(dirname "$0")/.."
NAME="${DOG:-Bruno}"
python3 ios/prepare.py . /tmp/store "$NAME"
rustup target add wasm32-unknown-unknown
(cd /tmp/store && CARGO_TARGET_DIR=/tmp/storet RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release --features store --bin BeagleGame --target wasm32-unknown-unknown)
python3 ios/make_page.py /tmp/store /tmp/storet/wasm32-unknown-unknown/release/BeagleGame.wasm ios/game
command -v xcodegen >/dev/null || brew install xcodegen
(cd ios && xcodegen generate)
