:: Copyright (c) 2026 Mr-Aurevo-X. All rights reserved.
:: SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
:: Author: Mr-Aurevo-X

@echo off
REM (c) 2026 Mr-Aurevo-X / QrTools / LEGACY launcher (pywebview), kept for comparison.
cd /d "%~dp0.."
if exist "QrTools.exe" (
  start "" /D "%CD%" "%CD%\QrTools.exe"
  exit /b 0
)
if exist ".venv\Scripts\pythonw.exe" (
  start "" /D "%CD%" "%CD%\.venv\Scripts\pythonw.exe" "%CD%\host\host.py"
) else (
  start "" /D "%CD%" pythonw "%CD%\host\host.py"
)
