#!/usr/bin/env bash
# Arma target/ferraria-tele.apk. Con Git Bash: bash armar.sh
set -euo pipefail
cd "$(dirname "$0")"; . ./entorno.sh
T=$ANDROID_HOME/build-tools/36.0.0; J=$JAVA_HOME/bin; O=target/apk; LLAVE=D:/08_Apps/Android/llave-tele.jks
cargo build --release --target armv7-linux-androideabi
rm -rf "$O"; mkdir -p "$O"
"$T/aapt2" compile --dir android/res -o "$O/res.zip"
"$T/aapt2" link -o "$O/base.apk" -I "$ANDROID_HOME/platforms/android-36/android.jar" --manifest android/AndroidManifest.xml "$O/res.zip"
mkdir -p "$O/clases"
"$J/javac" -encoding UTF-8 -source 8 -target 8 -Xlint:-options -cp "$ANDROID_HOME/platforms/android-36/android.jar" -d "$O/clases" android/java/*.java
"$J/java" -cp "$T/lib/d8.jar" com.android.tools.r8.D8 --release --min-api 26 --lib "$ANDROID_HOME/platforms/android-36/android.jar" --output "$O" $(find "$O/clases" -name '*.class')
python -c "
import zipfile,sys
with zipfile.ZipFile(sys.argv[1],'a') as z: z.write(sys.argv[2],'lib/armeabi-v7a/libferraria_tele.so',zipfile.ZIP_STORED); z.write(sys.argv[3],'classes.dex',zipfile.ZIP_DEFLATED)" "$O/base.apk" target/armv7-linux-androideabi/release/libferraria_tele.so "$O/classes.dex"
"$T/zipalign" -f -p 4 "$O/base.apk" "$O/alineada.apk"
# La llave que firma la app, fuera del proyecto. Con otra, las teles que ya la tienen no aceptan actualizarse.
[ -f "$LLAVE" ] || "$J/keytool" -genkeypair -keystore "$LLAVE" -storepass android -keypass android -alias pruebas -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Ferraria pruebas" >/dev/null 2>&1
"$J/java" -jar "$T/lib/apksigner.jar" sign --ks "$LLAVE" --ks-pass pass:android --out target/ferraria-tele.apk "$O/alineada.apk"
ls -l target/ferraria-tele.apk target/armv7-linux-androideabi/release/libferraria_tele.so | awk '{print $5/1048576 " MB", $NF}'
"$ANDROID_NDK/toolchains/llvm/prebuilt/windows-x86_64/bin/llvm-readelf" -d target/armv7-linux-androideabi/release/libferraria_tele.so | grep NEEDED
