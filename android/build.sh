#!/bin/bash
# Makes the Android app (one APK with the web game inside). No Gradle needed.
# Needs: java, aapt, zipalign, apksigner, d8.jar (Android build-tools) and an android.jar.
#   ANDROID_JAR  android.jar for compiling          AAPT_JAR  android.jar for aapt (use API 29 with old aapt)
#   D8_JAR       lib/d8.jar from build-tools        KEY_DIR   folder with cartoon-games.jks and password.txt (PRIVATE)
#   SITE         the built web games (web/build.sh)
set -e
cd "$(dirname "$0")"
: "${SITE:=../../site/games}" "${KEY_DIR:=../../keys}" "${AAPT_JAR:=$ANDROID_JAR}"
rm -rf build && mkdir -p build/assets build/cls build/dex res/mipmap-xxxhdpi
cp -r "$SITE" build/assets/games
rm -rf build/assets/games/download build/assets/games/sw.js build/assets/games/img/*.jpg
cp ../web/img/beagle-192.png res/mipmap-xxxhdpi/icon.png
javac -source 8 -target 8 -nowarn -cp "$ANDROID_JAR" -d build/cls src/art/pureeye/beaglegame/Main.java
java -cp "$D8_JAR" com.android.tools.r8.D8 --min-api 24 --lib "$ANDROID_JAR" --output build/dex $(find build/cls -name '*.class')
aapt package -f -M AndroidManifest.xml -S res -A build/assets -I "$AAPT_JAR" -F build/u.apk
(cd build/dex && zip -q -j ../u.apk classes.dex)
zipalign -f -p 4 build/u.apk build/a.apk
apksigner sign --ks "$KEY_DIR/cartoon-games.jks" --ks-key-alias cartoongames --ks-pass "file:$KEY_DIR/password.txt" --min-sdk-version 24 --out build/Beagle-Game-Android.apk build/a.apk
apksigner verify build/Beagle-Game-Android.apk && ls -la build/Beagle-Game-Android.apk
