# Mo Video Reader

Proyecto independiente de Mo Reader para reproducir vídeo y mostrar una capa de karaoke sincronizada.

## Principios

- El dominio no conoce la interfaz, GStreamer ni Whisper.
- La reproducción es una fuente de tiempo; la UI solo representa estado resuelto.
- La transcripción en tiempo real es un adaptador reemplazable.
- Los formatos persistidos serán versionados antes de guardar datos reales.
- Cada capa debe poder probarse sin vídeo ni una ventana gráfica.

## Mapa del código actual

| Piso | Responsabilidad | Dónde empezar |
| --- | --- | --- |
| 1 · Dominio | Intervalos, unidades y selección de la frase activa | `src/domain.rs`, tipo `CaptionCue` |
| 2 · Entrada y reproducción | Resolver enlaces y descargar pistas | `src/youtube.rs`, función `resolve` |
| 2 | Leer JSON3 y convertir eventos a frases ordenadas | `src/captions.rs`, tipo `Captions` |
| 2 | Mantener el medio temporal y el reproductor GStreamer | `src/player.rs`, tipo `Player` |
| 3 · Aplicación y pantalla | Conectar controles, reloj, imagen y subtítulo | `src/app.rs`, función `run` |
| 3 | Cambiar distribución, estilos y controles | `ui/player.slint`, componentes `Theme` y `MainWindow` |

Si falla una URL, empezar por `youtube.rs`. Si falta texto, comprobar primero la pista descargada, luego su lectura en `captions.rs`. Si la frase cambia en el instante incorrecto, comprobar el reloj en milisegundos en `app.rs` y los límites de `CaptionCue`. Para verificar los cambios, ejecutar `cargo test` y `cargo build --locked`. Para probar la interacción, ejecutar `cargo run`, abrir un enlace con subtítulos, pausar, retroceder y alternar CC.

Los medios y las pistas se guardan en una carpeta temporal durante la reproducción. Exportación de archivos y búsqueda de artículos son posibles ampliaciones. Al implementarlas, la escritura de archivos o la consulta de fuentes corresponde al piso 2; la acción del usuario y sus resultados, al piso 3.

El punto de composición es `src/main.rs`: allí se eligen la fuente YouTube y el reproductor GStreamer. `src/playback.rs` define los contratos de controles y lectura de estado, y la sesión conserva el volumen entre videos. Slint recibe el estado y los píxeles mediante esos contratos. Los mensajes del motor, los saltos y el fin de reproducción se manejan en `src/player.rs`.

## Diseño de la pantalla

La cabecera abre la fuente y conserva el enlace. El escenario ocupa el espacio flexible y contiene el video y una capa de lectura. Las frases actuales y el futuro resaltado por palabra comparten esa capa y la posición del medio. El pinyin opcional irá encima del texto chino dentro de la misma banda.

La fila de lectura agrupa CC y el idioma activo. Aquí se incorporarán la elección de pista y el acceso a transcripción local. El estado de preparación o error pertenece al trabajo en curso. La fila de transporte conserva pausa, posición, duración, volumen y pantalla completa; velocidad y repetición de frase pertenecen a esta zona.

La selección de palabras abrirá un panel de estudio plegable para significado, explicación y guardado. En ventanas estrechas se presentará sobre la pantalla para conservar el ancho de lectura. Biblioteca y progreso tendrán vistas propias y conservarán la sesión al volver. Estos comportamientos describen el diseño previsto.

La ventana y su tema se editan en `ui/player.slint`. Rust resuelve los tiempos de las pistas con el reloj de GStreamer. La interfaz recibe la frase activa; una futura transcripción local entregará intervalos a la misma capa de lectura.
