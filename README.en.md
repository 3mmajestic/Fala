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

[Quick start](#quick-start) · [Formats](#formats-and-quality) · [Features](#main-features) · [Privacy](#privacy-and-data) · [Usage](#permitted-use) · [Troubleshooting](#troubleshooting)

</div>

![Fala displaying sample search results with two videos selected for MP4 download at up to 1080p](docs/fala-en.png)

Paste a link, search YouTube or SoundCloud, or choose a file from your computer. Pick individual items from a playlist and save the same recording as an MP4 video and a separate audio file. **Local MP4 conversion runs on your computer.**

## Quick start

1. Download [Fala v0.2.0](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0) and extract the entire ZIP.
2. Set up [FFmpeg and FFprobe](https://ffmpeg.org/download.html#build-windows) — place both EXE files next to Fala.exe or on PATH.
3. Open Fala.exe, select a language and output folder. Install [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) if needed.

## Main features

- Search and download media from YouTube and SoundCloud.
- Select playlist entries and queue downloads.
- Convert your own MP4 files to audio locally.
- History, logs, cancellation and retrying failed jobs.

## Formats and quality

| Video | Audio |
| --- | --- |
| MP4: up to 4K, depending on source | MP3, M4A, AAC, Opus, OGG, FLAC, WAV, ALAC or original |

Higher bitrates and lossless conversion cannot restore lost quality.

## Privacy and data

**Transparent source code.** Fala's source code is publicly available on GitHub free of charge. Anyone can inspect and review it independently. User safety is a design priority, but the project has not undergone an independent security audit.

**No sign-in, accounts, telemetry or Fala cloud.** The app does not require signing into any account for its supported features. It does not send the developer your history, logs, files or usage statistics.

- Downloaded and converted files stay on your computer, in your chosen folder.
- Settings and history (up to 100 entries) are stored locally in `%USERPROFILE%\.fala.json`. Delete this file after closing Fala to clear these records without deleting your media.
- Logs (up to 400 events) remain in memory until a new batch starts or the app closes. You can copy them manually.
- Downloads and conversions may create temporary files and component caches.
- Conversion of your own MP4 files runs locally, without uploading them to a conversion service.

Search and downloads require internet access: yt-dlp contacts source services, which receive queries or resource URLs and see your IP address. [Google](https://policies.google.com/privacy?hl=en), [SoundCloud](https://help.soundcloud.com/hc/en-us/articles/115003570428-Privacy-on-SoundCloud) and [Microsoft WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy) have their own privacy and diagnostic policies.

Remove private paths, titles and sensitive URLs before sharing logs or terminal output.

## Permitted use

Fala is a free, independent hobby project by 3mmajestic, without a profit motive, ads or subscriptions. Its source code is publicly available on GitHub under the applicable licenses. Absolute security and ongoing support are not guaranteed.

Only download material you have permission to use. Follow applicable law and the terms of [YouTube](https://www.youtube.com/static?template=terms) and [SoundCloud](https://soundcloud.com/terms-of-use). Do not bypass technical protections or access restrictions. Fala is not affiliated with these services.

[Third-party components and licenses](THIRD_PARTY_NOTICES.md)

**License status:** the source is public for inspection, but no open-source license has been selected for Fala. Third-party components retain their own licenses.

Copyright © 2026 3mmajestic (original code and materials). Public inspection does not grant general redistribution permission. Binary release compliance with dependency licenses, particularly Mutagen (GPL), requires review before further distribution.

[Privacy](PRIVACY.md) · [Security](SECURITY.md)

## Troubleshooting

- Missing FFmpeg/FFprobe: check their location and restart Fala.
- Failed download: check queue logs and retry.
- Quality unavailable: select Best. Some YouTube videos require [Deno](https://deno.com/).

## For developers

Python 3.12, yt-dlp, FFmpeg and pywebview. Run `Start.bat` from source or `Build_EXE.bat` to build the EXE. Tests: `python -m unittest discover -s tests -v` in the project environment.

[Release and SHA-256 verification guide (Polish)](docs/Wydania.md)

## A message from the author

Fala was created out of a passion for programming and a desire to build something useful for others. The project is not intended to generate profit. If you enjoy the app, consider leaving a star ⭐ on [GitHub](https://github.com/3mmajestic/Fala). It is a small gesture that motivates me to create more projects.

Thank you for your interest!

— 3mmajestic
