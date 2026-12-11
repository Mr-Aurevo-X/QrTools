# QrTools : migration Python (pywebview + PyInstaller) → Tauri v2 + NSIS

## Constat (app actuelle 2.0.2)

- QrTools est un **générateur** de QR (pas de lecture/scan). Deux onglets :
  - **Unitaire** : 13 modes de payload (texte, URL, Wi-Fi, mot de passe, vCard, e-mail, tél, SMS, géo, événement iCal, WhatsApp, brut), ECC L/M/Q/H, taille 256–1024, marge 1–8. Export PNG, copie image, impression, copie du payload.
  - **Lot** : une ligne = un QR (ou CSV `payload,nom`), max 2000 lignes, aperçu de la 1re, génération dans un dossier `QrTools[_n]` + ZIP optionnel, « Ouvrir le dossier ».
- Chrome : fenêtre sans bordure (min/max/fermer, drag, redimensionnement par les bords), langue FR/EN, accent/thème partagés (`%LOCALAPPDATA%\Mr-Aurevo-X\user-settings.json`), À propos (version, dépôt, chemins locaux, textes légaux), vérif. GitHub Releases optionnelle, soutien Discord + adresses crypto.
- `QrMake.exe` à la racine : ancien nom du produit (commits `df9b971`…`3417423`), build PyInstaller d'août, non suivi par git (`*.exe` ignoré). **Ne fait pas partie du produit actuel** ; laissé tel quel.

## Stratégie

L'UI (`ui/`) appelle `window.pywebview.api.<méthode>()` partout, y compris dans des fichiers synchronisés depuis `02_Shared_Infrastructure`. Pour ne rien réécrire, un seul fichier neuf `ui/tauri-bridge.js` (chargé en premier) recrée `window.pywebview.api` en appelant des commandes Rust via `window.__TAURI__.core.invoke`, puis émet `pywebviewready`. Pas de bundler : `frontendDist` = `../ui`.

Le rendu QR reste côté Rust (crate `qrcode` + `image`) : même contrat (`dataUrl`, `pngBase64`), et le lot écrit les fichiers et le ZIP directement sur disque.

## Fonction par fonction

| Méthode `pywebview.api` | Implémentation Tauri |
|---|---|
| `generate`, `build_payload` | Rust : `build_payload` porté à l'identique + rendu PNG ; garde le dernier PNG/payload en mémoire |
| `save_png` | Rust : boîte « Enregistrer » (`tauri-plugin-dialog`), dossier Téléchargements |
| `copy_image` | Rust : `arboard` (image dans le presse-papiers) |
| `print_image` | Rust : PNG temporaire + `ShellExecuteW(... "print")`, comme `os.startfile(..., "print")` |
| `copy_payload`, `copy_text`, `copy_crypto_address` | Rust : `arboard` (texte) ; adresses crypto lues de `host/crypto_donations.json` à la compilation |
| `list_crypto_donations` | Rust : même JSON embarqué |
| `import_file` | Rust : boîte « Ouvrir » (.csv/.txt) ; décodage UTF-8 (BOM) puis cp1252 |
| `preview`, `generate_batch` | Rust : même parsing ligne/CSV, slug, noms uniques, dossier `QrTools[_n]`, ZIP (`zip` crate) |
| `reveal` | Rust : `tauri-plugin-opener` (ouvre le dossier) |
| `open_support_url`, `open_release_page` | Rust : mêmes listes blanches (discord.com ; github.com/Mr-Aurevo-X/…/releases) puis `opener` |
| `get_suite_settings/accent/language/theme`, `set_suite_language` | Rust : lecture/fusion de `user-settings.json` + variables `MRAUREVOX_*` |
| `get_version` | Rust : version du paquet (`tauri.conf.json`, = `VERSION`) |
| `get_update_prefs`, `set_update_check_pref`, `set_check_updates`, `dismiss_update`, `set_auto_update` | Rust : mêmes fichiers (`user-settings.json`, `QrTools-settings.json`) |
| `check_for_update` | **JS** dans le bridge : `fetch` vers `api.github.com` (autorisé dans la CSP), état local fourni par Rust. Évite une pile HTTP/TLS en Rust |
| `apply_update` | Rust : renvoie « désactivé, installer depuis GitHub Releases » (comme avant) |
| `get_about_local_paths` | Rust : dossier d'installation (exe), fichiers de préférences |
| `window_minimize/toggle_maximize/close/start_drag/start_resize` | Rust : API fenêtre Tauri (`start_dragging`, `start_resize_dragging`) |
| `get_window_bounds` / `set_window_bounds` | Renvoient `ok:false` → `hub-chrome.js` bascule sur `window_start_resize` (redimensionnement natif) |

## Hors périmètre / inchangé

- Code Python (`host/`, `QrTools.spec`, `requirements.txt`) laissé en place : les scripts partagés (`Sync-All-HostHelpers.ps1`, `Assert-CryptoBridgeSyntax.ps1`) le ciblent, et `crypto_donations.json` y reste la source synchronisée.
- `ui/vendor/pc-command-kit` et `ui/legal` non modifiés.
