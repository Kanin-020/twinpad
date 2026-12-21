@echo off
rem Punto de entrada Windows: ejecuta test-qr.sh con Git Bash.
rem Uso: .\scripts\windows\test-qr [uri]
call "%~dp0run-bash.cmd" "%~dp0test-qr.sh" %*
exit /b %ERRORLEVEL%
