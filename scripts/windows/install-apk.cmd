@echo off
rem Punto de entrada Windows: ejecuta install-apk.sh con Git Bash.
rem Uso: .\scripts\windows\install-apk
call "%~dp0run-bash.cmd" "%~dp0install-apk.sh" %*
exit /b %ERRORLEVEL%
