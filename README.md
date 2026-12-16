<p align="center"><img src="assets/Fala.png" width="96" alt="Fala"></p>

<h1 align="center">Fala</h1>

<div align="center">

**Lekki program do pobierania i konwersji multimediów.**

![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D4) ![Rust](https://img.shields.io/badge/Rust-egui-DEA584?logo=rust) [![MIT](https://img.shields.io/badge/License-MIT-2ea44f)](LICENSE)

**[Pobierz](https://github.com/3mmajestic/Fala/releases)** · Polski / [English](README.en.md) · [Informacje o wydaniu](docs/releases/v0.3.0.md)

</div>

Fala to darmowa, natywna aplikacja dla Windows, napisana w Rust. Nie wymaga instalacji Pythona ani WebView2.

## Funkcje

- Wyszukiwanie i pobieranie z YouTube oraz SoundCloud.
- Wybór pozycji z playlist, kolejka, postęp, anulowanie i ponawianie zadań.
- Lokalna konwersja MP4 na audio, historia i logi.
- Ciemny interfejs PL/EN z własnym kolorem akcentu.

| Wideo | Audio |
| --- | --- |
| MP4 do 4K (zależnie od źródła) | MP3, M4A, AAC, Opus, OGG, FLAC, WAV, ALAC, oryginał |

Konwersja nie przywraca utraconej jakości.

## Pierwsze uruchomienie

1. Pobierz `Fala.exe` z [Releases](https://github.com/3mmajestic/Fala/releases) (wersja Rust: v0.3.0, po publikacji).
2. Pobierz [yt-dlp.exe](https://github.com/yt-dlp/yt-dlp/releases) oraz [FFmpeg i FFprobe](https://ffmpeg.org/download.html#build-windows). Umieść je obok aplikacji lub w PATH. Niektóre źródła wymagają również [Deno](https://deno.com/).
3. Uruchom aplikację i wybierz folder zapisu.

[Instrukcja i weryfikacja SHA-256](docs/Wydania.md)

## Prywatność i bezpieczeństwo

Bez kont, reklam, abonamentów i telemetrii Fali. Ustawienia oraz historia są zapisywane lokalnie w `%USERPROFILE%\.fala.json`. Konwersja lokalna nie przesyła plików do chmury. Pobieranie i wyszukiwanie wymagają połączenia z serwisami źródłowymi.

Projekt nie przeszedł niezależnego audytu bezpieczeństwa. Pobieraj tylko materiały, do których masz uprawnienia, zgodnie z prawem i regulaminami serwisów.

[Prywatność](PRIVACY.md) · [Bezpieczeństwo](SECURITY.md)

## Dla programistów

Wymagania: Rust (rustup), Microsoft C++ Build Tools oraz narzędzia multimedialne wymienione powyżej.

| Polecenie | Działanie |
| --- | --- |
| `Start.bat` | Uruchomienie ze źródeł |
| `Build_EXE.bat` | Kompilacja do `dist/Fala.exe` |
| `cargo test --locked --manifest-path rust/Cargo.toml` | Testy |

[Dokumentacja Rust i CLI](rust/README.md) · [GitHub Actions](https://github.com/3mmajestic/Fala/actions) · [Zgłoś problem](https://github.com/3mmajestic/Fala/issues)

## Licencja

[MIT](LICENSE) © 2026 3mmajestic. Licencje komponentów zewnętrznych są dostępne offline w **Ustawienia → O programie → Licencje i autorzy** oraz w [dokumentacji](THIRD_PARTY_NOTICES.md).

Jeśli Fala Ci się przydaje, możesz zostawić gwiazdkę na GitHubie.
