@echo off
rem Punto de entrada Windows: ejecuta build.sh con Git Bash.
rem Uso: .\scripts\windows\build
call "%~dp0run-bash.cmd" "%~dp0build.sh" %*
exit /b %ERRORLEVEL%
