@echo off
rem Punto de entrada Windows: ejecuta test-device-e2e.sh con Git Bash.
rem Uso: .\scripts\windows\test-device-e2e
call "%~dp0run-bash.cmd" "%~dp0test-device-e2e.sh" %*
exit /b %ERRORLEVEL%
