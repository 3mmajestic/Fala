<div align="center">

# Fala

**Download music and video or extract audio from your own recordings.**

Windows x64  ·  [Polski](README.md) / English  ·  Python 3.12

[Quick start](#quick-start)  ·  [Formats](#formats)  ·  [Command line](#command-line)  ·  [Build and test](#build-and-test)

![Fala showing sample search results with two videos selected for download](docs/fala-en.png)

</div>

## Quick start

**Windows build** — if a release is available, extract `Fala-Windows-x64.zip` and follow `Start.txt`. Place FFmpeg and FFprobe next to `Fala.exe` or make both available on PATH.

**From source**

1. Choose **Code → Download ZIP** and extract the archive.
2. Install [Python 3.12](https://www.python.org/downloads/windows/) with the PATH option and [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) if needed.
3. Download [FFmpeg for Windows](https://ffmpeg.org/download.html#build-windows). Copy `ffmpeg.exe` and `ffprobe.exe` from its `bin` folder next to `Start.bat`.
4. Double-click `Start.bat`. The first run downloads dependencies into `.venv`. Keep the console window open while you use the app.

Choose **English** or **Polski** each time the app opens. Use the globe in the header to change languages without losing your selection or download settings.

Some YouTube videos may require [Deno](https://deno.com/) on PATH.

## Formats

| Task | Control | Options |
| --- | --- | --- |
| Download video | Video | MP4 up to 480p, 720p, 1080p, 1440p, 4K or best available |
| Download audio | Audio | Original, MP3, M4A, AAC, Opus, OGG, FLAC, WAV, ALAC |
| Extract audio from local files | Choose MP4 | Eight audio formats, with batch selection |

Search YouTube or SoundCloud or paste a link. The first result is selected by default. Playlist previews show up to 200 entries. Available quality depends on the source.

**Queue** shows the current or most recent batch. **History** opens the containing folder for each saved file. Fala stores the last 100 entries and your output folder in `%USERPROFILE%\.fala.json`. File names include the output format and applicable quality settings so different exports can coexist.

## Command line

After the first launch, open PowerShell in the project folder. CLI messages are in Polish.

```powershell
.\.venv\Scripts\python.exe music_dl.py --help
.\.venv\Scripts\python.exe music_dl.py "URL" -f mp4 --height 1080
```

## Build and test

Run `Build_EXE.bat` to create `dist/Fala.exe`. The script copies local FFmpeg and FFprobe executables when present. GitHub Actions packages the app with setup instructions.

Run the MP4 and MP3 regression test with FFmpeg and FFprobe installed.

```powershell
.\.venv\Scripts\python.exe -m unittest discover -s tests -v
```

## Built with

[pywebview](https://pywebview.flowrl.com/) hosts the interface, [yt-dlp](https://github.com/yt-dlp/yt-dlp) handles downloads and [FFmpeg](https://ffmpeg.org/) processes media.
