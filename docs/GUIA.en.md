# User guide

**English** · [Español](GUIA.md) · [Português](GUIA.pt-BR.md)

- [Customize](#customize)
- [Language](#language)
- [Bar and dock](#bar-and-dock)
- [Widgets](#widgets)
- [Music and cover art](#music-and-cover-art)
- [App images](#app-images)
- [Wallpapers](#wallpapers)
- [With Seelen UI](#with-seelen-ui)
- [Save and share your style](#save-and-share-your-style)
- [If something goes wrong](#if-something-goes-wrong)
- [What it doesn't do](#what-it-doesnt-do)

## Customize

When you open the app, you see its settings. You can also get there by right-clicking the bar, the dock, or a widget. Changes show right away, and **Undo** (Ctrl+Z) works for all of them.

| Tab | What you can change |
| --- | --- |
| Appearance | 12 ready-made styles, light or dark mode, colors, font, corners, and borders |
| Bar | Which items it has, on which side, and in what order; top or bottom; islands, full width, or no background; custom text; date and time |
| Dock | Bottom or sides, size, spacing, transparency, magnification on hover, the open app indicator, and each app's image |
| Widgets | Add from the gallery, change the ones you have, or build your own |
| Wallpaper | Animated ones, your photos and videos, or Wallpaper Engine |
| General | Start with Windows, the language, which displays it shows on, saving or loading your configuration, reporting a bug, and quitting the app |

You can turn off the bar and the dock separately, for example to use only the widgets.

## Language

RUSTLEEN comes in Spanish, English, and Portuguese. It starts in your Windows language, and you can change it in General > **Language**. The change shows right away.

- Gallery widgets appear in the chosen language. The ones already on your desktop don't change: they're yours, and they say what you wrote.
- Dates, day names, and numbers follow the conventions of each language.
- If your Windows is in another language, the app starts in English.

## Bar and dock

| Where | Action | Result |
| --- | --- | --- |
| Dock | Click an app | Opens it, brings it to the front, or minimizes it |
| Dock | Middle-click | Opens another window |
| Dock | Drag an icon | Changes the order |
| Dock | Right-click an app | Its windows, pin, unpin, change the image, and close |
| Bar | Click **RAM** | Compares with Seelen UI |
| Bar | Scroll or click on the volume | Changes it, or opens the quick panel |
| Bar | Scroll or click on the virtual desktops | Switches to the next one |
| Keyboard | Alt + Space | Opens the app search |

If you set them to hide, they appear when you move the mouse to their edge of the screen. You can click right from there, without having to aim at the icon. They don't pop up over a full-screen game or video.

## Widgets

The gallery has 23 ready to use: clocks, weather, music, cover art, calendar, system status, battery, notes, tasks, shortcuts, photos, countdown, exchange rate, and others. One click puts a widget on the desktop.

On the desktop:

- Drag them to move them. They snap to the screen edges and to each other.
- Resize them from the dot that shows up in the corner when you hover over them.
- Type directly into notes and tasks. Scroll long lists with the mouse wheel.
- Right-click them to customize, duplicate, keep them on top of other windows, or remove them.

Each widget is made of pieces, so you can take any of them apart in the editor. With **Blank** you build one from scratch using 15 kinds of pieces: text, bar, ring, chart, image, shape, analog clock, calendar, weather icon, forecast, sound waves, button, note, task list, and shortcuts.

Text can include data that updates on its own, such as `{hora}`, `{temperatura}`, or `{cpu}`. The editor lets you insert them with one click. The `{dato}` value is read from wherever you want:

- An internet address. If it replies in JSON, you say which part to take, such as `rates.CLP`.
- A text file on your PC. The widget updates a few seconds after you save the file.

The data names are written the same way in all three languages:

| Data | What it shows |
| --- | --- |
| `{hora}` | Time |
| `{fecha_larga}` | Full date |
| `{saludo}` | Greeting |
| `{usuario}` | Your name |
| `{temperatura}` | Temperature |
| `{cpu}` | CPU |
| `{cancion}` | Song |
| `{dato}` | Internet data |
| `{hora_segundos}` | Time with seconds |
| `{h}` | Hour only |
| `{min}` | Minutes |
| `{seg}` | Seconds |
| `{ampm}` | AM or PM |
| `{fecha}` | Short date |
| `{dia_semana}` | Day of the week |
| `{dia}` | Day number |
| `{mes}` | Month |
| `{año}` | Year |
| `{artista}` | Artist |
| `{clima}` | Weather conditions |
| `{sensacion}` | Feels like |
| `{maxima}` | High |
| `{minima}` | Low |
| `{lluvia}` | Chance of rain |
| `{humedad}` | Humidity |
| `{ciudad}` | City |
| `{ram}` | Memory |
| `{ram_usada}` | Memory used |
| `{disco}` | Disk |
| `{disco_libre}` | Free disk space |
| `{bajada}` | Download |
| `{subida}` | Upload |
| `{bateria}` | Battery |
| `{volumen}` | Volume |
| `{encendido}` | Uptime |
| `{faltan_dias}` | Days left |

## Music and cover art

The dock, the widgets, and the bar show the cover art of what's playing, with the player's icon in a corner. It works with Spotify, with your browser, and with any program that tells Windows what it's playing.

- If several players are open, it follows the one that's playing.
- When the song changes, the cover art is double-checked for a few seconds, because many players send the previous one first.
- If the song has no cover art, the player's icon takes its place.
- Spotify stops sending it when it's opened with the song paused. That's why the app remembers the last one it saw.
- The dock card and widgets with the **Cover art** background take on its colors.

## App images

Each app, folder, or page has its own image:

- Pages use their logo, which is requested from the page itself. The app looks for the sharpest one the page offers, even if it's an SVG drawing.
- Google services share an address and ask you to sign in before showing anything, so the app uses the logo that Google publishes for each one.
- Very small icons, or ones that come already enlarged, sit on a backing plate so they don't look blurry. The plate is light or dark depending on the icon, so the icon stands out.
- Apps that open through another program, such as Steam games or Overwolf apps, show their own icon, not the icon of the program that opens them.
- Some pages block programs and don't hand over their logo. Those get your browser's icon.
- You can give any of them another image: in Dock > **Your apps**, by right-clicking in the dock, or in the shortcuts editor. You can use photos, icons, and other programs.

## Wallpapers

It comes with six animated wallpapers, with your choice of colors and speed. It also shows your photos and videos, and it can control Wallpaper Engine if you have it installed. They pause when a window covers them or when you're on battery power.

They run at 30 frames per second. The ones with soft blobs are drawn with fewer pixels than the screen has, which looks the same and is easier on the graphics card. On a PC without a graphics card, or one that's missing its driver, Windows emulates the card on the processor: there, the wallpapers are drawn in a simpler way and ten times per second, so they don't slow down everything else.

## With Seelen UI

The first time, it reads your [Seelen UI](https://github.com/eythaann/Seelen-UI) configuration, if you have it, without modifying it: pinned apps, dock measurements, what hides, and whether the time uses AM and PM. You can do it again in General > **Import my apps and sizes**.

While Seelen UI is open and showing its bar or dock, RUSTLEEN hides its own so they don't sit on top. You can still see them while settings are open, to try out changes. You can turn this off in General.

### Compare RAM

1. Leave Seelen UI open and wait a minute for it to settle.
2. Click **Compare RAM** in General.
3. **Copy result** puts the figures on the clipboard.

The figure is private memory in use, measured the same way for both. For Seelen UI, it counts its program, its service, and the WebView2 processes that depend on it. Programs you open from its dock aren't counted.

Seelen UI does more than this app. For a fair comparison, leave only its bar and dock turned on.

## Save and share your style

General > **Save to a file** saves the colors, the bar, the dock, and the widgets. If there are notes, tasks, photos, or shortcuts, it asks first: **Yes** includes them and works as a backup, and **No** leaves them out so you can share the file.

When you load a file, the app tells you which pages its widgets will connect to. If it has shortcuts to programs, files, or devices on your network, it asks whether you saved it yourself. If it's someone else's, it loads without them.

## If something goes wrong

- **Settings get damaged:** next to each file there's a copy of the previous version, ending in `.anterior`. If the main one can't be read, that copy is used.
- **It closes because of an error:** it reopens on its own and logs the error in `errores.txt`, next to the settings. If it crashes right after opening, or five times in a row, it shows the error instead of trying again.
- **The animated wallpaper turns off:** this happens when the graphics card restarts, for example while its driver updates. The wallpaper rebuilds itself. If that doesn't work after several tries, the app tells you and the Windows wallpaper stays.
- **The weather doesn't show up:** the widget and settings say why. It may be that the city wasn't found, there's no connection, or the service replied with an error.

Your settings are in `%APPDATA%\RUSTLEEN`. If the problem continues, [report it here](https://github.com/Peepklas/rustleen/issues/new/choose).

## What it doesn't do

It has no system tray, keyboard switcher, or Bluetooth panel. It also doesn't hide the Windows taskbar: if the taskbar is visible, the dock sits above it.
