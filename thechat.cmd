@echo off
rem THE CHAT from the command line, without a window:  thechat commands
setlocal
set "EXE=%~dp0target\release\thechat.exe"
if not exist "%EXE%" set "EXE=%~dp0thechat.exe"
if not exist "%EXE%" (echo thechat: not built yet: cargo build --release 1>&2 & exit /b 1)
"%EXE%" %*
exit /b %ERRORLEVEL%
