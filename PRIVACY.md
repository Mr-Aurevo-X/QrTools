# Privacy — QrTools

Publisher: Mr-Aurevo-X · Product: QrTools

QrTools generates QR codes on your computer. It has no account, no analytics, no telemetry and
no crash reporting. Mr-Aurevo-X runs no server and receives nothing from the app.

## 1. Network

| When | Request | Who receives it | What is sent |
|---|---|---|---|
| A moment after start-up, **only if** "Check for new versions on GitHub" is on in **About** (on by default) | `GET https://api.github.com/repos/Mr-Aurevo-X/QrTools/releases/latest` | GitHub (Microsoft) | Your IP address and the usual headers of the Microsoft Edge WebView2 browser engine (user agent, language). No content you typed, no identifier. |

Turn the check off in **About**: QrTools then makes no network request on its own.

Nothing else leaves the PC by itself. The texts you type, the files you import and the QR codes
you make are never sent anywhere.

Links you click open in your default browser and are then governed by those sites' own
policies:

- **Open on GitHub** (update banner): the release page on `github.com`;
- **Discord**: `discord.com`;
- **Crypto tips**: nothing is opened; the address you choose is copied to the clipboard.

## 2. What is stored on this PC

| What | Where |
|---|---|
| Language, update-check choice (shared with other Mr-Aurevo-X apps; QrTools also reads the accent colour and theme from it) | `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` |
| A version you chose to skip in the update banner | `%LOCALAPPDATA%\Mr-Aurevo-X\QrTools-settings.json` |
| Cache of the WebView2 browser engine | `%LOCALAPPDATA%\be.mraurevo.qrtools\` |
| Image sent to the printer by **Print** | `%TEMP%\QrTools_<number>.png` |
| PNG and ZIP files you export | The file or folder you choose |
| Text, image or address you copy | The Windows clipboard |

QrTools does not keep a history of the codes you generate. **About** lists the paths above.

## 3. How to erase everything

1. Uninstall QrTools from Windows Settings › Apps (or delete the portable `QrTools.exe`).
2. Delete `%LOCALAPPDATA%\be.mraurevo.qrtools\` and `%LOCALAPPDATA%\Mr-Aurevo-X\QrTools-settings.json`.
3. Delete `%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json` only if no other Mr-Aurevo-X app
   still uses it.
4. Delete the `QrTools_*.png` files in `%TEMP%` and the files you exported.

## 4. Contact

<https://github.com/Mr-Aurevo-X/QrTools/issues> (public) or, for security problems,
[SECURITY.md](SECURITY.md) (private).
