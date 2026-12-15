<p align="center">
  <img src="assets/Fala.png" width="128" height="128" alt="Fala logo">
</p>

<h1 align="center">Fala</h1>

<div align="center">

![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4?logo=windows&logoColor=white) ![Python](https://img.shields.io/badge/Python-3.12-3776AB?logo=python&logoColor=white) [![Version](https://img.shields.io/badge/Version-v0.2.0-8250DF)](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0) ![Development](https://img.shields.io/badge/Development-Paused-BF8700)

**Download a video, save music or extract audio from your own MP4 files.**

*Fun fact: Fala means “wave” in Polish. Sound travels in waves, making the name a fitting reference to music and audio, while the logo resembles an audio waveform.*

Windows 10 and 11 x64  ·  [Polski](README.md) / English

**[Download Fala v0.2.0 for Windows](https://github.com/3mmajestic/Fala/releases/download/v0.2.0/Fala-Windows-x64.zip)**  ·  [Release notes](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0)  ·  [SHA-256](https://github.com/3mmajestic/Fala/releases/download/v0.2.0/SHA256SUMS.txt)

</div>

> [!NOTE]
> **Development is temporarily paused.** There is no set date for work to resume. Version v0.2.0 remains available. Changes to third-party services may affect search and downloads over time.

> [!CAUTION]
> **There is an error that the developer is aware of.** After downloading an .mp4 file, the video fails to display and the player crashes. This will be fixed once work on the project resumes.

> [!TIP]
> **Discover MOST too! 🧡**
> While Fala development is paused, I'm working on MOST — an app for direct, encrypted file sharing over a local network, intended to be free and open source, without cloud services, ads or mandatory accounts. The project is currently in development.
> **[Visit the MOST website](https://3mmajestic.github.io/MOST-Website/)** · [Try the interactive demo](https://3mmajestic.github.io/MOST-Website/demo/)

<div align="center">

[Quick start](#quick-start) · [Formats](#formats-and-quality) · [Logs and retries](#queue-and-logs) · [Privacy](#privacy-and-data) · [Usage](#permitted-use) · [Troubleshooting](#troubleshooting)

</div>

![Fala displaying sample search results with two videos selected for MP4 download at up to 1080p](docs/fala-en.png)

Paste a link, search YouTube or SoundCloud, or choose a file from your computer. Pick individual items from a playlist and save the same recording as an MP4 video and a separate audio file. **Local MP4 conversion runs on your computer.**

## Quick start

1. Download **[Fala-Windows-x64.zip](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0)** from **Releases → Assets**. Extract the entire archive to get `Fala.exe` and the bilingual `Start.txt` guide. The EXE includes Python.
2. Set up **FFmpeg and FFprobe**. If both tools are already on `PATH`, continue to step 3. Otherwise, download [FFmpeg for Windows](https://ffmpeg.org/download.html#build-windows), extract it and copy `ffmpeg.exe` and `ffprobe.exe` from its `bin` folder next to `Fala.exe`.
3. Open `Fala.exe` and select **English** or **Polski**. Install [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) if your system needs it.
4. Click **Change** on the right to choose where to save files. The default is `%USERPROFILE%\Music\MusicDownloader`.

Fala asks for your language on every launch. The globe in the header lets you switch languages while keeping your selection, format and quality.

<details>
<summary><strong>Upgrade from v0.1.0 and verify the ZIP</strong></summary>

Close Fala and replace `Fala.exe` in your existing folder. Keep `ffmpeg.exe` and `ffprobe.exe`. Fala will reuse your history and output folder.

Before extracting the ZIP, open PowerShell in your download folder and run `Get-FileHash .\Fala-Windows-x64.zip -Algorithm SHA256`. Compare the result with `SHA256SUMS.txt` from the same release. If they differ, download the ZIP again before running Fala.

</details>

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

## Queue and logs

**Queue** shows the current or most recent batch. **Cancel** stops pending tasks. A running FFmpeg step may finish first.

If two out of ten downloads fail, you can retry just those two.

1. Open **Queue → Logs**. Turn off **Auto-scroll** to keep a particular event in view.
2. Select **Errors** or **Warnings**. **Copy logs** copies only the visible entries to your clipboard.
3. When the batch finishes, fix the cause of the error and select **Retry failed**. Fala reuses the original format, quality and folder. Earlier attempts stay in the log.

In **History**, click the folder icon to locate a file. Download names include a source ID and the selected options. You can keep `[mp4-1080p].mp4` and `[mp3-320k].mp3` side by side. Repeating a download with the same settings may reuse a previous file.

## Privacy and data

**Fala has no built-in telemetry or usage analytics.** The app does not send its developer personal data, search queries, download history, logs, crash reports or information about how you use the program. It does not require a Fala account.

The desktop app stores settings and history locally. Online features contact the services you use. Microsoft’s [WebView2 runtime](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy) handles its own diagnostics under Microsoft’s policies and Windows settings.

**When sharing diagnostics**, check terminal output as well as the activity log. Command-line errors may include a complete URL with a temporary access token. File paths may include your Windows username. Keep `.fala.json` private.

| Feature | What happens to your data |
| --- | --- |
| Choose MP4 | FFmpeg processes the video on your computer. Fala does not upload it to a conversion service. |
| Search and downloads | yt-dlp connects to the source platform and media servers. These services receive the relevant search requests or resource URLs and see your connection’s IP address. Their own privacy policies apply, including those of [Google](https://policies.google.com/privacy?hl=en) and [SoundCloud](https://help.soundcloud.com/hc/en-us/articles/115003570428-Privacy-on-SoundCloud). |
| History and settings | `%USERPROFILE%\.fala.json` stores the output folder and up to 100 history entries with titles, paths and formats. To clear these records, close Fala and delete the file. This leaves your media in place. |
| Activity log | Fala keeps the most recent 400 events in memory until a new batch starts or you close the app. A copy on your system clipboard may remain longer. |

> [!TIP]
> Before sharing logs, remove private titles, paths containing usernames, URLs and any other sensitive details from your copy. A single error entry and your Fala version are often enough to report a problem.

## Permitted use

Fala is an independent, non-commercial hobby project by 3mmajestic, created out of passion for technology and learning, with no intention of making money from the application. It is available free of charge, without ads, subscriptions or mandatory Fala accounts. The source code is available in this repository; its use is subject to the applicable licenses. Privacy and security are priorities, but absolute security cannot be guaranteed. Development takes place in spare time, without fixed release dates or guaranteed support.

Use your own material or content you have permission to use. Check that the download method complies with applicable law and the source platform’s terms, including [YouTube](https://www.youtube.com/static?template=terms) and [SoundCloud](https://soundcloud.com/terms-of-use). Do not bypass technical protections or access restrictions. Before sharing or publishing video, music or artwork, check that you have the rights to do so.

Fala is an independent project with no affiliation to YouTube or SoundCloud. The platforms may change content availability and supported formats.

[Third-party components, versions and licenses](THIRD_PARTY_NOTICES.md)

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

Python runs the queue on a worker thread and calls yt-dlp directly. FFmpeg handles media conversion and pywebview renders the local HTML interface. When profiling, measure EXE startup, service response times and encoding time separately.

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

`Build_EXE.bat` creates `dist\Fala.exe` and copies FFmpeg and FFprobe if present next to the script. The tests cover retrying failed jobs and saving MP3 without overwriting an earlier MP4. The media test uses FFmpeg, FFprobe and a temporary local HTTP server. After building on Windows, run the second command to compare the EXE icon with the source file.

```powershell
.\.venv\Scripts\python.exe -m unittest discover -s tests -v
.\.venv\Scripts\python.exe tests\check_icon.py
```

| File | Responsibility |
| --- | --- |
| [music_dl.py](music_dl.py) | Search, yt-dlp downloads, FFmpeg processing and CLI |
| [desktop.py](desktop.py) | Queue, local conversion, history and pywebview integration |
| [index.html](index.html) | Views, interaction and Polish and English interface strings |
| [windows.yml](.github/workflows/windows.yml) | Tests, Windows build, EXE startup check and packaging |

[Release workflow and SHA-256 verification (Polish)](docs/Wydania.md)

</details>

## A message from the author

Fala was created out of a passion for programming and a desire to build something useful for others. The project is not intended to generate profit. If you enjoy the app, consider leaving a star ⭐ on [GitHub](https://github.com/3mmajestic/Fala). It is a small gesture that motivates me to create more projects.

Thank you for your interest!

— 3mmajestic
