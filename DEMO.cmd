@echo off
setlocal
set "DEMO_ROOT=%LOCALAPPDATA%\UNFOUND\Demos"
set "UNFOUND_HOME=%DEMO_ROOT%\Profile"
if exist "%DEMO_ROOT%\UNFOUND-Demo.exe" (
    start "" /d "%DEMO_ROOT%" "%DEMO_ROOT%\UNFOUND-Demo.exe" --demo --seed 161644 --tier 0 %*
    exit /b 0
)
if exist "%~dp0UNFOUND.exe" (
    start "" /d "%~dp0" "%~dp0UNFOUND.exe" --demo --seed 161644 --tier 0 %*
    exit /b 0
)
echo UNFOUND demo is missing from %DEMO_ROOT%.
pause
exit /b 1
