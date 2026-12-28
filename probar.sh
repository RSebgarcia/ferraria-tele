#!/usr/bin/env bash
# Pone la prueba en la tele y la abre: bash probar.sh <direccion:puerto>
export MSYS_NO_PATHCONV=1; A="D:/09_Personal/OptimizeTV/adb/platform-tools/adb.exe -s $1"
$A install -r target/ferraria-tele.apk && $A logcat -c && $A shell am start -W -n com.rsebgarcia.ferraria.tele/android.app.NativeActivity | grep -E "Status|TotalTime"
