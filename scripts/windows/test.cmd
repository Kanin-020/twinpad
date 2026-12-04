@echo off
rem Punto de entrada Windows: ejecuta test.sh con Git Bash.
rem Uso: .\scripts\windows\test
call "%~dp0run-bash.cmd" "%~dp0test.sh" %*
exit /b %ERRORLEVEL%
