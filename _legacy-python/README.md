# _legacy-python

Anciens scripts de l'app Python (pywebview + PyInstaller), gardés pour comparer avec la version Tauri.

- `Build-python.cmd` : build PyInstaller (`QrTools.spec`) → `QrTools.exe` à la racine.
- `Lancer-python.cmd` : lance `QrTools.exe` (ancien) ou `host\host.py` via `pythonw`.

Le code Python lui-même reste en place dans `..\host\` (avec `QrTools.spec` et `requirements.txt`) :
les scripts partagés de `Dev Central Tree\scripts` (`Sync-All-HostHelpers.ps1`, `Assert-CryptoBridgeSyntax.ps1`)
ciblent `host\`, et `host\crypto_donations.json` est embarqué dans la version Tauri à la compilation.
`Lancer.bat` et `QrTools.bat` (racine) appellent désormais `Lancer.cmd` (Tauri) ; leur ancienne logique Python est celle de `Lancer-python.cmd`.
`QrTools.exe` et `QrMake.exe` à la racine (non suivis par git) sont d'anciens builds PyInstaller.
