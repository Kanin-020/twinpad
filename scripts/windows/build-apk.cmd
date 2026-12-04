@echo off
rem Punto de entrada Windows: ejecuta build-apk.sh con Git Bash.
rem Uso: .\scripts\windows\build-apk [debug^|release]
call "%~dp0run-bash.cmd" "%~dp0build-apk.sh" %*
exit /b %ERRORLEVEL%
