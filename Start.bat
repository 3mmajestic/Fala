@echo off
setlocal
cd /d "%~dp0"
if exist ".venv\Scripts\python.exe" goto setup
py -3.12 -m venv .venv 2>nul
if errorlevel 1 python -m venv .venv
if errorlevel 1 goto failed
:setup
if exist ".venv\fala-ready" goto run
".venv\Scripts\python.exe" -m pip install -r requirements.txt
if errorlevel 1 goto failed
type nul > ".venv\fala-ready"
:run
if /i "%~1"=="build" goto build
".venv\Scripts\python.exe" music_dl.py
if errorlevel 1 goto failed
exit /b 0
:build
".venv\Scripts\python.exe" -m pip install pyinstaller
if errorlevel 1 goto failed
".venv\Scripts\python.exe" -m PyInstaller --clean --noconfirm --onefile --windowed --name Fala --icon "assets\Fala.ico" --collect-all yt_dlp --collect-all yt_dlp_ejs --collect-all webview --hidden-import mutagen --add-data "index.html;." music_dl.py
if errorlevel 1 goto failed
if defined GITHUB_ACTIONS exit /b 0
for %%F in (ffmpeg.exe ffprobe.exe) do (
  if exist "%%F" (
    copy /y "%%F" dist\ >nul
    if errorlevel 1 goto failed
  )
)
explorer dist
exit /b 0
:failed
echo Sprawdz instalacje Python 3.12, dostep do internetu i komunikat powyzej.
if not defined GITHUB_ACTIONS pause
exit /b 1
