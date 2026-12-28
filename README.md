<p align="center"><img src="docs/imagenes/logo.png" width="180" alt="RUSTLEEN logo: a chrome R with a star"></p>

<h1 align="center">RUSTLEEN</h1>

<p align="center"><b>English</b> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português</a></p>

A bar, a dock, widgets, and animated wallpapers for Windows 10 and 11. It's written in Rust, doesn't bundle a browser, and you customize everything from one window. It comes in Spanish, English, and Portuguese.

[![A 47-second video of RUSTLEEN](docs/imagenes/en/video.jpg)](https://peepklas.github.io/rustleen/en/#video)

**[Download](https://github.com/Peepklas/rustleen/releases/latest/download/Instalar-RUSTLEEN.exe)** · [Website, where you can try the wallpapers and the dock](https://peepklas.github.io/rustleen/en/) · [User guide](docs/GUIA.en.md) · [Report a bug or request a feature](https://github.com/Peepklas/rustleen/issues/new/choose)

## What you get

- **Bar:** time, active window, music, weather, volume, battery, and more. You choose what goes on it, on which side, and in what order.
- **Dock:** your apps with their images, an indicator on the open ones, and the cover art of what's playing.
- **Widgets:** 23 ready to use. You can take any of them apart, and you can also build your own.
- **Wallpapers:** six animated ones, your photos and videos, or Wallpaper Engine if you have it.
- **Styles:** 12 to start from. From there you can change the colors, the font, the borders, and the corners.
- **Languages:** Spanish, English, and Portuguese. It starts in your Windows language, and you can change it in settings.

![The desktop with the bar at the top, the dock at the bottom, four widgets, and the Aurora wallpaper](docs/imagenes/en/escritorio.jpg)

| | |
| --- | --- |
| ![Appearance page in settings](docs/imagenes/en/apariencia.png) | ![Bar page in settings](docs/imagenes/en/barra.png) |
| ![Widgets page in settings](docs/imagenes/en/widgets.png) | ![Wallpaper page in settings](docs/imagenes/en/fondo.png) |

The screenshots show the app running in a Windows simulator, with made-up apps and songs.

## Install

1. Download [`Instalar-RUSTLEEN.exe`](https://github.com/Peepklas/rustleen/releases/latest/download/Instalar-RUSTLEEN.exe). It's always the latest version.
2. Open it. It doesn't ask for administrator permission: it installs in your account only, adds a shortcut to the desktop and another to the Start menu, and opens.

To update, open the new installer. Your settings and widgets are kept. To remove it: Settings > Apps > Installed apps > RUSTLEEN.

Up to version 0.6.4, this app was called **Barra Nativa**. If you have it, the installer replaces it and keeps your settings.

### If Windows blocks it

The program doesn't have a digital signature yet, so Windows may warn you that it doesn't recognize it. If you have **Smart App Control** turned on, it blocks the app and doesn't let you make an exception.

Don't turn that protection off for this app alone: while it's off, Windows no longer stops unknown programs. What RUSTLEEN still needs is a signature.

### Check your download

GitHub builds each release from this code and leaves a signed attestation. With [GitHub CLI](https://cli.github.com) you can verify that your file is that exact one:

```
gh attestation verify Instalar-RUSTLEEN.exe --repo Peepklas/rustleen
```

## Privacy

It has no accounts, ads, or usage statistics. It connects to the internet only for this:

- **Weather:** the city you typed is sent to [Open-Meteo](https://open-meteo.com).
- **Exchange rate:** the value comes from [ExchangeRate-API](https://www.exchangerate-api.com).
- **Widgets with `{dato}`:** the address you choose.
- **Logos:** each page you have in your shortcuts, or open as an app in the dock, gets one request for its logo once a month.
- **New version:** once a day it asks GitHub which one is the latest. It sends nothing of yours and installs nothing, and you can turn it off in Settings > General.

The Windows key opens the app's menu, and the volume keys show its indicator. To do that it watches the keyboard, but for each key it only checks whether it is one of those: it doesn't store or send what you type. You can turn it off in Settings > General.

Your settings, notes, and tasks stay on your PC, in `%APPDATA%\RUSTLEEN`. They're unencrypted text files, so don't keep passwords there.

[SECURITY.md](SECURITY.md) explains how the app is protected and how to report a security flaw privately if you find one.

## Status

1.0.0 was the first public release, and 1.1.0 added English and Portuguese. Every change is tested on three versions of Windows, but some things can only be tested on a PC with a graphics card, sound, or a battery: [docs/PRUEBAS.en.md](docs/PRUEBAS.en.md) lists what has been checked and what hasn't. If something doesn't work for you, [report it](https://github.com/Peepklas/rustleen/issues/new/choose).

## Contributing

Bugs, ideas, and changes are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) explains how to send them, and [docs/CODIGO.en.md](docs/CODIGO.en.md) explains how the program is organized.

To build it you need [Rust](https://rustup.rs) 1.88 or later, on Windows:

```
cargo build --release
```

The program ends up in `target\release\rustleen.exe`. If you rename it to `Instalar-RUSTLEEN.exe`, it works as an installer.

## License

Copyright © 2026 Peepklas.

RUSTLEEN is free software. You can use it, copy it, change it, and share it under the [GNU General Public License](LICENSE) (GPL), version 3 or any later version. If you distribute it, with or without changes, you have to:

- keep the copyright notices and this same license;
- also provide the complete code, with your changes;
- say that you changed it, and when.

It comes with no warranty.

Also, under the [additional terms](AVISO.en.md#additional-terms), a modified version has to have a different name and a different icon, and say that it comes from RUSTLEEN. That way nobody confuses it with this one.

Parts that come from other projects are listed in [LICENCIAS-DE-TERCEROS.md](LICENCIAS-DE-TERCEROS.md).

RUSTLEEN is an independent project. It isn't affiliated with Seelen UI, the Rust Foundation, Microsoft, Wallpaper Engine, or Spotify. Their names belong to their owners, and they're used here only to say what the app works with.
