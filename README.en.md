<p align="center">
  <img src="assets/Fala.png" width="128" height="128" alt="Fala logo">
</p>

<h1 align="center">Fala</h1>

<div align="center">

![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4?logo=windows&logoColor=white) ![Rust](https://img.shields.io/badge/Rust-stable-DEA584?logo=rust) ![egui](https://img.shields.io/badge/GUI-egui%20%2F%20eframe-8250DF) [![Version](https://img.shields.io/badge/Version-v0.2.0-8250DF)](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0) [![Development](https://img.shields.io/badge/Development-Rust%20migration-DEA584?logo=rust)](https://github.com/3mmajestic/Fala/pull/1)

**Download a video, save music or extract audio from your own MP4 files.**

Windows 10 and 11 x64  ·  [Polski](README.md) / English

**[Download Fala v0.2.0 for Windows](https://github.com/3mmajestic/Fala/releases/download/v0.2.0/Fala-Windows-x64.zip)**  ·  [Release notes](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0)  ·  [SHA-256](https://github.com/3mmajestic/Fala/releases/download/v0.2.0/SHA256SUMS.txt)

</div>

> [!NOTE]
> **Fala is currently being rewritten from Python to Rust.** Development has resumed. The new version uses Rust and a native egui interface, and progress can be followed on the [`migration/rust` branch](https://github.com/3mmajestic/Fala/tree/migration/rust) and in [Pull Request #1](https://github.com/3mmajestic/Fala/pull/1). Version v0.2.0 remains available until a new stable release is published.

> [!CAUTION]
> **The previous v0.2.0 release had an MP4 playback issue.** Maintainer testing of the Rust version, including downloaded MP4 playback, succeeded. The v0.3.0-rc.1 candidate is being prepared on the migration branch.

<div align="center">

[Quick start](#quick-start) · [Formats](#formats-and-quality) · [Features](#main-features) · [Privacy](#privacy-and-data) · [Usage](#permitted-use) · [Troubleshooting](#troubleshooting)

</div>

![Fala displaying sample search results with two videos selected for MP4 download at up to 1080p](docs/fala-en.png)

*Historical screenshot of v0.2.0.*

Paste a link, search YouTube or SoundCloud, or choose a file from your computer. Pick individual items from a playlist and save the same recording as an MP4 video and a separate audio file. **Local MP4 conversion runs on your computer.**

## Quick start

The steps below apply to the stable v0.2.0 release. The Rust preview does not require WebView2; see the [preview guide](rust/README.md).

1. Download [Fala v0.2.0](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0) and extract the entire ZIP.
2. Set up [FFmpeg and FFprobe](https://ffmpeg.org/download.html#build-windows) — place both EXE files next to Fala.exe or on PATH.
3. Open Fala.exe, select a language and output folder. Install [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) if needed.

## Project direction

Fala remains a lightweight media downloader and converter, without a built-in player. The native interface is inspired by MOST and supports a custom accent color in Settings, with a neutral dark background and consistent active-control styling.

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

Search and downloads require internet access: yt-dlp contacts source services, which receive queries or resource URLs and see your IP address. [Google](https://policies.google.com/privacy?hl=en), [SoundCloud](https://help.soundcloud.com/hc/en-us/articles/115003570428-Privacy-on-SoundCloud) and, in the older v0.2.0 release, [Microsoft WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy) have their own privacy and diagnostic policies.

Remove private paths, titles and sensitive URLs before sharing logs or terminal output.

## Permitted use

Fala is a free, independent hobby project by 3mmajestic, without a profit motive, ads or subscriptions. Its source code is publicly available on GitHub for inspection. Absolute security and ongoing support are not guaranteed.

Only download material you have permission to use. Follow applicable law and the terms of [YouTube](https://www.youtube.com/static?template=terms) and [SoundCloud](https://soundcloud.com/terms-of-use). Do not bypass technical protections or access restrictions. Fala is not affiliated with these services.

[Third-party components](THIRD_PARTY_NOTICES.md)

Copyright © 2026 3mmajestic (original code and materials). Public inspection does not grant general redistribution permission.

[Privacy](PRIVACY.md) · [Security](SECURITY.md)

## Troubleshooting

- Missing FFmpeg/FFprobe: check their location and restart Fala.
- Failed download: check queue logs and retry.
- Quality unavailable: select Best. Some YouTube videos require [Deno](https://deno.com/).

## For developers

This branch contains the Rust + egui development version (v0.3.0-alpha.2). Install Rust (rustup), Microsoft C++ Build Tools and the standalone `yt-dlp.exe`, `ffmpeg.exe` and `ffprobe.exe` tools (on PATH or in the project directory). Run `Start.bat` from source or `Build_EXE.bat` to build the EXE in `dist/`. Tests: `cargo test --manifest-path rust/Cargo.toml`.

[Migration details and CLI](rust/README.md) · [Rust preview builds](https://github.com/3mmajestic/Fala/actions/workflows/rust-preview.yml)

[Release and SHA-256 verification guide (Polish)](docs/Wydania.md)

## A message from the author

Fala was created out of a passion for programming and a desire to build something useful for others. The project is not intended to generate profit. If you enjoy the app, consider leaving a star ⭐ on [GitHub](https://github.com/3mmajestic/Fala). It is a small gesture that motivates me to create more projects.

Thank you for your interest!

— 3mmajestic

**Discover MOST too! 🧡**

MOST is an app in development for encrypted file sharing over a local network.

**[Visit the MOST website](https://3mmajestic.github.io/MOST-Website/)** · [Try the interactive demo](https://3mmajestic.github.io/MOST-Website/demo/)

## License

Fala's own code is licensed under [MIT](LICENSE). Third-party components retain their own licenses, available in the Rust UI (Settings → About → Licenses & credits). The preview supplies Fala.exe and its SHA-256 checksum; install yt-dlp, FFmpeg and FFprobe separately.

## Release candidate

Fala v0.3.0-rc.1 is being prepared on `migration/rust`. The maintainer passed 38/38 reported checks on earlier Rust builds. Final CI and license review are still required; no release has been published yet.
