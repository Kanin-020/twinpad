@echo off
rem Punto de entrada Windows: ejecuta run-server.sh con Git Bash.
rem Uso: .\scripts\windows\run-server [puerto]
call "%~dp0run-bash.cmd" "%~dp0run-server.sh" %*
exit /b %ERRORLEVEL%
