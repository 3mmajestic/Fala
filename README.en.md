<div align="center">

# Fala

**Download music and video. Extract audio from your own MP4 recordings.**

Windows 10 and 11 x64  ·  [Polski](README.md) / English

**[Download Fala for Windows](https://github.com/3mmajestic/Fala/releases/latest/download/Fala-Windows-x64.zip)**  ·  [All releases](https://github.com/3mmajestic/Fala/releases)  ·  [Quick start](#quick-start)  ·  [Troubleshooting](#troubleshooting)

![Fala displaying sample search results with two videos selected for MP4 download at up to 1080p](docs/fala-en.png)

</div>

Fala combines YouTube and SoundCloud search with direct links and local MP4 conversion. Pick individual tracks from a playlist or keep both a video and a separate audio copy in the same folder. The queue shows progress for each item.

## Quick start

1. Download **[Fala-Windows-x64.zip](https://github.com/3mmajestic/Fala/releases/latest/download/Fala-Windows-x64.zip)** from **Releases → Assets**. Extract the entire archive to get `Fala.exe` and the bilingual `Start.txt` guide. The EXE includes Python.
2. Set up **FFmpeg and FFprobe**. If both tools are already on `PATH`, continue to step 3. Otherwise, download [FFmpeg for Windows](https://ffmpeg.org/download.html#build-windows), extract it and copy `ffmpeg.exe` and `ffprobe.exe` from its `bin` folder next to `Fala.exe`.
3. Open `Fala.exe` and select **English** or **Polski**. Install [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) if your system needs it.
4. Click **Change** on the right to choose where to save files. The default is `%USERPROFILE%\Music\MusicDownloader`.

Fala asks for your language on every launch. The globe in the header lets you switch languages while keeping your selection, format and quality.

## Three ways to use Fala

### Download a video or playlist

Paste a link into the search field and press **Enter**. Fala displays up to 200 playlist entries and selects the first one. Pick individual items or click **Select all**, switch to **Video** and set a quality limit. **Download** shows how many items you selected.

### Search for music

Choose **YouTube** or **SoundCloud**, enter an artist and track title, and click **Search**. Compare the artists and durations of up to 15 results. Select tracks and choose **Audio**. For supported formats, enable **Tags and cover art**. Metadata availability depends on the source.

### Extract audio from your recordings

Click **Choose MP4**, select one or more files, choose an audio format and click **Convert**. Fala reads the first audio track in each video. If a file already has the destination name, Fala adds a number, such as `Concert (2).mp3`. Conversion runs on your computer.

## Formats and quality

| Goal | Setting | Output |
| --- | --- | --- |
| Video | Video → MP4 | Best available or a limit of 480p, 720p, 1080p, 1440p or 4K |
| Source audio | Audio → Original | Best audio stream available from a link |
| Music for a media player | MP3, M4A, AAC | 96, 128, 192, 256 or 320 kb/s. MP3 also supports VBR V0 |
| Smaller files | Opus, OGG Vorbis | 96 or 128 kb/s |
| Further editing | FLAC, WAV, ALAC | Lossless encoding. ALAC uses the M4A container |

**Up to 1080p sets a ceiling.** A source available only at 720p will give you at most 720p. Increasing the bitrate or converting a lossy recording to FLAC cannot restore missing detail.

## Queue, history and files

- **Queue** shows the current or most recent batch. **Cancel** stops pending tasks. A running FFmpeg step may finish first.
- **Queue → Logs** displays timestamps, download progress, processing stages and saved files. Use **Warnings** or **Errors** to narrow the list. **Copy logs** copies the filtered view. The most recent 400 events stay in memory until the next batch or until Fala closes.
- **Retry failed** appears after a batch with errors. It retries only the failed items using their original format, quality and output folder. Previous attempts stay visible in the log.
- **History** lists the last 100 saves. Click the folder icon next to an entry to locate the file in Explorer.
- **Download names** include a source identifier, format and selected quality limit. You can keep `[mp4-1080p].mp4` and `[mp3-320k].mp3` side by side. Repeating a download with the same settings may reuse a previous file.
- **Local settings** include the output folder, titles and file paths in `%USERPROFILE%\.fala.json`. To reset them, close the app and move that file elsewhere. Your media stays in its original folders.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Missing FFmpeg or FFprobe | Check both EXE files are next to `Fala.exe` or available on `PATH`. Restart Fala. |
| Download is disabled | Select at least one item, check for a missing tool warning and wait for any active batch to finish. |
| Selected quality unavailable | Try **Best**. Available streams and codecs vary by service. |
| YouTube download fails | Check for a newer Fala release. Some videos require [Deno](https://deno.com/) on `PATH`. |
| No audio track | Open the file in a media player and check that it contains audio. |
| A history entry points to a missing file | Check whether the file has been moved, renamed or deleted. |

## For developers

<details>
<summary><strong>Run from source and use the command line</strong></summary>

Clone the repository or choose **Code → Download ZIP** and extract it. Install [Python 3.12](https://www.python.org/downloads/windows/) with the PATH option. Follow the WebView2 and FFmpeg steps above, placing the tools next to `Start.bat`. The first run of this script installs dependencies into `.venv`. Keep the console window open.

After the first launch, open PowerShell in the project folder. Replace `URL` with your own link.

```powershell
.\.venv\Scripts\python.exe music_dl.py --help
.\.venv\Scripts\python.exe music_dl.py "URL" -f mp4 --height 1080
.\.venv\Scripts\python.exe music_dl.py "URL" -f mp3 -q 192 --no-tags
.\.venv\Scripts\python.exe music_dl.py "URL" --playlist -f flac -o ".\Album"
```

Running without arguments opens the desktop app. The CLI uses Polish messages and selects the first YouTube result for text searches. Use `--playlist` for the whole playlist. An exit code of 1 indicates at least one requested target failed.

</details>

<details>
<summary><strong>Build, test and navigate the code</strong></summary>

`Build_EXE.bat` creates `dist\Fala.exe` and copies FFmpeg and FFprobe if present next to the script. The regression test requires both tools. It generates a short video, serves it locally and checks that exporting MP3 preserves the previous MP4.

```powershell
.\.venv\Scripts\python.exe -m unittest discover -s tests -v
```

| File | Responsibility |
| --- | --- |
| [music_dl.py](music_dl.py) | Search, yt-dlp downloads, FFmpeg processing and CLI |
| [desktop.py](desktop.py) | Queue, local conversion, history and pywebview integration |
| [index.html](index.html) | Views, interaction and Polish and English interface strings |
| [windows.yml](.github/workflows/windows.yml) | Tests, Windows build, EXE startup check and packaging |

To verify a release, run `Get-FileHash .\Fala-Windows-x64.zip -Algorithm SHA256` in PowerShell and compare the result with `SHA256SUMS.txt` from the same release.

</details>
