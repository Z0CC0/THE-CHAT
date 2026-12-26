@echo off
rem Il motore di THE CHAT, il processo che resta acceso:  thechat-engine
setlocal
set "EXE=%~dp0target\release\thechat-engine.exe"
if not exist "%EXE%" set "EXE=%~dp0thechat-engine.exe"
if not exist "%EXE%" (echo thechat-engine: not built yet: cargo build --release 1>&2 & exit /b 1)
"%EXE%" %*
exit /b %ERRORLEVEL%
