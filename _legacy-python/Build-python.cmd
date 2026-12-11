:: SPDX-License-Identifier: GPL-3.0-or-later
:: Copyright (C) 2026 Mr-Aurevo-X
:: Author: Mr-Aurevo-X

@echo off
REM QrTools: LEGACY build (Python + PyInstaller), kept for comparison.
REM New build: ..\Build.cmd (Tauri + NSIS).
cd /d "%~dp0.."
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
