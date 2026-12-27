# How the code is organized

**English** · [Español](CODIGO.md) · [Português](CODIGO.pt-BR.md)

| File | What it does |
| --- | --- |
| `main.rs` | App windows and Windows messages |
| `app.rs` | Ties everything together and decides when to show each thing |
| `superficie.rs` | Showing and hiding at a screen edge |
| `barra.rs`, `modulos.rs`, `dock.rs`, `panel.rs`, `menus.rs` | The bar, the dock, and their menus |
| `panel_ajustes.rs`, `ui.rs`, `editor.rs`, `campo.rs` | The settings window, its controls, and the widget editor |
| `ajustes.rs`, `estilos.rs`, `historial.rs` | Settings, ready-made styles, and undo |
| `widgets.rs`, `galeria.txt` | What a widget is, and the ready-made ones |
| `mesa.rs`, `pintar_widget.rs`, `escribir.rs` | The widgets on the desktop |
| `datos.rs`, `clima.rs`, `fuentes.rs`, `espectro.rs` | What the widgets show |
| `musica.rs`, `portada.rs` | What's playing, and its cover art |
| `fondos.rs`, `motor.rs`, `gpu.rs`, `video.rs`, `fondos.hlsl`, `escritorio.rs` | The wallpaper renderer |
| `wallpaper_engine.rs` | The connection to Wallpaper Engine |
| `apps.rs`, `procesos.rs`, `iconos.rs`, `logos.rs`, `ventana_activa.rs` | Open apps, their names, and their images |
| `ayudante.rs` | The thread that finds out what's open, without stalling the bar |
| `archivos.rs`, `caidas.rs` | Saving without losing anything, and reopening after a crash |
| `memoria.rs`, `audio.rs`, `bateria.rs`, `red.rs`, `reloj.rs` | System readings |
| `lienzo.rs`, `texto.rs`, `trazos.rs`, `tema.rs`, `imagenes.rs`, `svg.rs`, `vistas.rs` | Drawing, fonts, icons, colors, and images |
| `internet.rs`, `json.rs`, `etiquetas.rs` | Requesting a page, and reading JSON, HTML, and SVG |
| `instalador.rs` | Installing, updating, removing, and starting with Windows |
| `idioma.rs`, `idiomas/` | The English and Portuguese text, and the ready-made widgets in those languages |

## Design principles

- **Nothing is redrawn unless it changed.** The bar, the dock, and the widgets use the CPU, and only when something they show moves.
- **Anything that can take a while goes on another thread.** That's where other programs and the internet are queried, so that a frozen one doesn't stall the bar.
- **Animated wallpapers run in another process.** It opens only if you set one, and it uses the graphics card.
- **Settings are text.** Anything missing or unrecognized takes its original value, and a new version can read the settings from an old one.

## Languages

In the code, text is written in Spanish. Text that's shown goes through `tr("…")`, which swaps it for the version in the chosen language. Text with data inside goes through `tr_con("Cerrar las {n} ventanas", …)`, because in another language the data may go in a different order.

Translations are in `src/idiomas/en.txt` and `src/idiomas/pt.txt`, with one line per string: the Spanish text, ` = `, and its translation. Anything that isn't there is shown in Spanish.

- **Add a string:** write it in Spanish inside `tr` and add it to both files. The tests fail if it's missing from either one, and also if a string is left that nothing uses anymore.
- **Two translations for the same string:** tell them apart with a note in square brackets at the end, as in `tr("Fondo [del widget]")`. The note is never shown.
- **What doesn't go through `tr`:** the names of the days and months, which are in `reloj.rs`, and the ready-made widgets, which have one file per language (`galeria.txt` and the ones in `src/idiomas`).
- **Add a language:** add it to `Idioma` in `idioma.rs`, with its text file; to the names in `reloj.rs`; to the gallery in `widgets.rs`, with its file; and to the `Op::Idioma` option in `ajustes.rs`.

What gets saved doesn't depend on the language: settings and widgets always use the same keys, such as `fecha = corta` or `{hora}`.

## Build

On Windows, with [Rust](https://rustup.rs) 1.88 or later and the Visual Studio C++ tools:

```
cargo build --release
```

`.cargo/config.toml` holds the protections for the finished program, with an explanation of each one.

The `--features demo` option is only for testing: it fakes the volume, the battery, the weather, the music, and the Windows language on a PC that doesn't have them. Published releases don't include it.

## Test

```
cargo test -- --test-threads=1
```

They run one at a time because some of them use the same file or the same part of Windows.

With every change, GitHub runs those tests and then uses the app on three versions of Windows, with `pruebas/en_windows.ps1`: it installs the app, takes screenshots of it, updates it, and removes it. The screenshots are at the bottom of the page for each [run](https://github.com/Peepklas/rustleen/actions/workflows/revisar.yml).

[PRUEBAS.en.md](PRUEBAS.en.md) lists what was tested by hand, and what's left.

## The website

The `web` folder is the [project website](https://peepklas.github.io/rustleen/en/). Every change that reaches the main branch is published automatically. It uses no libraries and doesn't need to be built.

It has one file per language: `web/index.html` in Spanish, `web/en/index.html`, and `web/pt/index.html`. The text that `pagina.js` writes is at the top of that file, and images with text have a copy in `web/imagenes/en` and `web/imagenes/pt`. When a text changes, change it in all three languages.

The wallpapers are the ones from the app: the page reads `src/fondos.hlsl` and converts it to WebGL. To see it on your computer, copy that file into `web` and open the folder with a server, for example `python -m http.server -d web`.

## Publish a release

1. Change the number in `Cargo.toml`, `recursos/app.rc`, `recursos/app.manifest`, and the three pages in `web`. A test tells you if one of them was left different.
2. Write what changed in `NOVEDADES.md`, and in its English and Portuguese versions.
3. In the Actions tab on GitHub, open **Publicar** and click **Run workflow**. GitHub tests the code, builds the installer, and publishes the release.
