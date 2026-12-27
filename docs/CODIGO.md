# Cómo está organizado el código

[English](CODIGO.en.md) · **Español** · [Português](CODIGO.pt-BR.md)

| Archivo | Qué hace |
| --- | --- |
| `main.rs` | Ventanas y mensajes de Windows |
| `app.rs` | Junta todo y decide cuándo mostrar cada cosa |
| `superficie.rs` | Aparecer y esconderse en un borde de la pantalla |
| `barra.rs`, `modulos.rs`, `dock.rs`, `panel.rs`, `menus.rs` | La barra, el dock y sus menús |
| `panel_ajustes.rs`, `ui.rs`, `editor.rs`, `campo.rs` | La ventana de ajustes, sus controles y el editor de widgets |
| `ajustes.rs`, `estilos.rs`, `historial.rs` | Los ajustes, los estilos listos y deshacer |
| `widgets.rs`, `galeria.txt` | Qué es un widget, y los que vienen listos |
| `mesa.rs`, `pintar_widget.rs`, `escribir.rs` | Los widgets en el escritorio |
| `datos.rs`, `clima.rs`, `fuentes.rs`, `espectro.rs` | Lo que muestran los widgets |
| `musica.rs`, `portada.rs` | Qué suena, y su portada |
| `fondos.rs`, `motor.rs`, `gpu.rs`, `video.rs`, `fondos.hlsl`, `escritorio.rs` | El motor de fondos |
| `wallpaper_engine.rs` | La conexión con Wallpaper Engine |
| `apps.rs`, `procesos.rs`, `iconos.rs`, `logos.rs`, `ventana_activa.rs` | Apps abiertas, sus nombres y sus imágenes |
| `ayudante.rs` | El hilo que averigua qué hay abierto, sin detener a la barra |
| `archivos.rs`, `caidas.rs` | Guardar sin perder nada, y volver a abrirse si se cae |
| `memoria.rs`, `audio.rs`, `bateria.rs`, `red.rs`, `reloj.rs` | Lecturas del sistema |
| `lienzo.rs`, `texto.rs`, `trazos.rs`, `tema.rs`, `imagenes.rs`, `svg.rs`, `vistas.rs` | Dibujo, letras, íconos, colores e imágenes |
| `internet.rs`, `json.rs`, `etiquetas.rs` | Pedir una página, y leer JSON, HTML y SVG |
| `instalador.rs` | Instalar, actualizar, quitar y partir con Windows |
| `idioma.rs`, `idiomas/` | Los textos en inglés y en portugués, y los widgets listos en esos idiomas |

## Ideas de fondo

- **Nada se dibuja si no cambió.** La barra, el dock y los widgets usan la CPU, y solo cuando se mueve algo de lo que muestran.
- **Lo que puede demorar va en otro hilo.** Ahí se le pregunta a otros programas y a internet, para que uno pegado no detenga a la barra.
- **Los fondos animados van en otro proceso.** Se abre solo si pones uno, y usa la tarjeta de video.
- **Los ajustes son texto.** Lo que falta o no se entiende toma su valor original, y una versión nueva sabe leer los de una vieja.

## Idiomas

En el código los textos van en español. Los que se ven pasan por `tr("…")`, que los cambia por el del idioma elegido. Los que llevan datos adentro pasan por `tr_con("Cerrar las {n} ventanas", …)`, porque en otro idioma los datos pueden ir en otro orden.

Las traducciones están en `src/idiomas/en.txt` y `src/idiomas/pt.txt`, con una línea por texto: el texto en español, ` = ` y su traducción. Lo que no esté ahí se muestra en español.

- **Agregar un texto:** escríbelo en español dentro de `tr` y agrégalo a los dos archivos. Las pruebas fallan si falta en alguno, y también si queda uno que ya nadie usa.
- **Dos traducciones para un mismo texto:** se distinguen con una marca entre corchetes al final, como en `tr("Fondo [del widget]")`. La marca nunca se muestra.
- **Lo que no pasa por `tr`:** los nombres de los días y de los meses, que están en `reloj.rs`, y los widgets que vienen listos, que tienen un archivo por idioma (`galeria.txt` y los de `src/idiomas`).
- **Agregar un idioma:** se suma a `Idioma` en `idioma.rs`, con su archivo de textos; a los nombres de `reloj.rs`; a la galería de `widgets.rs`, con su archivo, y a la opción `Op::Idioma` de `ajustes.rs`.

Lo que se guarda no depende del idioma: los ajustes y los widgets usan siempre las mismas claves, como `fecha = corta` o `{hora}`.

## Compilar

En Windows, con [Rust](https://rustup.rs) 1.88 o posterior y las herramientas de C++ de Visual Studio:

```
cargo build --release
```

En `.cargo/config.toml` están las protecciones del programa terminado, con la explicación de cada una.

La opción `--features demo` es solo para pruebas: finge el volumen, la batería, el clima, la música y el idioma de Windows en un equipo que no los tiene. Las versiones que se publican no la llevan.

## Probar

```
cargo test -- --test-threads=1
```

Van de a una porque algunas usan el mismo archivo o la misma parte de Windows.

Con cada cambio, GitHub corre esas pruebas y después usa la app en tres versiones de Windows, con `pruebas/en_windows.ps1`: la instala, le saca fotos, la actualiza y la quita. Las fotos quedan al final de la página de cada [revisión](https://github.com/Peepklas/rustleen/actions/workflows/revisar.yml).

Qué se probó a mano, y qué falta, está en [PRUEBAS.md](PRUEBAS.md).

## La página

La carpeta `web` es [la página del proyecto](https://peepklas.github.io/rustleen/). Cada cambio que llega a la rama principal se publica solo. No usa bibliotecas ni hay que compilarla.

Tiene un archivo por idioma: `web/index.html` en español, `web/en/index.html` y `web/pt/index.html`. Los textos que escribe `pagina.js` están al comienzo de ese archivo, y las imágenes con textos tienen una copia en `web/imagenes/en` y `web/imagenes/pt`. Un texto que cambia se cambia en los tres idiomas.

Los fondos son los de la app: la página lee `src/fondos.hlsl` y lo pasa a WebGL. Para verla en tu equipo, copia ese archivo a `web` y abre la carpeta con un servidor, por ejemplo `python -m http.server -d web`.

## Publicar una versión

1. Cambia el número en `Cargo.toml`, `recursos/app.rc`, `recursos/app.manifest` y las tres páginas de `web`. Una prueba avisa si alguno quedó distinto.
2. Escribe qué cambió en `NOVEDADES.md`, y en sus versiones en inglés y en portugués.
3. En la pestaña Actions de GitHub, entra a **Publicar** y aprieta **Run workflow**. GitHub prueba el código, arma el instalador y publica la versión.
