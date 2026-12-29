# Ferraria para la tele

Una pantalla de inicio para televisores con Android: un cuadro, la hora y tus apps. Sin publicidad ni recomendaciones.

![El inicio, con un cuadro de Van Gogh de fondo, el reloj arriba y una fila de apps abajo](docs/img/inicio.jpg)

**[Bajar la última versión](https://github.com/RSebgarcia/ferraria-tele/releases/latest)** ·
**[Cómo conectarse a la tele](docs/conectar-la-tele.md)**

## Qué hace

- Muestra un cuadro distinto cuando quieras, y los paneles toman sus colores.
- Tus apps a una flecha de distancia. Manteniendo OK sobre una, la movés, la ocultás o la desinstalás.
- Arriba, el clima, las entradas HDMI, apagar la tele ahora o más tarde, y limpieza de lo que quedó abierto.
- Un reposo con la obra y el reloj, después de los minutos que elijas.

Se acomoda desde la PC, arrastrando las cosas sobre la misma pantalla que vas a ver en la tele:

![El editor, con la pantalla de la tele al medio y los ajustes a la derecha](docs/img/editor.jpg)

También podés elegir entre 1161 cuadros de uso libre de la National Gallery of Art de Washington:

![La hoja de obras del editor, con doce cuadros de Monet y los temas para buscar](docs/img/obras.jpg)

## Cómo se instala

Hace falta una PC con Windows 10 u 11 y una tele con Android TV o Google TV, Android 8 o más nuevo, en la misma red.

1. Bajá el `.zip` de la [última versión](https://github.com/RSebgarcia/ferraria-tele/releases/latest) y descomprimilo entero.
2. Prendé la depuración en la tele. Está explicado con fotos en [Cómo conectarse a la tele](docs/conectar-la-tele.md).
3. Abrí "Editor de la tele", escribí la dirección de la tele y seguí la hoja "Instalar".

El programa no está firmado, así que Windows va a avisar que no lo conoce. Se abre con "Más información" y "Ejecutar de todas formas".

Tu inicio de siempre no se borra. El botón "Volver al inicio de antes" lo repone.

## Qué conviene saber

- Se probó en una TCL y una Philips, las dos con Android 11. En otras puede haber diferencias: [Teles probadas](docs/teles-probadas.md).
- Algunas teles no dejan cambiar el botón de inicio. El editor te avisa, y Ferraria se abre desde la lista de apps.
- Las teles que sólo ofrecen depuración inalámbrica con código de vinculación todavía no se pueden conectar con el editor.
- No junta datos ni tiene cuentas. El clima sale de Open-Meteo, por la ciudad de la zona horaria, y los cuadros se bajan del museo.
- El permiso de accesibilidad es opcional y sólo sirve para apagar la tele. No lee la pantalla ni las teclas.

Si algo no anda en tu tele, contalo en [Issues](https://github.com/RSebgarcia/ferraria-tele/issues) con la marca, la versión de Android y
el mensaje que muestra el editor.

## Con qué está hecha

Rust y [Slint](https://slint.dev). Nació de [Ferraria](https://github.com/RSebgarcia/ferraria), un escritorio para Windows hecho por gusto.
Cómo está armada y cómo compilarla: [docs/desarrollo.md](docs/desarrollo.md).

Licencia [GPL 3](LICENSE), sin garantía. Las letras son Google Sans Flex (OFL) y los íconos, Material Symbols (Apache 2). Las obras son de
dominio público. Los nombres y logos de las apps son de sus dueños.
