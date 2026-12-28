# What's been tested and what's left

**English** · [Español](PRUEBAS.md) · [Português](PRUEBAS.pt-BR.md)

## On real Windows

With every change, GitHub runs the app on three machines: Windows 11 (on an ARM processor), Windows Server 2025, which shares its base with Windows 11, and Windows Server 2022, which shares it with Windows 10. There it checks that:

- the app installs, updates while it's open, and leaves no files, shortcuts, or registry entries when removed;
- the bar, the dock, and the widgets are visible, also when showing the desktop with Win+D;
- the animated wallpaper stays behind the icons;
- the weather and the exchange rate load;
- it recovers from damaged settings, and reopens even if it was closed moments ago;
- sitting idle with six widgets, it uses less than 1% of one processor core. Memory stayed between 6 and 16 MB. On a PC with two screens it has been seen near 30 MB.

On a Windows 11 PC with two displays at different scaling, the following was also checked, with earlier versions:

- The logos of 343 pages: 333 returned one, and 287 returned one that was 48 points or larger.
- The icons of the 168 installed apps.
- Simulated Windows events: volume, speakers, sleep and wake, theme, monitors, and Explorer restarts. Memory and resource use didn't grow.
- Internet speed, and Spotify's cover art while paused.

## In a simulator

On Wine, which imitates Windows:

- Every control in settings and in the widget editor was tried. Each one was checked to make sure the change is saved, can be undone, and can be redone.
- The app was used at random, with clicks and key presses mixed with Windows events.
- It was fed deliberately damaged files, images, and internet replies.
- It was checked on screens from 1366 × 768 to 2560 × 1600, including a vertical one, and at scaling from 100% to 200%.
- Settings, the widget editor, and the menus were reviewed in Spanish, English, and Portuguese, to make sure every piece of text fits in its space. The language was also switched while the app was open.

## What's left

GitHub's computers have no graphics card, sound, or battery, so the following hasn't been checked. If you can try any of these, [tell us how it went](https://github.com/Peepklas/rustleen/issues/new/choose):

- Everything, on a real Windows 10 PC.
- How much the animated wallpapers ask of a graphics card.
- That the wallpaper comes back when the graphics card restarts, and that Wallpaper Engine responds to commands.
- That the app reopens on its own after an error.
- The cover art from the browser, and from Spotify while it's playing.
- That the sound waves follow the music.
- A widget changing size when you move it to a display with different scaling.
- That photos from a phone show up right side up.
