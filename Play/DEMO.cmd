@echo off
setlocal
set "ROOT=%LOCALAPPDATA%\UNFOUND-Expansion\Play"
if exist "%~dp0UNFOUND.exe" set "ROOT=%~dp0."
if not exist "%ROOT%\UNFOUND.exe" (
    echo UNFOUND.exe is missing.
    pause
    exit /b 1
)
start "" /d "%ROOT%" "%ROOT%\UNFOUND.exe" --demo --lang tr --seed 161644 %*
