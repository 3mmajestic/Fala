<p align="center"><img src="assets/Fala.png" width="96" alt="Fala"></p>

<h1 align="center">Fala</h1>

<div align="center">

**Lightweight media downloader and converter.**

![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D4) ![Rust](https://img.shields.io/badge/Rust-egui-DEA584?logo=rust) [![MIT](https://img.shields.io/badge/License-MIT-2ea44f)](LICENSE)

**[Download](https://github.com/3mmajestic/Fala/releases)** · [Polski](README.md) / English · [Changelog](docs/releases/v0.3.0.md)

</div>

Fala is a free native Windows application written in Rust. No separate Python installation or WebView2 is required.

## Features

- Search and download from YouTube and SoundCloud.
- Playlist selection, queue, progress, cancellation and retry.
- Local MP4-to-audio conversion, history and logs.
- Dark Polish/English interface with a customizable accent.

| Video | Audio |
| --- | --- |
| MP4 up to 4K (source dependent) | MP3, M4A, AAC, Opus, OGG, FLAC, WAV, ALAC, original |

Conversion cannot restore lost quality.

## Quick start

1. Download `Fala.exe` from [Releases](https://github.com/3mmajestic/Fala/releases) (Rust version: v0.3.0, once published).
2. Download [yt-dlp.exe](https://github.com/yt-dlp/yt-dlp/releases) and [FFmpeg and FFprobe](https://ffmpeg.org/download.html#build-windows). Place them next to the app or on PATH. Some sources also require [Deno](https://deno.com/).
3. Launch Fala and choose an output folder.

[Setup and SHA-256 verification (Polish)](docs/Wydania.md)

## Privacy and security

No accounts, ads, subscriptions or Fala telemetry. Settings and history are stored locally in `%USERPROFILE%\.fala.json`. Local conversion does not upload files to the cloud. Search and downloads connect to source services.

The project has not undergone an independent security audit. Only download content you have permission to use, in accordance with applicable laws and service terms.

[Privacy](PRIVACY.md) · [Security](SECURITY.md)

## For developers

Requirements: Rust (rustup), Microsoft C++ Build Tools and the media tools listed above.

| Command | Action |
| --- | --- |
| `Start.bat` | Run from source |
| `Build_EXE.bat` | Build `dist/Fala.exe` |
| `cargo test --locked --manifest-path rust/Cargo.toml` | Run tests |

[Rust and CLI documentation](rust/README.md) · [GitHub Actions](https://github.com/3mmajestic/Fala/actions) · [Report an issue](https://github.com/3mmajestic/Fala/issues)

## License

[MIT](LICENSE) © 2026 3mmajestic. Third-party licenses are available offline under **Settings → About → Licenses & credits** and in the [documentation](THIRD_PARTY_NOTICES.md).

If you find Fala useful, consider leaving a star on GitHub.
