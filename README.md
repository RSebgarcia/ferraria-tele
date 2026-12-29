# Ferraria para la tele

Prueba (0.0.6) de una pantalla de inicio para televisores con Android, en Rust y Slint. Muestra un cuadro, la
hora y las apps instaladas. No reemplaza al inicio que ya tenga la tele.

- `ui/app.slint`: la pantalla y sus transiciones. Referencia: `D:\09_Personal\OptimizeTV\maqueta`.
- `src/plataforma.rs`: el puente con Android. Dibuja con OpenGL ES y FemtoVG, porque Skia (el motor que Slint trae para
  Android) no se publica para 32 bits, que es lo que usa la tele.
- `src/android.rs`: qué apps hay y cómo abrirlas.
- `bash armar.sh`: deja `target/ferraria-tele.apk`. Las herramientas están en `D:\08_Apps\Android`.

- `src/clima.rs`: el clima, de Open-Meteo, con la ciudad de la zona horaria (`cargo test`).
- `src/tele.rs`: junta todo, y recuerda la obra y la lista de apps.

Control: flechas para moverse, OK abre, Abajo muestra todas las apps, Arriba baja el día (HDMI, obra, reposo, limpieza),
Volver deja sólo la obra.

Apagar y Apagar en usan un servicio de accesibilidad (`android/java/Apagador.java`), que no lee la pantalla ni las teclas.
El permiso lo da la persona: Ajustes, Preferencias del dispositivo, Accesibilidad, "Ferraria: apagar la tele".

Si Android detiene la app a la fuerza (`am force-stop`, o "Forzar detención" en Ajustes), le saca ese permiso. No usarlo al probar.

Mantener OK sobre una app abre sus opciones: moverla, ocultarla o desinstalarla (la tele pregunta antes). Las que vienen con la
tele no se desinstalan. El orden y lo oculto están en `src/estante.rs`, con sus pruebas (`cargo test`).

## El editor, en la PC

`editor/` es un programa de Windows que muestra esta misma pantalla (usa el mismo `ui/app.slint`) y deja arrastrar, agrandar,
transparentar, ordenar el menú de arriba y acomodar el reposo. `bash poner-editor.sh` lo arma y lo deja en
`D:\08_Apps\Editor de la tele`.

Habla con la tele por ADB: copia `diseno.json` a la carpeta de la app, que lo mira cada dos segundos. Con la depuración por USB
apagada en la tele no puede enviar, pero lo ya enviado queda. Los límites de cada valor están en `src/diseno.rs`.

La hoja "Obras" busca entre 1161 cuadros apaisados y de uso libre de la National Gallery of Art de Washington (datos CC0,
`editor/arte/armar-catalogo.py`; títulos en inglés). Al elegir uno se lo recorta a 1280x720, se sacan de él los colores de los
paneles y se manda a la tele, donde queda guardado: después no hace falta internet ni la PC. Entran hasta 40. La lista viaja en
`obras.json` y los cuadros en `obras/`; el formato está en `src/obras.rs`, y la búsqueda y los colores en `editor/src/museo.rs`.

Lo que la tele no deja hacer a una app común es inhabilitar otras: la página de la cuenta de TCL sólo ofrece detenerla.

## Medido en la tele (TCL, 1 GB, 28/12/2026)

- Unos 60 cuadros por segundo en las animaciones, con algún cuadro suelto tarde. Peor caso: 47 al pasar a HDMI.
- Con los paneles transparentes y agrandados, entre 45 y 60.
- Memoria: 65 MB adelante, 49 MB detrás de otra app. Projectivy, de fondo, 57 a 59.
- Abre en 1,2 segundos; recién instalada, hasta 4.
- Cerrar lo que quedó abierto liberó 20 MB.
