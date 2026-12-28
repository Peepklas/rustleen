<p align="center"><img src="docs/imagenes/logo.png" width="180" alt="Logo de RUSTLEEN: una R cromada con una estrella"></p>

<h1 align="center">RUSTLEEN</h1>

<p align="center"><a href="README.md">English</a> · <b>Español</b> · <a href="README.pt-BR.md">Português</a></p>

Una barra, un dock, widgets y fondos animados para Windows 10 y 11. Está escrita en Rust, no lleva un navegador adentro y todo se personaliza desde una ventana. Viene en español, inglés y portugués.

[![Video de RUSTLEEN, de 47 segundos](docs/imagenes/video.jpg)](https://peepklas.github.io/rustleen/#video)

**[Descargar](https://github.com/Peepklas/rustleen/releases/latest/download/Instalar-RUSTLEEN.exe)** · [Página, para probar los fondos y el dock](https://peepklas.github.io/rustleen/) · [Guía de uso](docs/GUIA.md) · [Avisar de un error o pedir una mejora](https://github.com/Peepklas/rustleen/issues/new/choose)

## Qué trae

- **Barra:** hora, ventana activa, música, clima, volumen, batería y más. Eliges qué lleva, en qué lado y en qué orden.
- **Dock:** tus apps con su imagen, la marca de las que están abiertas y la portada de lo que suena.
- **Widgets:** 23 listos para usar. Cada uno se puede desarmar, y también puedes armar los tuyos.
- **Fondos:** seis animados, tus fotos y videos, o Wallpaper Engine si lo tienes.
- **Estilos:** 12 para partir. Después se cambian los colores, la letra, los bordes y las esquinas.
- **Idiomas:** español, inglés y portugués. Parte en el de Windows, y se cambia en los ajustes.

![El escritorio con la barra arriba, el dock abajo, cuatro widgets y el fondo Aurora](docs/imagenes/escritorio.jpg)

| | |
| --- | --- |
| ![Página Apariencia de los ajustes](docs/imagenes/apariencia.png) | ![Página Barra de los ajustes](docs/imagenes/barra.png) |
| ![Página Widgets de los ajustes](docs/imagenes/widgets.png) | ![Página Fondo de los ajustes](docs/imagenes/fondo.png) |

Las capturas son de la app funcionando en un simulador de Windows, con apps y canciones inventadas.

## Instalar

1. Descarga [`Instalar-RUSTLEEN.exe`](https://github.com/Peepklas/rustleen/releases/latest/download/Instalar-RUSTLEEN.exe). Siempre es la última versión.
2. Ábrelo. No pide permisos de administrador: se instala solo en tu cuenta, deja un acceso directo en el Escritorio y otro en el menú Inicio, y se abre.

Para actualizar, abre el instalador nuevo. Tus ajustes y widgets se conservan. Para quitarla: Configuración > Aplicaciones > Aplicaciones instaladas > RUSTLEEN.

Hasta la versión 0.6.4 esta app se llamaba **Barra Nativa**. Si la tienes, el instalador la reemplaza y se queda con tus ajustes.

### Si Windows la bloquea

El programa todavía no tiene firma digital, así que Windows puede avisar que no lo conoce. Si tienes activado el **Control inteligente de aplicaciones**, lo bloquea y no permite hacer una excepción.

No apagues esa protección solo por esta app: mientras está apagada, Windows deja de frenar los programas desconocidos. Lo que falta es que RUSTLEEN lleve una firma.

### Comprobar la descarga

GitHub arma cada versión a partir de este código y deja una constancia firmada. Con [GitHub CLI](https://cli.github.com) puedes comprobar que tu archivo es ese mismo:

```
gh attestation verify Instalar-RUSTLEEN.exe --repo Peepklas/rustleen
```

## Privacidad

No tiene cuentas, publicidad ni estadísticas de uso. Se conecta a internet solo para esto:

- **Clima:** la ciudad que escribiste se envía a [Open-Meteo](https://open-meteo.com).
- **Dólar:** el valor viene de [ExchangeRate-API](https://www.exchangerate-api.com).
- **Widgets con `{dato}`:** la dirección que tú elijas.
- **Logos:** cada página que tengas en tus accesos, o abierta como app en el dock, recibe un pedido por su logo una vez al mes.
- **Versión nueva:** una vez al día le pregunta a GitHub cuál es la última. No envía nada tuyo ni instala nada, y se apaga en Ajustes > General.

La tecla Windows abre el menú de la app y las de volumen muestran su aviso. Para eso mira el teclado, pero de cada tecla solo ve si es una de esas: no guarda ni envía lo que escribes. Se apaga en Ajustes > General.

Tus ajustes, notas y tareas quedan en tu equipo, en `%APPDATA%\RUSTLEEN`. Son archivos de texto sin cifrar, así que no guardes ahí contraseñas.

En [SECURITY.es.md](SECURITY.es.md) está cómo se protege la app y cómo avisar en privado si encuentras una falla de seguridad.

## Estado

La 1.0.0 fue la primera versión pública, y la 1.1.0 sumó el inglés y el portugués. Con cada cambio se prueba en tres versiones de Windows, pero faltan cosas que necesitan un PC con tarjeta de video, sonido o batería: en [docs/PRUEBAS.md](docs/PRUEBAS.md) está lo que se revisó y lo que no. Si algo no te funciona, [cuéntalo](https://github.com/Peepklas/rustleen/issues/new/choose).

## Colaborar

Los errores, las ideas y los cambios son bienvenidos. En [CONTRIBUTING.es.md](CONTRIBUTING.es.md) está cómo enviarlos, y en [docs/CODIGO.md](docs/CODIGO.md) cómo está organizado el programa.

Para compilarla necesitas [Rust](https://rustup.rs) 1.88 o posterior, en Windows:

```
cargo build --release
```

El programa queda en `target\release\rustleen.exe`. Si le cambias el nombre a `Instalar-RUSTLEEN.exe`, funciona como instalador.

## Licencia

Copyright © 2026 Peepklas.

RUSTLEEN es software libre. Puedes usarla, copiarla, cambiarla y compartirla según la [Licencia Pública General de GNU](LICENSE) (GPL), versión 3 o cualquiera posterior. Si la repartes, con cambios o sin ellos, tienes que:

- mantener los avisos de autor y esta misma licencia;
- entregar también el código completo, con tus cambios;
- decir que la cambiaste, y cuándo.

Se entrega sin ninguna garantía.

Además, según las [condiciones adicionales](AVISO.md#condiciones-adicionales), una versión modificada tiene que llevar otro nombre y otro ícono, y decir que viene de RUSTLEEN. Así nadie la confunde con esta.

Las partes que vienen de otros proyectos están en [LICENCIAS-DE-TERCEROS.md](LICENCIAS-DE-TERCEROS.md).

RUSTLEEN es un proyecto independiente. No tiene relación con Seelen UI, la Rust Foundation, Microsoft, Wallpaper Engine ni Spotify. Sus nombres son de sus dueños, y aquí solo dicen con qué funciona la app.
