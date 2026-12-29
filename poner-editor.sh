#!/usr/bin/env bash
# Arma el editor de la PC y lo deja en su carpeta, con el adb que necesita al lado: bash poner-editor.sh
set -euo pipefail
cd "$(dirname "$0")"; . ./entorno.sh
D="D:/08_Apps/Editor de la tele"; P=D:/09_Personal/OptimizeTV/adb/platform-tools
cargo build --release -p ferraria-tele-editor
mkdir -p "$D"
cp target/release/ferraria-tele-editor.exe "$D/Editor de la tele.exe"
cp "$P/adb.exe" "$P/AdbWinApi.dll" "$P/AdbWinUsbApi.dll" "$D/"
