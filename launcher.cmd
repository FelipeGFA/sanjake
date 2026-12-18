@echo off
setlocal
if exist "%~dp0SANJAKE.exe" (
  start "" "%~dp0SANJAKE.exe"
  exit /b 0
)
if exist "%~dp0launcher\src-tauri\target\release\sanjake-launcher.exe" (
  start "" "%~dp0launcher\src-tauri\target\release\sanjake-launcher.exe"
  exit /b 0
)
echo SANJAKE ainda nao foi compilado. Rode: launcher\build.cmd build
pause
exit /b 1
