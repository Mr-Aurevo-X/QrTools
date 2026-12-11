# QrTools

[![License: PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-blue)](LICENSE)

Multi-payload QR code generator for Windows: 100% local, free, no account, no telemetry.
Make one QR code at a time or a whole batch, then export PNG files or a ZIP.

![QrTools](docs/screenshots/ui.png)

## Download

Get the latest release from [Releases](https://github.com/Mr-Aurevo-X/QrTools/releases/latest):

- **`QrTools_<version>_x64-setup.exe`**: the recommended installer. It installs per user (no admin rights), adds a Start menu entry and an uninstaller (Settings › Apps).
- **`QrTools.exe`**: the same app as a single portable file, with no install.

Your preferences are kept when you update from an older version.

The binaries are not Authenticode-signed (no paid code-signing certificate), so Windows SmartScreen may warn that the app is "potentially unsafe". That is a reputation warning, not an antivirus verdict: choose "More info" › "Run anyway", or build it yourself from source (see below).

Requirements: Windows 10 or 11, 64-bit, with the Microsoft Edge WebView2 Runtime (included in Windows 11 and up-to-date Windows 10).

## Features

### Single mode

- Payload types: text, URL (adds `https://` when missing), Wi-Fi (`WIFI:T:…;S:…;P:…;H:…;;`), password (masked field), vCard 3.0 contact, email (`mailto:`), phone, SMS, geo location, calendar event (`VEVENT`), WhatsApp (`wa.me`) and raw text.
- Live preview, error correction level L/M/Q/H (M by default), PNG size from 256 to 1024 px.
- Save as PNG, print, copy the image or the payload to the clipboard.

### Batch mode

- One entry per line, or CSV (column 1 = content, column 2 = file name).
- Import a CSV or TXT file, preview the first code, see the entry count.
- Shared error correction, size (128 to 2048 px) and margin settings.
- Exports a `QrTools/` folder of PNG files, with an optional ZIP, into the folder you choose.

## Privacy and updates

- QR codes are generated on your computer. Nothing you type is sent anywhere.
- The only optional network call is an update check at startup against the GitHub Releases API (`api.github.com`). It never blocks the app and can be turned off in **About**.
- When a newer version exists, a banner offers to open the release page. The app never downloads or installs anything on its own.
- Updates are not guaranteed: there is no obligation to publish future versions.

See [PRIVACY.md](PRIVACY.md), [TERMS.md](TERMS.md) and [SECURITY.md](SECURITY.md).

## Build from source

QrTools is a [Tauri 2](https://tauri.app) app: a Rust backend (`src-tauri/`, crates `qrcode`, `image`, `zip`, `arboard`) and an HTML/JS interface (`ui/`, bridged by `ui/tauri-bridge.js`).

Prerequisites: Node.js, Rust with the MSVC toolchain, and WebView2.

```powershell
npm install
npm run desktop   # dev mode: serves ui/ directly with hot reload
```

Build the NSIS installer:

```powershell
.\Build.cmd       # or: npx tauri build
```

The installer is written to `src-tauri\target\release\bundle\nsis\`.

`Lancer.cmd` starts the installed app if present, otherwise the local release build, otherwise dev mode.

The files in `ui/vendor/` and `ui/legal/` come from a shared UI kit and legal pack. They are synced by script and should not be edited by hand.

### Legacy Python version

Versions up to 2.0.2 were built with Python, pywebview and PyInstaller. That code (`host/`, `QrTools.spec`, `requirements.txt`) stays in the repository for reference, and its scripts are in `_legacy-python/`. See [docs/tauri-migration.md](docs/tauri-migration.md) for the migration notes.

## Contributing

This repository is a read-only distribution: pull requests and issues are not accepted. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Support

QrTools is free. Optional tips are welcome:

[![Crypto](https://img.shields.io/badge/Crypto-tips-f7931a?style=for-the-badge&logo=bitcoin&logoColor=050807&labelColor=050807)](https://github.com/Mr-Aurevo-X#user-content-support)

[Discord](https://discord.com/users/406891052516114442) · [Crypto tips](https://github.com/Mr-Aurevo-X#user-content-support)

## License

Copyright (c) 2026 Mr-Aurevo-X.

QrTools is source-available under the [PolyForm Noncommercial License 1.0.0](LICENSE): free for personal and other noncommercial use, commercial use requires a separate written agreement.

- [LICENSE](LICENSE): full license text (a French informative translation is in [LICENSE.fr.md](LICENSE.fr.md))
- [NOTICE](NOTICE): required notice and third-party credits
- [TRADEMARK.md](TRADEMARK.md): the QrTools and Mr-Aurevo-X names and logos are not licensed
