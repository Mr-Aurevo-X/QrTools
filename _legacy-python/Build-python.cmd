:: Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
:: SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
:: Author: Mr-Aurevo-X

@echo off
REM (c) 2026 Mr-Aurevo-X / QrTools / LEGACY build (Python + PyInstaller), kept for comparison.
REM New build: ..\Build.cmd (Tauri + NSIS).
cd /d "%~dp0.."
if exist "ui\vendor\pc-command-kit\" if exist "..\..\02_Shared_Infrastructure\UI-proprietaire\scripts\sync-ui-kit.ps1" (
  powershell -NoProfile -ExecutionPolicy Bypass -File "..\..\02_Shared_Infrastructure\UI-proprietaire\scripts\sync-ui-kit.ps1" -Target "%CD%\ui\vendor\pc-command-kit" -KitRoot "..\..\02_Shared_Infrastructure\UI-proprietaire"
)
if exist ".venv\Scripts\python.exe" (
  ".venv\Scripts\python.exe" -m PyInstaller --noconfirm --clean QrTools.spec
) else (
  python -m PyInstaller --noconfirm --clean QrTools.spec
)
if exist "dist\QrTools.exe" (
  copy /Y "dist\QrTools.exe" "QrTools.exe" >nul
  echo OK: QrTools.exe
) else (
  echo Build failed.
  exit /b 1
)
