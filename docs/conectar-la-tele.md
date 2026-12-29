# Cómo conectarse a la tele

Para instalar Ferraria, la tele tiene que aceptar órdenes de tu PC. Se llama depuración, viene en todas las teles con Android y está
apagada de fábrica. Se prende una sola vez y no hace falta ningún cable.

La tele y la PC tienen que estar en la misma red. Una puede estar por wifi y la otra por cable, mientras sea el mismo router.

Los nombres de los menús son los de una TCL con Android 11. En otras marcas cambian un poco: entre paréntesis van los más comunes.

## 1. Prender las opciones para desarrolladores

En la tele, entrá en **Ajustes**, **Preferencias del dispositivo** (o **Sistema**), **Información**.

Bajá hasta el final. Sobre **Compilación del SO de Android TV** (o **Compilación**, o **Build**), apretá OK siete veces, hasta que la
tele avise que ya sos desarrollador.

![El final del menú Información, con Compilación del SO de Android TV seleccionada](img/tele-compilacion.jpg)

## 2. Prender la depuración por USB

Volvé una pantalla atrás. Ahora aparece **Opciones para desarrolladores** (o **Opciones de desarrollador**). Entrá, bajá hasta
**Depuración** y prendé **Depuración por USB**.

![Opciones para desarrolladores, con Depuración por USB prendida](img/tele-depuracion.jpg)

Aunque diga USB, en la tele que probamos también habilita la conexión por la red. Si en la tuya hay una opción aparte que diga depuración
por red o ADB por red, prendela también.

## 3. Anotar la dirección de la tele

En **Ajustes**, **Preferencias del dispositivo**, **Información**, **Estado**, buscá **Dirección IP**. También está en **Redes e
Internet**, entrando en la red a la que está conectada.

Son cuatro números separados por puntos, como `192.168.0.10`. Si aparecen dos, es la que tiene puntos: la larga, con letras y dos
puntos, no sirve.

## 4. Conectar desde la PC

Abrí **Editor de la tele** y andá a la hoja **Instalar**. Escribí la dirección y tocá **Conectar**.

![La hoja Instalar del editor, con el campo para la dirección y el botón Conectar](img/instalar.jpg)

La primera vez, la tele pregunta si permitís la depuración desde esa PC. Marcá la opción de permitir siempre, aceptá con el control y tocá
**Conectar** de nuevo.

Cuando se conecta, el editor muestra qué tele es y qué falta hacer. No cambia nada hasta que lo toques.

## 5. Al terminar

Mientras la depuración está prendida, las PC que autorizaste pueden instalar cosas y cambiar ajustes en la tele. Cuando termines, volvé a
**Opciones para desarrolladores** y apagala. Ferraria sigue andando igual: sólo hace falta prenderla para enviar cambios desde el editor.

Para que la tele se olvide de todas las PC autorizadas, en ese mismo menú está **Revocar autorizaciones de depuración USB**.

## Si no se conecta

**"La tele no responde".** Fijate que esté prendida, que la dirección sea la de ahora (el router puede cambiarla) y que la depuración siga
prendida. Si la PC usa una VPN o una red de invitados, probá sin eso.

**"La tele pregunta si dejás que esta PC la maneje", y en la pantalla no hay nada.** Elegí **Revocar autorizaciones de depuración USB**,
apagá y prendé la depuración, y tocá Conectar otra vez.

**"Eso no parece una tele con Android".** La dirección es de otro aparato de la red.

**La tele sólo tiene "Depuración inalámbrica" y pide un código.** El editor todavía no sabe usar ese modo.

**No aparece Compilación.** Puede que la tele no use Android. Las Samsung (Tizen), las LG (webOS) y las Roku no pueden usar Ferraria.
