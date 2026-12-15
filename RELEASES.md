# Release channels

QrTools ships through the GitHub Releases of this repository:

**https://github.com/Mr-Aurevo-X/QrTools/releases**

Each release carries:

| Asset | What it is |
|:--|:--|
| `QrTools_<version>_x64-setup.exe` | NSIS installer: per-user install (no admin), Start-menu shortcut, uninstaller. |
| `SHA256SUMS.txt` | The SHA-256 checksum of every other file of the release. |

Release 2.2.0 only also carries `QrTools_2.2.0_x64-setup.zip`, a zip that holds the same installer. It lets QrTools 2.0.2 and earlier, whose update check looks for `QrTools.exe` or a `.zip`, see that a new version exists. It will not be attached to later releases.

Updates are never downloaded by the app: when the optional version check finds a newer release, it only offers to open the release page.

## Checking a download

Compare the installer's checksum with its line in `SHA256SUMS.txt`:

```powershell
Get-FileHash .\<installer>.exe -Algorithm SHA256
```

The two values must match. If they do not, delete the file and download it again from the release
page.

## Stable

Production tags (`vX.Y.Z`) on the default branch. GitHub "Latest" non-prerelease. Use this unless you are testing.

## Beta

Prerelease tags named `*-beta.*` (GitHub prerelease flag). Expect breakage. Not for daily machines.

## Nightly / Dev

Convention only: `nightly-YYYYMMDD`. There is no automated nightly pipeline; development builds are not published.

## Isolation

Keep the installer of a known-good version and use Windows Sandbox when you want the app to outlive host OS churn. See `ISOLATION.md`.
