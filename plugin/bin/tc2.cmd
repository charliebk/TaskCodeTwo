@echo off
rem Lanzador del plugin TaskCodeTwo para cmd en Windows (TASK-114, F2-12b;
rem ADR F1-14, punto 4). Lee la version de ..\cli.lock y ejecuta
rem %LOCALAPPDATA%\taskcodetwo\cli\<version>\tc2.exe con los mismos argumentos
rem (%*) y su codigo de salida. Si no esta, o la version trae algo que no sea
rem [0-9A-Za-z.-] (o ..), llama a tc2.ps1 con TC2_LANZADOR_RUTA: valida
rem cli.lock, baja el binario y comprueba su sha256, o elige un tc2.exe
rem aparte, y escribe su ruta en ese fichero sin ejecutarlo. Lo ejecuta este
rem .cmd con %*, porque Windows PowerShell 5.1 pierde las comillas de dentro
rem y los argumentos vacios; si tc2.ps1 falla, se sale con su codigo. El de
rem la cache se ejecuta por su ruta de %LOCALAPPDATA%: la del fichero pasa por
rem la pagina de codigos de la consola.
rem Sin bloques entre parentesis: %ERRORLEVEL% se lee tras cada orden.
setlocal
set "tc2_v="
set "tc2_mal=1"
if exist "%~dp0..\cli.lock" for /f "usebackq tokens=1,* delims=: " %%a in ("%~dp0..\cli.lock") do if "%%a"=="version" set "tc2_v=%%~b"
if not defined tc2_v goto frio
rem La version se mira como !tc2_v!, que se expande despues de analizar la
rem linea: un " o un & de cli.lock ni se ejecuta ni rompe el analisis. Solo
rem aqui hay expansion retardada; donde se expande %* no (romperia los !).
setlocal EnableDelayedExpansion
set "tc2_mal="
for /f "delims=0123456789.-abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ" %%x in ("!tc2_v!") do set "tc2_mal=1"
if not "!tc2_v:..=!"=="!tc2_v!" set "tc2_mal=1"
endlocal & set "tc2_mal=%tc2_mal%"
if defined tc2_mal goto frio
if not exist "%LOCALAPPDATA%\taskcodetwo\cli\%tc2_v%\tc2.exe" goto frio
:caliente
"%LOCALAPPDATA%\taskcodetwo\cli\%tc2_v%\tc2.exe" %*
exit /b %ERRORLEVEL%
:frio
set "TC2_LANZADOR_RUTA=%TEMP%\tc2-lanzador-%RANDOM%-%RANDOM%-%RANDOM%.ruta"
powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "%~dp0tc2.ps1" %*
set "tc2_codigo=%ERRORLEVEL%"
set "tc2_exe="
if exist "%TC2_LANZADOR_RUTA%" set /p tc2_exe=<"%TC2_LANZADOR_RUTA%"
if exist "%TC2_LANZADOR_RUTA%" del /f /q "%TC2_LANZADOR_RUTA%"
set "TC2_LANZADOR_RUTA="
if not "%tc2_codigo%"=="0" exit /b %tc2_codigo%
if not defined tc2_mal if exist "%LOCALAPPDATA%\taskcodetwo\cli\%tc2_v%\tc2.exe" goto caliente
if not defined tc2_exe echo tc2-lanzador: ERROR: tc2.ps1 no dejo la ruta del binario 1>&2
if not defined tc2_exe exit /b 3
"%tc2_exe%" %*
exit /b %ERRORLEVEL%
