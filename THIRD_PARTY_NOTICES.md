# Fala Rust · Komponenty zewnętrzne / Third-party notices

Dokument roboczy dla wersji Rust. / Working index for the Rust preview.

Wykaz składników starego wydania: [Fala v0.2.0](docs/releases/v0.2.0-notices.md).

## Bezpośrednie zależności / Direct dependencies

Źródłem listy jest [Cargo.toml](rust/Cargo.toml). Dokładne wersje i zależności przechodnie należy ustalić dla konkretnej kompilacji. / See Cargo.toml; exact versions and transitive dependencies must be identified for each build.

| Komponent / Component | Zastosowanie / Purpose | Źródło i warunki / Source and terms |
| --- | --- | --- |
| egui / eframe | Natywny GUI / Native GUI | [egui](https://github.com/emilk/egui) |
| rfd | Dialogi plików / File dialogs | [rfd](https://crates.io/crates/rfd) |
| clap | CLI | [clap](https://crates.io/crates/clap) |
| serde, serde_json | JSON | [serde](https://crates.io/crates/serde), [serde_json](https://crates.io/crates/serde_json) |
| tempfile | Pliki tymczasowe / Temporary files | [tempfile](https://crates.io/crates/tempfile) |
| regex | Wyrażenia regularne / Regular expressions | [regex](https://crates.io/crates/regex) |
| chrono | Czas / Time | [chrono](https://crates.io/crates/chrono) |
| ctrlc | Anulowanie CLI / CLI cancellation | [ctrlc](https://crates.io/crates/ctrlc) |
| windows-sys | Windows Job Objects | [windows-sys](https://crates.io/crates/windows-sys) |
| libc | Grupy procesów Unix / Unix process groups | [libc](https://crates.io/crates/libc) |
| winresource | Zasoby EXE / Executable resources | [winresource](https://crates.io/crates/winresource) |

## Narzędzia zewnętrzne / External tools

- [yt-dlp](https://github.com/yt-dlp/yt-dlp#licensing) — wyszukiwanie i pobieranie / search and downloads.
- [FFmpeg i FFprobe](https://ffmpeg.org/legal.html) — konwersja i analiza / conversion and inspection.
- [Deno](https://github.com/denoland/deno/blob/main/LICENSE.md) — opcjonalna obsługa JavaScript / optional JavaScript runtime.

Przed publikacją lub redystrybucją sprawdź licencje i rzeczywisty skład paczki, również zależności przechodnie, oraz dołącz wymagane teksty licencji, informacje o autorach i ewentualny kod źródłowy. Sam wykaz nie jest kompletnym zestawem informacji licencyjnych wydania.

Before publishing or redistributing, verify the actual package contents and licenses, including transitive dependencies, and include all required license texts, copyright notices and corresponding source where applicable. This index is not a complete release license inventory and does not license Fala's own code.

## Candidate notice bundle / Pakiet roboczy

Windows CI collects license and notice files from resolved Cargo package sources into `third-party/` in the preview ZIP, with a machine-readable inventory. Review flags and any missing, nested or unusual notices before redistribution. In particular `epaint_default_fonts` includes OFL-1.1 and Ubuntu-font-1.0 obligations. Fala's own source is licensed under MIT (see LICENSE). External media tools are still distributed separately.

The Windows preview now embeds the collected notice texts in Fala.exe (Settings → About → Licenses & credits). The separate Fala-License-review CI artifact retains the source notices and inventory for review. The standalone EXE is a candidate distribution until missing source notices and all applicable obligations are reviewed. The egui 0.31.1 root license texts and emoji font notice are taken from the exact upstream release under docs/licenses/egui-0.31.1.

RC1: the successful Windows inventory at 91afc17 contains 149 components, with four missing source notices. The collector now attempts to restore the known license files for these exact crate versions at their clean Cargo-recorded Git revisions and includes applicable Khronos XML notices. Failed lookups remain flagged; no missing-notice flags may remain before draft release creation. The collected license texts still require final review.

## Stable Rust distribution (v0.3.0)

RC1 run 49888934274 collected 149 Windows dependency entries and no missing-notice flags. The four recovered upstream license sets are now retained in docs/licenses with exact source revisions. The ANGLE registry BSD notice from the khronos_api 3.1.0 submodule is included as well. Fala.exe embeds the actual build's collected license texts. This is a practical notice review, not an independent legal audit. External tools remain separate.
