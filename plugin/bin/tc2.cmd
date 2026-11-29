@echo off
rem Lanzador del plugin TaskCodeTwo para cmd en Windows (TASK-114, F2-12b;
rem ADR F1-14, punto 4). Solo el camino caliente: lee la version de
rem ..\cli.lock y ejecuta %LOCALAPPDATA%\taskcodetwo\cli\<version>\tc2.exe con
rem los mismos argumentos y su codigo de salida. Si no esta, o la version trae
rem algo que no sea [0-9A-Za-z.-] (o ..), delega en tc2.ps1, que valida
rem cli.lock, baja el binario y comprueba su sha256.
rem Sin bloques entre parentesis: %ERRORLEVEL% se lee tras cada orden.
setlocal
set "tc2_v="
if exist "%~dp0..\cli.lock" for /f "usebackq tokens=1,* delims=: " %%a in ("%~dp0..\cli.lock") do if "%%a"=="version" set "tc2_v=%%~b"
if not defined tc2_v goto frio
for /f "delims=0123456789.-abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ" %%x in ("%tc2_v%") do goto frio
if not "%tc2_v:..=%"=="%tc2_v%" goto frio
if not exist "%LOCALAPPDATA%\taskcodetwo\cli\%tc2_v%\tc2.exe" goto frio
"%LOCALAPPDATA%\taskcodetwo\cli\%tc2_v%\tc2.exe" %*
exit /b %ERRORLEVEL%
:frio
powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "%~dp0tc2.ps1" %*
exit /b %ERRORLEVEL%
