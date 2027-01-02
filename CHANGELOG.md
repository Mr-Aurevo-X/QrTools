# Changelog

## 2.2.8

- The address field is empty at start: no example link, and no error or code until you type.
- CSV lists can now be separated by semicolons (as French Excel saves them), tabs or commas, with or without a `sep=`
  line. Wi-Fi and MeCard contents keep their own semicolons.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.7

- About shows the project's new address: github.com/MrAurevo/QrTools.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.6

- The title bar shows the app name and version.
- The author's name is now shown as Mr-Aurevo.
- The link filled in when the app opens is now https://github.com/MrAurevo.
- Updates: release pages are also accepted from the project's new GitHub home, MrAurevo. Install this version so that the
  "Open on GitHub" button of an update notice keeps working after the move; earlier versions refuse the new address.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.5

- New app icon.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.4

- Location codes: a decimal comma works (48,85 is read as 48.85; it used to make a wrong code), and coordinates that are
  out of range or incomplete are refused with a clear message.
- Calendar codes: commas, semicolons and backslashes in the title, the place and the description are now written the way
  calendar apps expect.
- After a refused entry, the previous code is really gone: it stayed on screen, still scannable, and Save, Print and Copy
  kept using it.
- Printing: the temporary images of earlier prints, once an hour old, are removed at the next print.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.3

Security patch release.

- Build: the executable is no longer compressed with UPX, which some antivirus engines wrongly flag as suspicious packing.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.2

Security patch release.

- Security: values shown in the interface are escaped before display, as protection against HTML injection.
- Crypto tips: the dialog now works the same way in every app; the Discord and tips buttons no longer open twice per click; XRP and XLM are shown with no destination tag or memo.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.1

- About and the shared interface files carry the GPL notice; the window resize edges no longer get in the way of the window buttons, and dialogs are centred.
- English: "Copy link"; French tagline « QR · multi-contenus ».
- Legal: the in-app terms now say they are governed by Belgian law, like `TERMS.md`.

Windows builds are not code-signed; SmartScreen may warn. Each asset is listed with its SHA-256 in `SHA256SUMS.txt`.

## 2.2.0

- License changed to GPL-3.0-or-later. Versions 2.1.1 and earlier stay under the PolyForm Noncommercial License 1.0.0.
- New legal files: `SECURITY.md` (private vulnerability reporting), `THIRD_PARTY_NOTICES.md`, `LICENSE.fr.md` (unofficial French summary), rewritten `TERMS.md`, `PRIVACY.md`, `TRADEMARK.md` and `NOTICE`. The installer shows the GPL and ships `LICENSE`, `NOTICE`, `THIRD_PARTY_NOTICES.md` and `TRADEMARK.md`.
- About: source code link, GPL notice and "provided as is, without warranty"; the local paths list now includes the WebView2 cache folder.
- Crypto tips window: donation terms shown (voluntary, not a license fee, no refund, check address and network); XRP marked "no destination tag", XLM "no memo".
- Fix: the Discord and crypto tips buttons opened their target twice per click.
- French and English everywhere: the crypto tips button, window buttons, tooltips, the batch example text, error messages and the import dialog now follow the language switch; a test checks that both languages have the same keys.
- Dependencies: `zip` updated to 9.9 for RustSec advisories.
- Issues are welcome; pull requests are not accepted (issue templates added, the auto-close workflow removed).
- The build script no longer syncs the UI kit from a folder outside the repository.
- The build script remaps source paths, so the binary no longer contains the builder's user folder.
- Releases now ship the installer only: the portable `QrTools.exe` is no longer published. For 2.2.0 only, a zip holding the installer is attached so that 2.0.2 and earlier can see the update.

## 2.1.1 and earlier

See the [GitHub Releases](https://github.com/Mr-Aurevo-X/QrTools/releases).
