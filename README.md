# QrTools

A local QR code generator for Windows: make one code or a whole batch from text, links, Wi-Fi, contacts and more, then save, print or export them as PNG or ZIP.

[![Latest release](https://img.shields.io/github/v/release/MrAurevo/QrTools?style=flat-square&label=&color=e53935)](https://github.com/MrAurevo/QrTools/releases/latest)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=flat-square)](LICENSE)
![Platform: Windows 10/11](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-informational?style=flat-square)

![QrTools](docs/screenshots/ui.png)

## Features

- **Single mode**: text, URL (adds `https://` when missing), Wi-Fi, password (masked field), vCard 3.0 contact, email, phone, SMS, geo location, calendar event, WhatsApp and raw text.
- Live preview, error correction level L/M/Q/H (M by default), PNG size from 256 to 1024 px.
- Save as PNG, print, copy the image or the payload to the clipboard.
- **Batch mode**: one entry per line, or CSV (column 1 = content, column 2 = file name), typed in or imported from a CSV or TXT file; up to 2,000 codes with shared error correction, size (128 to 2048 px) and margin.
- Batch export: a `QrTools/` folder of PNG files, with an optional ZIP, in the folder you choose.
- French and English interface, chosen in the app.
- No account, no telemetry: everything is generated on your PC.

## Download

Get the latest version from [Releases](https://github.com/MrAurevo/QrTools/releases/latest):

- **`QrTools_<version>_x64-setup.exe`**: the installer. It installs for the current user, without administrator rights, and adds a Start menu shortcut. Uninstall it from Windows Settings › Apps. To update, run the newer installer: your preferences are kept.

Check the download against the SHA-256 published with the release:

```powershell
Get-FileHash .\QrTools_2.2.0_x64-setup.exe -Algorithm SHA256
```

```bash
sha256sum QrTools_2.2.0_x64-setup.exe
```

QrTools needs the Microsoft Edge WebView2 runtime, which Windows 10 and 11 normally include; the installer fetches it if it is missing.

> [!NOTE]
> **SmartScreen or antivirus warning?** The app is not code-signed, so Windows SmartScreen may warn about an unknown publisher, and an antivirus may flag it by mistake (false positive). Check that the file comes from the [releases](https://github.com/MrAurevo/QrTools/releases) and that its SHA-256 matches the one published there, then choose "More info" › "Run anyway". If it does not match, do not run it. Never turn off your antivirus for it: when in doubt, build it from source.

Requirements: Windows 10 or 11, 64-bit.

## Privacy

- No telemetry, no account, no analytics. Nothing you type or import is sent anywhere.
- The only network request QrTools makes on its own is the optional version check: it reads the latest release from `api.github.com`. Turn it off in **About**; then QrTools makes no network request except the links you click.
- When a newer version exists, a banner offers to open its release page. The app never downloads or installs anything by itself.
- Everything stays on this PC: your language and update-check choice in `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` (shared with other Mr-Aurevo-X apps), a skipped version in `%LOCALAPPDATA%\Mr-Aurevo-X\QrTools-settings.json`, the WebView2 cache in `%LOCALAPPDATA%\be.mraurevo.qrtools\`. **About** lists these paths.

Details: [PRIVACY.md](PRIVACY.md).

## Build from source

QrTools is a [Tauri 2](https://tauri.app) app: a Rust backend in `src-tauri/` and an HTML/JS interface in `ui/`. You need Node.js, stable Rust (MSVC toolchain) and the WebView2 runtime.

```powershell
npm ci
npm test
cd src-tauri
cargo test
cd ..
npm run desktop
```

Installer (NSIS):

```powershell
.\Build.cmd
```

`Build.cmd` runs `npx tauri build` with `--remap-path-prefix`, so the binary does not carry the builder's user folder. The installer lands in `src-tauri\target\release\bundle\nsis\`, and the app itself is `src-tauri\target\release\qrtools.exe`. `Lancer.cmd` starts the installed app if present, otherwise the local release build, otherwise dev mode.

`ui/vendor/pc-command-kit/` is a copy of the Mr-Aurevo-X UI kit; `ui/legal/` holds the legal texts shown in **About**. More: [RELEASES.md](RELEASES.md), [ISOLATION.md](ISOLATION.md).

### Legacy Python version

Versions up to 2.0.2 were built with Python, pywebview and PyInstaller. That code (`host/`, `QrTools.spec`, `requirements.txt`) and its scripts in `_legacy-python/` are kept for reference only: the current build and installer do not use them, except `host/crypto_donations.json`, which the Rust build embeds. Migration notes: [docs/tauri-migration.md](docs/tauri-migration.md).

## Support the project

If QrTools is useful to you, you can support the author: https://mraurevo.com/#support. Donations are voluntary, not a license fee, and buy no support, update or right; see [TERMS.md](TERMS.md).

## Security

Please report vulnerabilities privately: see [SECURITY.md](SECURITY.md).

## Contributing

Issues are welcome (bugs, ideas); pull requests are not accepted. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Disclaimer

> [!IMPORTANT]
> **Provided as is, without warranty of any kind.** You use it at your own risk. To the extent permitted by law, the author is not liable for any damage or loss of data.
>
> **The only official downloads are the [releases of this repository](https://github.com/MrAurevo/QrTools/releases).** The author is not responsible for copies, modified versions or downloads offered anywhere else.

## License

QrTools is free software under the GNU General Public License, version 3 or later: GPL-3.0-or-later, see [LICENSE](LICENSE) (unofficial French summary: [LICENSE.fr.md](LICENSE.fr.md)). Third-party components are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md); name and logo in [TRADEMARK.md](TRADEMARK.md).

Versions 2.1.1 and earlier were released under the PolyForm Noncommercial License 1.0.0 and stay under that licence.

---

https://mraurevo.com
