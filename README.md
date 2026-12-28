# Ferraria para la tele

Prueba (0.0.4) de una pantalla de inicio para televisores con Android, en Rust y Slint. Muestra un cuadro, la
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

Lo que la tele no deja hacer a una app común es inhabilitar otras: la página de la cuenta de TCL sólo ofrece detenerla.

## Medido en la tele (TCL, 1 GB, 28/12/2026)

- Unos 60 cuadros por segundo en las animaciones, con algún cuadro suelto tarde. Peor caso: 47 al pasar a HDMI.
- Memoria: 65 MB adelante, 49 MB detrás de otra app. Projectivy, de fondo, 57 a 59.
- Abre en 1,2 segundos; recién instalada, hasta 4.
- Cerrar lo que quedó abierto liberó 20 MB.
