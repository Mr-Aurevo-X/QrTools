# _legacy-python

Scripts of the old Python app (pywebview + PyInstaller, versions up to 2.0.2), kept to compare with the Tauri version.

- `Build-python.cmd`: PyInstaller build (`QrTools.spec`), writes `QrTools.exe` at the repository root.
- `Lancer-python.cmd`: starts the old `QrTools.exe` or runs `host\host.py` with `pythonw`.

The Python code itself stays in `..\host\` (with `QrTools.spec` and `requirements.txt`): shared maintenance scripts target `host\`, and `host\crypto_donations.json` is embedded in the Tauri build at compile time.
`Lancer.bat` and `QrTools.bat` (repository root) now call `Lancer.cmd` (Tauri); their old Python logic is in `Lancer-python.cmd`.

See the main [README](../README.md) for the license and how to build the Tauri app.
