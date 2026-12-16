# Fala v0.3.0 — release checklist

## Automated gates

- [ ] Resolve a single Cargo.lock for each CI run; Linux, Windows and RustSec use that exact lockfile with locked builds.
- [ ] Linux and Windows unit and media integration tests (real FFmpeg and yt-dlp; local HTTP fixture).
- [ ] RustSec report: no unresolved vulnerability findings; review warnings and target applicability. This scans the Rust lockfile, not the binaries of external tools.
- [ ] Review dependency-licenses.json and include required license texts and notices; inventory alone is not a complete license bundle.
- [ ] ZIP SHA-256 verified and EXE version/icon checked.

## Manual Windows 10/11 verification

- [ ] Search YouTube and SoundCloud, paste URL, select multiple results.
- [ ] Download MP3, FLAC and MP4 at several resolutions; play outputs in the system player.
- [ ] Local MP4 conversion, duplicate names, folder names with percent signs and Unicode.
- [ ] Cancel during search/download, close during work, retry a failed queue, inspect logs.
- [ ] Missing tools, network loss, inaccessible output folder, corrupted input.
- [ ] Verify language, accent persistence, keyboard controls, 100/125/150% DPI, window resizing.
- [ ] Run idle startup/memory measurement on the same PC and conditions before/after changes.
- [ ] Verify official external tool provenance, licenses and SHA-256; review remaining known limitations.

## Measurement

Baseline from successful commit b68a93c: Fala.exe 6,853,120 bytes; ZIP 3,189,928 bytes; SHA-256 verified. Excludes media tools.

From PowerShell on an interactive Windows desktop, close Fala and run:

```powershell
.\docs\Measure-Fala.ps1 -Exe .\dist\Fala.exe -Runs 3
```

This measures approximate time until a main-window handle exists (50 ms polling), then working set and private bytes after 3 seconds idle. It is not a frame-render benchmark and does not include subprocess RAM during downloads. Do not compare results across different computers or conditions without qualification. Save fala-benchmark.json locally if needed.

## Release approval

No stable release until the automated gates and manual checks are reviewed. Keep main unchanged until the maintainer approves merging. Pin the reviewed Cargo.lock in the repository before publishing for reproducibility across CI runs; the shared CI lock artifact currently guarantees consistency within one run only. The preview package still requires separate media tools. This is not an independent security audit.
