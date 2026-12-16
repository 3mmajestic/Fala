<p align="center">
  <img src="assets/Fala.png" width="104" alt="Fala">
</p>

<h1 align="center">Fala</h1>

<p align="center"><strong>Lightweight media downloader and converter for Windows.</strong></p>

<div align="center">

[![Latest release](https://img.shields.io/github/v/release/3mmajestic/Fala?color=8250DF&label=Fala)](https://github.com/3mmajestic/Fala/releases/latest)
![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D4)
![Rust](https://img.shields.io/badge/Rust-egui-DEA584?logo=rust)
[![MIT](https://img.shields.io/badge/License-MIT-2ea44f)](LICENSE)

**[Download Fala.exe](https://github.com/3mmajestic/Fala/releases/latest/download/Fala.exe)** · [All releases](https://github.com/3mmajestic/Fala/releases) · [Polski](README.md) / English

</div>

Fala saves audio and video and extracts audio from your own MP4 files. Since version 0.3.0, it has a native egui interface and a Rust engine, without requiring a separate Python installation or WebView2.

<p align="center">
  <img src="docs/images/fala-native-preview.webp" width="850" alt="Native Fala interface with search, download settings and navigation">
</p>
<p align="center"><sub>Actual screenshot from Rust interface testing (v0.3.0-alpha.2, Polish interface).</sub></p>

[Features](#features) · [Formats](#formats) · [Quick start](#quick-start) · [Privacy](#privacy-and-security) · [For developers](#for-developers)

## Features

| Feature | What it does |
| --- | --- |
| Search | Find media on YouTube and SoundCloud by title or URL. |
| Queue | Select individual playlist entries, monitor progress, cancel and retry failed jobs. |
| Local conversion | Extract audio from MP4 files on your computer without uploading them to a conversion service. |
| File organization | Choose an output folder, include metadata and artwork, and export without overwriting existing files. |
| History and logs | Access recent exports and messages that help diagnose errors. |
| Personalization | Polish and English interface, neutral dark theme and a customizable accent. |

Fala remains a free, independent utility without a built-in player, accounts, ads or subscriptions.

## Formats

| Type | Available options |
| --- | --- |
| Video | MP4 — up to 4K, depending on source |
| Audio | MP3, M4A, AAC, Opus, OGG, FLAC, WAV, ALAC or original format |
| Local conversion input | MP4 files |

Choose quality before adding a job to the queue. Higher bitrates and lossless formats cannot restore quality lost in the source.

## Quick start

**Requirements:** Windows 10 or 11 x64. Fala is a portable EXE; external media tools are installed separately.

1. Download [Fala.exe](https://github.com/3mmajestic/Fala/releases/latest/download/Fala.exe) from the latest release.
2. Download standalone [yt-dlp.exe](https://github.com/yt-dlp/yt-dlp/releases) and [FFmpeg and FFprobe](https://ffmpeg.org/download.html#build-windows) from their official sources.
3. Place the tools next to Fala or add them to your system PATH.
4. Launch the app and choose an output folder.

Example portable setup:

```text
Fala/
├── Fala.exe
├── yt-dlp.exe
├── ffmpeg.exe
└── ffprobe.exe
```

Some sources may also require [Deno](https://deno.com/). The optional SHA256SUMS.txt release file lets you verify the EXE's integrity: [verification guide (Polish)](docs/Wydania.md).

### Using the app

Open **Discover**, choose a source, and search by title or paste a link. Choose Audio or Video, select your format and quality, then add selected results to the queue. Use the MP4 import option to convert your own local file.

### Troubleshooting

| Problem | What to check |
| --- | --- |
| Missing tools | Locate yt-dlp, FFmpeg and FFprobe, then restart Fala. |
| Download fails | Check queue logs, your internet connection and yt-dlp version; use Retry. |
| Quality unavailable | Choose a different resolution or the Best setting. |

If the problem persists, [open an issue on GitHub](https://github.com/3mmajestic/Fala/issues). Remove private file paths and URLs before sharing logs.

## Privacy and security

Fala does not collect telemetry or send your usage history to the developer. Settings and up to 100 history entries are stored locally in `%USERPROFILE%\.fala.json`. Logs (up to 400 events) stay in memory. Files go to your selected folder, and the app cleans up its own working directories after graceful job completion.

Search and downloads connect to source services. External tools have their own policies and licenses. Fala's source is public, and dependencies are checked with RustSec in CI; this is not an independent security audit.

Only use content you have permission to access and download, in accordance with applicable laws and service terms.

[Privacy policy](PRIVACY.md) · [Vulnerability reporting](SECURITY.md)

## For developers

Install Rust (rustup), Microsoft C++ Build Tools and the required media tools. From the repository directory, run:

| Command | Action |
| --- | --- |
| `Start.bat` | Run the application from source |
| `Build_EXE.bat` | Build a release executable at `dist/Fala.exe` |
| `cargo test --locked --manifest-path rust/Cargo.toml` | Core tests |
| `cargo test --locked --manifest-path rust/Cargo.toml --features gui` | Tests with the native GUI |

Dependencies are pinned in Cargo.lock. GitHub Actions handles Windows builds, integration tests and dependency audits.

[Rust and CLI documentation](rust/README.md) · [GitHub Actions](https://github.com/3mmajestic/Fala/actions) · [v0.3.0 release notes](docs/releases/v0.3.0.md)

## License

Fala's code is available under the [MIT license](LICENSE) © 2026 3mmajestic. Third-party license texts can be read and copied offline under **Settings → About → Licenses & credits**. See also [third-party notices](THIRD_PARTY_NOTICES.md).

---

If Fala is useful to you, consider leaving a star ⭐ on GitHub.
