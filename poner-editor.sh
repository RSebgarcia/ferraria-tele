#!/usr/bin/env bash
# Pone en su carpeta de esta PC el editor que dejó armar-descarga.sh, sin tocar lo guardado: bash poner-editor.sh
set -euo pipefail
cd "$(dirname "$0")"
D="D:/08_Apps/Editor de la tele"
mkdir -p "$D"
cp -r "target/descarga/Ferraria para la tele/." "$D/"
