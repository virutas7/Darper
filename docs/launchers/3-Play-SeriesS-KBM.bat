@echo off
setlocal
title DarperCity - Series S (Keyboard + Mouse)
set "DARPER_ROOT=%~dp0"
if "%DARPER_ROOT:~-1%"=="\" set "DARPER_ROOT=%DARPER_ROOT:~0,-1%"

if not exist "%DARPER_ROOT%\game-dir.txt" (
    echo ERROR: game-dir.txt not found!
    echo Please run 1-Select-Game-Folder.bat first to choose your game folder.
    pause
    exit /b 1
)

rem game-dir.txt is UTF-8 (written by 1-Select-Game-Folder.bat): read it with code page 65001, then restore.
set "DARPER_OLD_CP="
for /f "tokens=2 delims=:." %%c in ('chcp') do set /a "DARPER_OLD_CP=%%c"
chcp 65001 >nul
set /p "DARPER_GAME_DIR="<"%DARPER_ROOT%\game-dir.txt"
if defined DARPER_OLD_CP chcp %DARPER_OLD_CP% >nul
set "DARPER_GAME_DIR=%DARPER_GAME_DIR:"=%"
if "%DARPER_GAME_DIR:~-1%"=="\" set "DARPER_GAME_DIR=%DARPER_GAME_DIR:~0,-1%"
set "DARPER_GAME_EXE=%DARPER_GAME_DIR%\game_scarlett_master.exe"

if not exist "%DARPER_GAME_EXE%" (
    echo ERROR: game_scarlett_master.exe not found at:
    echo   %DARPER_GAME_EXE%
    echo Please re-run 1-Select-Game-Folder.bat and pick the correct folder.
    pause
    exit /b 1
)

if not exist "%DARPER_ROOT%\cache" mkdir "%DARPER_ROOT%\cache"
if not exist "%DARPER_ROOT%\data" mkdir "%DARPER_ROOT%\data"
if not exist "%DARPER_ROOT%\logs" mkdir "%DARPER_ROOT%\logs"
if not exist "%DARPER_ROOT%\mods" mkdir "%DARPER_ROOT%\mods"

set "DARPER_CACHE_DIR=%DARPER_ROOT%\cache"
set "DARPER_DATA_DIR=%DARPER_ROOT%\data"
set "DARPER_DLSS_PATH=%DARPER_ROOT%\bin\dlss"
set "DARPER_FSR_PATH=%DARPER_ROOT%\bin\fsr"
set "DARPER_SHADER_REPLACE=%DARPER_ROOT%\bin\shader-replace"
set "DARPER_CONTROLS=mnk"
set "DARPER_CONTROLS_INI=%DARPER_ROOT%\controls.ini"
set "DARPER_PROMPTS=keys"
set "DARPER_MOUSE_CAMERA=direct"
set "DARPER_KEYBOARD_DRIVING=1"
set "DARPER_VEHICLE_AUTO_CENTER=0"
set "DARPER_DISPLAY_MODE=borderless"
set "DARPER_PRELOAD_THREADS=high"

echo Starting Darper (Series S, Keyboard + Mouse)...
echo Game:     %DARPER_GAME_DIR%
echo Mode:     Keyboard + Mouse (PC key prompts, direct 1:1 mouse, keyboard driving)
echo Data:     %DARPER_DATA_DIR%
echo Cache:    %DARPER_CACHE_DIR%
echo In-game:  F10 = Settings, F9 = Overlay, F7 = 1st-Person, Alt+Enter = Fullscreen
echo.

pushd "%DARPER_ROOT%"
powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$log = Join-Path (Join-Path $env:DARPER_ROOT 'logs') ('darper-seriess-kbm-{0:yyyyMMdd-HHmmss}.log' -f (Get-Date)); Write-Host ('Log: ' + $log); & (Join-Path $env:DARPER_ROOT 'bin\darper.exe') run $env:DARPER_GAME_EXE --console series-s --execute 2>&1 | Tee-Object -LiteralPath $log; exit $LASTEXITCODE"
set "RC=%ERRORLEVEL%"
popd
if not "%RC%"=="0" (
    echo.
    echo Darper ended with code %RC%. Bundling the logs for a bug report:
    "%DARPER_ROOT%\bin\darper.exe" zip-logs
    echo Attach the zip named above to your report. Review it for personal information first.
    pause
)
exit /b %RC%