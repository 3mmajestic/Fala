@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>nul
if errorlevel 1 goto failed
if not exist "rust\Cargo.lock" (
  cargo generate-lockfile --manifest-path rust\Cargo.toml
  if errorlevel 1 goto failed
)
if not defined FALA_NOTICE_BUNDLE (
  where pwsh >nul 2>nul
  if errorlevel 1 (
    powershell -NoProfile -File "docs\Prepare-Notices.ps1"
  ) else (
    pwsh -NoProfile -File "docs\Prepare-Notices.ps1"
  )
  if errorlevel 1 goto failed
  set "FALA_NOTICE_BUNDLE=%~dp0rust\target\fala-notices.json"
)
if not exist "%FALA_NOTICE_BUNDLE%" goto failed
cargo build --locked --manifest-path rust\Cargo.toml --release --features gui --bin fala-desktop
if errorlevel 1 goto failed
if not exist "dist" mkdir "dist"
if errorlevel 1 goto failed
copy /y "rust\target\release\fala-desktop.exe" "dist\Fala.exe" >nul
if errorlevel 1 goto failed
echo Gotowe: dist\Fala.exe
echo Umiesc yt-dlp.exe, ffmpeg.exe i ffprobe.exe obok Fala.exe lub w PATH.
exit /b 0
:failed
echo Kompilacja lub kopiowanie plikow nie powiodlo sie.
if not defined GITHUB_ACTIONS pause
exit /b 1
