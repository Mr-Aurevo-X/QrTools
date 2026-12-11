# QrTools

**[All releases](https://github.com/Mr-Aurevo-X/QrTools/releases)**

> Windows installer (`*-setup.exe`) on the latest release. Open [Releases](https://github.com/Mr-Aurevo-X/QrTools/releases) if the right-sidebar "Releases" link is scrolled away — downloads are **not** under "Tags".

**© 2026 Mr-Aurevo-X — QrTools — 100% local — free — updates not guaranteed**

Générateur de QR codes multi-payloads — 100 % local, 100 % gratuit.  
Multi-payload QR generator — 100% local, 100% free.

## Capture d'écran / Screenshot

![QrTools](docs/screenshots/ui.png)

## Download / Téléchargement

- **Installer:** `QrTools_<version>_x64-setup.exe` on the [latest release](https://github.com/Mr-Aurevo-X/QrTools/releases/latest)
- **Release notes / all versions:** [github.com/Mr-Aurevo-X/QrTools/releases](https://github.com/Mr-Aurevo-X/QrTools/releases)

Lancer l'installeur `*-setup.exe` (installation par utilisateur, sans admin).  
Run the `*-setup.exe` installer (per-user install, no admin).

Windows peut afficher « potentiellement dangereux » : les binaires ne sont pas signés Authenticode (pas de certificat éditeur payant). C’est un avertissement de réputation SmartScreen, pas un verdict antivirus.  
Windows may flag the app as potentially unsafe: binaries are not Authenticode-signed (no paid publisher certificate). That is a SmartScreen reputation warning, not an antivirus verdict.

Local SoT (standalone Windows, **not** in PC Command hubs):

`C:\Users\aurel\Documents\Dev Central Tree\03_Standalones\QrTools`

## Legal / Légal

| FR | EN |
|:--|:--|
| **100 % gratuit** | **100% free** |
| **100 % local** — aucun cloud, aucune télémétrie | **100% local** — no cloud, no telemetry |
| **Mise à jour non garantie** — pas d’obligation / pas de SLA ; l’app *peut* vérifier GitHub Releases et proposer une màj | **Updates not guaranteed** — no obligation / no SLA; the app *can* check GitHub Releases and offer an update |
| **Copyright © 2026 Mr-Aurevo-X** — tous droits réservés | **Copyright © 2026 Mr-Aurevo-X** — all rights reserved |

Licence : **proprietary / all rights reserved** (voir `LICENSE`).  
Redistribution, reverse engineering ou suppression des mentions de copyright **interdits** sans accord écrit.  
Aligné avec les CGU Suite Mr-Aurevo-X (`MrAurevoX-UI/legal/`).

L'app est livrée sous forme d'**installeur NSIS** (`QrTools_<version>_x64-setup.exe`, Tauri v2) ; redistribution des sources/binaires sans accord écrit interdite.

## Lancer

- **Installée** : menu Démarrer › QrTools (installation par utilisateur dans `%LOCALAPPDATA%\QrTools`, sans droits admin ; désinstallation via Paramètres › Applications).
- **Depuis le dépôt** : `Lancer.cmd` (ou `Lancer.bat` / `QrTools.bat`, alias) lance dans l'ordre : l'app installée, sinon le build local `src-tauri\target\release\`, sinon le mode dev (`npm run desktop`).

Dev :

```powershell
npm install
npm run desktop   # tauri dev : sert ui/ directement, recharge à chaud
```

Prérequis : Node.js + Rust (toolchain MSVC) + WebView2 (présent sur Windows 10/11).

## Build (installeur NSIS)

```powershell
.\Build.cmd
```

Ou `npx tauri build`. Produit `src-tauri\target\release\bundle\nsis\QrTools_<version>_x64-setup.exe`.
Pour publier : bumper la version dans `VERSION`, `package.json`, `src-tauri\tauri.conf.json` et `src-tauri\Cargo.toml`, build, puis créer une **GitHub Release** avec l'asset `*-setup.exe`.

## Version & mises à jour (optionnel)

- Version affichée = celle de `src-tauri\tauri.conf.json` (garder `VERSION` aligné).
- Au démarrage, vérif. **non bloquante** de `https://api.github.com/repos/Mr-Aurevo-X/QrTools/releases/latest` (désactivable dans **À propos**). Si une version plus récente existe avec un installeur, un bandeau propose d'ouvrir la page Release : pas de mise à jour automatique dans l'app.
- Seul appel réseau optionnel. La génération QR reste 100 % locale.
- « Mise à jour non garantie » = **juridique** (aucune promesse de futures releases).

## Ancienne version Python

Le code Python (`host\`, `QrTools.spec`, `requirements.txt`) reste dans le dépôt pour comparaison ; ses scripts de build/lancement sont dans `_legacy-python\`. Détails de la migration : `docs\tauri-migration.md`.

## Modes — Simple

Onglet **Simple** : payloads multi-types (v1) :

- Texte · URL (normalise `https://`) · Wi‑Fi (`WIFI:T:…;S:;P:;H:;;`)
- Mot de passe (secret, champ masquable)
- Contact vCard 3.0 · Email `mailto` · Tel · SMS · Geo · Event `VEVENT` · WhatsApp `wa.me` · Brut
- Aperçu live · ECC L/M/Q/H (défaut M) · taille PNG 256–1024
- Sauver PNG · imprimer · copier image · copier payload

## Mode — Lot (ex-QrBatch)

Onglet **Lot** : une entrée par ligne (ou CSV : colonne 1 = contenu, colonne 2 = nom de fichier).

- Import CSV/TXT · aperçu du 1ᵉʳ QR · compteur d’entrées
- ECC/taille/marge partagés · tailles 128–2048 px
- Export dossier `QrTools/` de PNG (+ ZIP optionnel) dans le dossier choisi

## UI kit

Chrome propriétaire : SoT `Dev Central Tree\02_Shared_Infrastructure\UI-proprietaire\` → `ui\vendor\pc-command-kit`  
Sync : `.\scripts\Sync-All-UiKit.ps1` depuis la racine Dev Central Tree (**ne pas** éditer le vendor à la main).

## Stack

Tauri v2 (Rust : `qrcode`, `image`, `zip`, `arboard`) · installeur NSIS · UI HTML/JS existante (`ui/`, pont `ui/tauri-bridge.js`) · PC Command kit

## Soutien / Support

Coups de pouce volontaires · optional tips (app remains free) :

[![Crypto](https://img.shields.io/badge/Crypto-dons_·_tips-f7931a?style=for-the-badge&logo=bitcoin&logoColor=050807&labelColor=050807)](https://github.com/Mr-Aurevo-X#user-content-support)

---

Rêvée par **Mr-Aurevo-X**. Cursor a réalisé le rêve.

[Discord](https://discord.com/users/406891052516114442) · [Crypto tips](https://github.com/Mr-Aurevo-X#user-content-support)
