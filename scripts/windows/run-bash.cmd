@echo off
rem Resuelve bash.exe (Git for Windows) y ejecuta un script .sh.
rem Lo usan los .cmd de esta carpeta; no se invoca directamente.
rem Uso: run-bash.cmd <script.sh> [args...]
setlocal EnableExtensions
set "BASH="

for %%P in (
    "%ProgramFiles%\Git\bin\bash.exe"
    "%ProgramFiles(x86)%\Git\bin\bash.exe"
    "%LOCALAPPDATA%\Programs\Git\bin\bash.exe"
) do if not defined BASH if exist "%%~P" set "BASH=%%~P"

if not defined BASH for /f "delims=" %%G in ('where git 2^>nul') do (
    if not defined BASH if exist "%%~dpG..\bin\bash.exe" set "BASH=%%~dpG..\bin\bash.exe"
)

if not defined BASH for /f "delims=" %%B in ('where bash 2^>nul') do (
    if not defined BASH if /i not "%%~dpB"=="%SystemRoot%\System32\" set "BASH=%%~B"
)

if not defined BASH (
    echo ERROR: no se encontro bash.exe. Instala Git for Windows: https://git-scm.com/download/win 1>&2
    exit /b 1
)

"%BASH%" %*
exit /b %ERRORLEVEL%
