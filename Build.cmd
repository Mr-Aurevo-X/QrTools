:: Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
:: SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
:: Author: Mr-Aurevo-X

@echo off
REM (c) 2026 Mr-Aurevo-X / QrTools / Tauri v2 build -> NSIS installer
REM Needs: Node.js (npm) + Rust (cargo). Old Python build: _legacy-python\Build-python.cmd
cd /d "%~dp0"
if exist "%~dp0ui\vendor\pc-command-kit\" if exist "..\..\02_Shared_Infrastructure\UI-proprietaire\scripts\sync-ui-kit.ps1" (
  powershell -NoProfile -ExecutionPolicy Bypass -File "..\..\02_Shared_Infrastructure\UI-proprietaire\scripts\sync-ui-kit.ps1" -Target "%~dp0ui\vendor\pc-command-kit" -KitRoot "..\..\02_Shared_Infrastructure\UI-proprietaire"
)
if not exist "%~dp0node_modules\@tauri-apps\cli\" (
  call npm install || exit /b 1
)
call npx tauri build || (
  echo Build failed.
  exit /b 1
)
echo.
echo OK: installer in src-tauri\target\release\bundle\nsis\
dir /b "%~dp0src-tauri\target\release\bundle\nsis\*-setup.exe"
