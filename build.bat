@echo off
rem Builds Dungeon Blade and starts it. Double-click it, or run it from a terminal.
rem
rem   build.bat                       build, import the art, start the game
rem   build.bat --combat              start the combat probe instead
rem   build.bat --magic               start the magic probe instead
rem   build.bat "C:\path\to\Godot.exe"   the same, with this Godot
rem
rem Godot is looked for in this order: the path given above, the GODOT
rem environment variable, godot or godot4 on PATH, a Godot*.exe next to this file.

setlocal
cd /d "%~dp0"
set "SCENE="
if /i "%~1"=="--combat" (
    set "SCENE=res://tests/combat.tscn"
    shift
)
if /i "%~1"=="--magic" (
    set "SCENE=res://tests/magic.tscn"
    shift
)

echo.
echo === Dungeon Blade: build and run ===
echo.

rem --- Rust -----------------------------------------------------------------
where cargo >nul 2>nul
if errorlevel 1 goto no_cargo

rem --- Godot ----------------------------------------------------------------
set "GODOT_EXE="
if not "%~1"=="" set "GODOT_EXE=%~1"
if defined GODOT_EXE goto check_godot
if defined GODOT set "GODOT_EXE=%GODOT:"=%"
if defined GODOT_EXE goto check_godot
for /f "delims=" %%G in ('where godot 2^>nul') do if not defined GODOT_EXE set "GODOT_EXE=%%G"
for /f "delims=" %%G in ('where godot4 2^>nul') do if not defined GODOT_EXE set "GODOT_EXE=%%G"
for %%G in ("%~dp0Godot*.exe") do if not defined GODOT_EXE set "GODOT_EXE=%%~fG"
if not defined GODOT_EXE goto no_godot

:check_godot
if not exist "%GODOT_EXE%" goto bad_godot
echo Godot: %GODOT_EXE%
echo.

rem --- Build ----------------------------------------------------------------
rem Godot run from its editor build loads the debug library, so this is a
rem plain cargo build (the dev profile is already optimised a little).
echo [1/3] Building the game library, the first time takes a few minutes...
cargo build
if errorlevel 1 goto build_failed
if not exist "target\debug\dungeon_godot.dll" goto no_dll

rem --- Import ---------------------------------------------------------------
rem Run every time: it is quick when nothing changed, and picks up new art
rem and sound after a git pull.
echo.
echo [2/3] Importing art and sound...
"%GODOT_EXE%" --headless --path godot --import
if errorlevel 1 echo Godot reported a problem while importing. Trying to start the game anyway.

rem --- Run ------------------------------------------------------------------
echo.
echo [3/3] Starting Dungeon Blade...
start "Dungeon Blade" "%GODOT_EXE%" --path godot %SCENE%
goto done

:no_cargo
echo Rust is not installed, or cargo is not on PATH.
echo Install it from https://rustup.rs and accept the Visual Studio C++ build
echo tools when the installer offers them. Then open a new terminal and run
echo this file again.
goto failed

:no_godot
echo Godot was not found.
echo Download Godot 4.6 or newer, the standard build and not the .NET one, from
echo   https://godotengine.org/download/windows/
echo Then do one of these and run this file again:
echo   - unzip the Godot exe into this folder: %~dp0
echo   - set the GODOT environment variable to the full path of the exe
echo   - drag the Godot exe onto build.bat
goto failed

:bad_godot
echo Godot was not found at: %GODOT_EXE%
echo Check the path you gave, or the GODOT environment variable.
goto failed

:build_failed
echo.
echo The build failed, see the messages above.
echo If it says "Access is denied" for dungeon_godot.dll, close the running game
echo and the Godot editor and try again.
echo If it says "link.exe not found", install the Visual Studio C++ build tools.
goto failed

:no_dll
echo The build finished but target\debug\dungeon_godot.dll is missing.
goto failed

:failed
echo.
pause
endlocal
exit /b 1

:done
endlocal
exit /b 0
