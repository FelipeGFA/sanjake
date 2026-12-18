@echo off
setlocal
set "HERE=%~dp0"
set "ROOT=%HERE%.."
pushd "%HERE%src-tauri" || exit /b 1
if /i "%~1"=="build" (
  cargo build --release || (popd & exit /b 1)
  popd
  copy /Y "%HERE%src-tauri\target\release\sanjake-launcher.exe" "%ROOT%\SANJAKE.exe" >nul
  copy /Y "%HERE%src-tauri\target\release\WebView2Loader.dll" "%ROOT%\WebView2Loader.dll" >nul
  echo Built: %ROOT%\SANJAKE.exe
  exit /b 0
)
cargo %* || (popd & exit /b 1)
popd
exit /b 0
