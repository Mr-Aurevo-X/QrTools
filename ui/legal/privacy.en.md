Privacy — QrTools

Publisher: Mr-Aurevo-X · Product: QrTools

QrTools generates QR codes on your computer. No account, no analytics, no telemetry, no crash reporting. Mr-Aurevo-X runs no server and receives nothing from the app.

1. Network
One automatic request, and only if "Check for new versions on GitHub" is on in About (on by default): shortly after start-up, GET https://api.github.com/repos/Mr-Aurevo-X/QrTools/releases/latest. GitHub (Microsoft) receives your IP address and the usual headers of the WebView2 engine (user agent, language). Nothing you typed, no identifier.
Turn the option off in About: QrTools then makes no network request on its own.
The texts you type, the files you import and the QR codes you make are never sent anywhere.
Links you click open in your browser under those sites' own policies: "Open on GitHub" (github.com), "Discord" (discord.com). "Crypto tips" opens nothing: the address you choose is copied to the clipboard.

2. What is stored on this PC
- Language and update-check choice (file shared with other Mr-Aurevo-X apps; QrTools also reads the accent colour and theme from it): %LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json
- Version skipped in the update banner: %LOCALAPPDATA%\Mr-Aurevo-X\QrTools-settings.json
- WebView2 engine cache: %LOCALAPPDATA%\be.mraurevo.qrtools\
- Image sent to the printer by "Print": %TEMP%\QrTools_<number>.png
- Exported PNG and ZIP files: the file or folder you choose
- Copied text, image or address: the Windows clipboard
QrTools keeps no history of the codes you generate. The "Local paths" section of About lists these places.

3. Erase everything
1) Uninstall QrTools (Windows Settings › Apps) or delete the portable QrTools.exe.
2) Delete %LOCALAPPDATA%\be.mraurevo.qrtools\ and %LOCALAPPDATA%\Mr-Aurevo-X\QrTools-settings.json.
3) Delete %LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json only if no other Mr-Aurevo-X app still uses it.
4) Delete the QrTools_*.png files in %TEMP% and your exports.

4. Contact
https://github.com/Mr-Aurevo-X/QrTools/issues (public); security problems: SECURITY.md (private).
