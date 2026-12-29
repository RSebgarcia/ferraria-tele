# Teles probadas

| Tele | Android | Memoria | Instala y abre | Botón de inicio |
| --- | --- | --- | --- | --- |
| TCL | 11 | 1 GB | Sí | Sí |
| Philips FHD Android TV (fabricante: TPV) | 11 | 1,4 GB | Sí | Sólo desactivando el inicio de Google |

## Philips FHD Android TV

Probada el 29/12/2026 con Ferraria 0.0.8, por wifi. El modelo es el que informa la tele; el procesador es `armeabi-v7a`.

**Lo que anduvo.** Con sólo prender **Depuración por USB** se abrió la conexión por la red. La app se instaló, abrió en 3,8 segundos la
primera vez y mostró el cuadro, la hora, el clima y las apps.

**Lo que no.** La tele acepta el cambio de inicio (`add-role-holder` y `set-home-activity` contestan bien), pero el botón sigue abriendo
el de Google. Su inicio, `com.google.android.tvlauncher`, tiene prioridad 2 y Ferraria 0, así que gana siempre que esté activo.

### Cómo quedó andando

No es parte de la instalación normal. Desactiva el inicio de Google, sin borrarlo. Las recomendaciones y otras cosas que dependan de él
pueden dejar de andar, y si Ferraria fallara no queda otro inicio común: hay que saber volver atrás **antes** de hacerlo.

Desde la carpeta del editor, en PowerShell, con la dirección de tu tele y Ferraria ya instalada:

```powershell
.\adb.exe connect DIRECCION:5555
.\adb.exe -s DIRECCION:5555 shell pm disable-user --user 0 com.google.android.tvlauncher
```

Después de eso el botón de inicio abrió Ferraria, y siguió así al desenchufar la tele y volver a prenderla.

Para volver atrás:

```powershell
.\adb.exe connect DIRECCION:5555
.\adb.exe -s DIRECCION:5555 shell pm enable com.google.android.tvlauncher
```

Para eso la depuración tiene que estar prendida. Si la apagaste, se vuelve a prender desde los ajustes de la tele.

"Volver al inicio de antes" no reactiva el inicio de Google: hay que usar la orden de arriba. Esto sale de leer el código; el botón no se
probó en esta tele.

**Sin probar:** el editor (se instaló con las mismas órdenes de ADB, a mano), las entradas HDMI, el apagado, el reposo y la limpieza.
