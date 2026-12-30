#!/bin/bash
# On a Mac with Xcode and Rust: makes the game library (BeagleEngine.xcframework), the texts and the Xcode project.
set -e
cd "$(dirname "$0")/.."
python3 ios/prepare.py . /tmp/store "${DOG:-Bruno}"
(cd /tmp/store && cargo fetch --locked)
python3 ios/engine/engine.py /tmp/store
python3 ios/privacy.py ios/App
export IPHONEOS_DEPLOYMENT_TARGET=15.0 CARGO_TARGET_DIR=/tmp/storet
for T in aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios; do
  rustup target add $T
  (cd /tmp/store && cargo build --release --features store --example beagle_app --target $T)
done
R=release/examples/libbeagle_app.a; mkdir -p /tmp/sim; rm -rf ios/BeagleEngine.xcframework
lipo -create /tmp/storet/aarch64-apple-ios-sim/$R /tmp/storet/x86_64-apple-ios/$R -output /tmp/sim/libbeagle_app.a
xcodebuild -create-xcframework -library /tmp/storet/aarch64-apple-ios/$R -headers ios/engine/include -library /tmp/sim/libbeagle_app.a -headers ios/engine/include -output ios/BeagleEngine.xcframework
command -v xcodegen >/dev/null || brew install xcodegen
(cd ios && xcodegen generate)
