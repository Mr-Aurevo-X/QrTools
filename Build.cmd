:: SPDX-License-Identifier: GPL-3.0-or-later
:: Copyright (C) 2026 Mr-Aurevo-X
:: Author: Mr-Aurevo-X

@echo off
REM QrTools: Tauri v2 build -> NSIS installer
REM Needs: Node.js (npm) + Rust (cargo). Old Python build: _legacy-python\Build-python.cmd
cd /d "%~dp0"
REM Keep the builder's user folder out of the binary: panic messages carry the
REM source paths of the crates (%USERPROFILE%\.cargo\registry\...).
if "%USERPROFILE%"=="%USERPROFILE: =%" (set "RUSTFLAGS=--remap-path-prefix=%USERPROFILE%=~") else (echo Warning: the user folder contains a space, source paths are not remapped.)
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
