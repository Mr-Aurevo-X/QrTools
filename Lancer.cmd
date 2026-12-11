:: SPDX-License-Identifier: GPL-3.0-or-later
:: Copyright (C) 2026 Mr-Aurevo-X
:: Author: Mr-Aurevo-X

@echo off
REM (c) 2026 Mr-Aurevo-X / QrTools / 100% local / free / updates not guaranteed
REM Order: installed app (NSIS, per-user) > local release build > dev mode (npm run desktop).
REM Old Python launcher: _legacy-python\Lancer-python.cmd
cd /d "%~dp0"
if exist "%LOCALAPPDATA%\QrTools\qrtools.exe" (
  start "" "%LOCALAPPDATA%\QrTools\qrtools.exe"
  exit /b 0
)
if exist "%~dp0src-tauri\target\release\qrtools.exe" (
  start "" /D "%~dp0" "%~dp0src-tauri\target\release\qrtools.exe"
  exit /b 0
)
if not exist "%~dp0node_modules\@tauri-apps\cli\" call npm install
call npm run desktop
