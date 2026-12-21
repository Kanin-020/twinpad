@echo off
rem Punto de entrada Windows: actualiza los submódulos de integraciones con Git Bash.
rem Uso: .\scripts\windows\update-integrations
call "%~dp0run-bash.cmd" "%~dp0..\common\update-integrations.sh" %*
exit /b %ERRORLEVEL%
