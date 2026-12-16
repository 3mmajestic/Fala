@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>nul
if errorlevel 1 goto failed
set "PATH=%CD%;%PATH%"
if /i "%~1"=="build" (
  call "%~dp0Build_EXE.bat"
  exit /b
)
cargo run --manifest-path rust\Cargo.toml --features gui --bin fala-desktop
if errorlevel 1 goto failed
exit /b 0
:failed
echo Sprawdz Rust, Microsoft C++ Build Tools, WebView2 i komunikat powyzej.
if not defined GITHUB_ACTIONS pause
exit /b 1
