# Security

**English** · [Español](SECURITY.es.md) · [Português](SECURITY.pt-BR.md)

## Report a vulnerability

If you find something that would let someone harm a computer or read another person's data, don't post it in the issues. Report it privately with [this form](https://github.com/Peepklas/rustleen/security/advisories/new) and include:

- which version you're using (it's shown at the bottom of the General page);
- how to reproduce it, step by step;
- what someone could do with it.

Ordinary bugs go in the [issues](https://github.com/Peepklas/rustleen/issues/new/choose).

This is a one-person project, so there's no guaranteed response time. Fixes ship in the latest release: older ones aren't patched.

## What the app reads

To do its job, it looks at which windows you have open and their titles, what's playing, the volume, the battery, the network, and how much processor, memory, and disk are in use. None of that leaves your PC.

It doesn't read what you type in other programs. It also has no accounts, ads, or usage statistics. The [Privacy section](README.md#privacy) lists everything it requests from the internet.

## How it protects you

- **No special permissions.** It doesn't ask to run as administrator. The program and its settings stay only in the account of the person who installs it, and removing the app deletes them.
- **Internet.** Each request has a time limit and a size limit. The app doesn't hand your Windows credentials to any page, and it won't follow a public page that tries to redirect it to a device on your network.
- **Images.** SVG drawings are read with the app's own reader, which doesn't run programs or open outside files. Images that are too large are rejected before they're opened.
- **Other people's configurations.** Before loading one, the app says which pages its widgets will connect to. If you didn't save it yourself, it loads without shortcuts to programs, files, or devices on your network.
- **Libraries.** The program loads Windows libraries only from Windows' own folder, so nobody can slip a fake one in next to it.
- **Dependencies.** The only outside code in the program is the Rust standard library and Microsoft's libraries for talking to Windows. Every week, and every time they change, they're checked for known vulnerabilities.
- **Downloads.** GitHub builds each release from this code and leaves a signed attestation. The [README](README.md#check-your-download) explains how to check it.

## What it doesn't cover

- Settings, notes, and tasks are saved as unencrypted text. Any program you run with your account can read them: don't keep passwords there.
- The app doesn't have a digital signature yet, so Windows can't tell you who made it.
- A widget with `{dato}` connects to the address you choose. That page can see your internet address, like any page you visit.
