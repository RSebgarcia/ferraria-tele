#!/usr/bin/env bash
# Arma target/ferraria-tele-<version>.zip, lo que baja otra persona: el editor, la app y lo que necesitan. bash armar-descarga.sh
set -euo pipefail
cd "$(dirname "$0")"; . ./entorno.sh
P=D:/09_Personal/OptimizeTV/adb/platform-tools
v() { grep -m1 "$2" "$1" | sed -E "s/.*$2=?\"? ?=? ?\"([0-9.]+)\".*/\1/"; }
V=$(v Cargo.toml '^version'); E=$(v editor/Cargo.toml '^version'); A=$(v android/AndroidManifest.xml 'android:versionName')
[ "$V" = "$E" ] && [ "$V" = "$A" ] || { echo "Las versiones no coinciden: $V, $E, $A"; exit 1; }
bash armar.sh
cargo build --release -p ferraria-tele-editor
D="target/descarga/Ferraria para la tele"
rm -rf target/descarga; mkdir -p "$D/licencias"
cp target/release/ferraria-tele-editor.exe "$D/Editor de la tele.exe"
cp target/ferraria-tele.apk "$P/adb.exe" "$P/AdbWinApi.dll" "$P/AdbWinUsbApi.dll" descarga/LEEME.txt "$D/"
cp LICENSE "$D/licencias/Ferraria (GPL 3).txt"
cp ui/fuentes/OFL.txt "$D/licencias/Google Sans Flex (OFL).txt"
cp ui/fuentes/LICENSE-Apache-2.0.txt "$D/licencias/Iconos (Apache 2).txt"
cp "$P/NOTICE.txt" "$D/licencias/ADB, de Google (NOTICE).txt"
rm -f target/ferraria-tele-*.zip
python -c "import shutil,sys; shutil.make_archive(sys.argv[1],'zip','target/descarga')" "target/ferraria-tele-$V"
ls -l target/ferraria-tele-*.zip | awk '{print $5/1048576 " MB", $NF}'
