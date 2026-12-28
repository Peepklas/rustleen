# What's new

**English** · [Español](NOVEDADES.md) · [Português](NOVEDADES.pt-BR.md)

## 1.3.0

- **Its own quick panel.** The volume, internet, and battery on the bar open a RUSTLEEN panel, on the screen where you clicked. There you change the volume and choose which speakers or headphones play the sound. If you prefer the Windows one, switch it in Settings > General.
- **A calendar when you click the time,** under the bar where you clicked. Scroll or use the arrows to change months.
- **New right-click menus,** in the app's colors and with an icon on each option.

## 1.2.0

- **New version notice.** When one is out, it shows in the settings and in the bar's menu, with a button to go get it. The app asks GitHub once a day, installs nothing on its own, and you can turn it off in Settings > General.
- **Virtual desktops on the bar.** A new module shows one dot per Windows virtual desktop and marks the one you are on. Click or scroll to switch to the next one. Add it in Settings > Bar.
- **App search.** Alt + Space opens a box where you type part of an app's name and press Enter to open it. You can also add it to the bar as a button, and change or remove the shortcut in Settings > General.
- **Time before hiding.** If the bar or the dock hide on their own, you now choose how many seconds they wait, in Settings > Bar and Settings > Dock.
- **Hide the Windows taskbar.** A new option in Settings > General removes it while RUSTLEEN is open, and brings it back when you quit.
- **The settings window shows on the dock,** like any other open app. That is how you get back to it when the Windows taskbar is hidden.
- **Its own Start menu.** The start button opens a RUSTLEEN menu in the middle of the screen, with a search box, your apps in a grid with the most used ones first and, at the bottom, buttons for settings, lock, sleep, restart, and shut down. Restart and shut down ask for a second click. If you prefer the Windows one, switch it in Settings > General.
- **The Windows key opens RUSTLEEN's own menu,** on the screen where the mouse is. Combinations like Windows + E work as before, and you can turn it off in Settings > General.
- **Its own volume indicator.** Turning the volume up or down shows one in your colors instead of the Windows one. You choose its height, side, size, and how long it stays, in Settings > General.
- **About the keyboard:** for those two things the app watches the keys and holds back the Windows key and the volume keys. For each key it only checks whether it is one of those: it doesn't store or send what you type. With both options off, it watches nothing.
- **Fix:** Wallpaper Engine wallpapers no longer show up twice in the list.
- **Fix:** with the settings window open but behind another one, the bar and the dock hide again. They used to stay on screen and cover other windows.
- **Fix:** when maximized, the settings window sits between the bar and the dock. The bar used to cover its close and minimize buttons.

## 1.1.0

RUSTLEEN now comes in Spanish, English, and Portuguese.

- It starts in your Windows language, and you can change it in General > **Language**. The change shows right away.
- Gallery widgets, dates, numbers, and weather appear in the chosen language.
- In English, numeric dates follow the order used by the country set in Windows: 12/26 or 26/12.
- On first run, the weather city is guessed from the time zone in many more countries.
- The language doesn't travel with configurations saved for sharing.

## 1.0.0

First public release. Up to 0.6.4 the app was called Barra Nativa: the installer replaces it and keeps your settings, your widgets, and whether it started with Windows.

- New logo, in chrome metal.
- General has a button to report a bug or request a feature, and another to view the code.
- Configurations are saved as `.rustleen`. `.barranativa` files can still be loaded.
- Before loading a configuration, the app says which pages its widgets will connect to.

Fixes:

- The animated wallpaper now shows up on Windows 11 24H2 and later. Before, the Windows picture covered it.
- The weather loads. Before, it could stay on “No connection,” because the service sent its reply in a form that Windows doesn't understand.
- Widgets stay visible when you show the desktop with Win+D.
- The app opens even if you closed it moments ago.
- On a PC without a graphics card, the animated wallpaper uses much less processor.

Security:

- Internet requests have a total time limit, don't hand over Windows credentials, and can't be redirected from a public page to a device on your network.
- Other people's configurations can only use `https` pages, and their shortcuts to programs, files, and devices on your network are removed.
- When you save a configuration to share it, addresses that contain a key are removed.
- Images that are too large and SVG drawings made to freeze the app are rejected.
- Windows libraries are loaded only from Windows' own folder.
