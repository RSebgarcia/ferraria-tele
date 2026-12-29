#!/usr/bin/env bash
# Qué abre el botón de inicio. bash inicio.sh <direccion:puerto> [projectivy], sin nada pone Ferraria
set -euo pipefail
export MSYS_NO_PATHCONV=1; A="D:/09_Personal/OptimizeTV/adb/platform-tools/adb.exe -s $1"
F=com.rsebgarcia.ferraria.tele; P=com.spocky.projengmenu
# El servicio de accesibilidad de Projectivy atrapa el botón: va prendido sólo si el inicio es ese. Los demás no se tocan.
S=$P/$P.services.ProjectivyAccessibilityService
hay=$($A shell settings get secure enabled_accessibility_services | tr -d '\r' | tr ':' '\n' | grep -vx -e "$S" -e null | paste -sd: || true)
if [ "${2:-}" = projectivy ]; then
  Q=$P; hay="$S${hay:+:$hay}"; C=$P/.ui.home.MainActivity
else
  Q=$F; C=$F/.Pantalla
fi
$A shell cmd role add-role-holder android.app.role.HOME $Q
$A shell cmd package set-home-activity $C
$A shell settings put secure enabled_accessibility_services "'$hay'"
$A shell "dumpsys role | grep -A1 'role.HOME'; settings get secure enabled_accessibility_services"
