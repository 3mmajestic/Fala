# Fala — migracja Rust (alpha)

Pierwszy etap migracji istniejącej Fali. Projekt Python pozostaje bez zmian.
Rust steruje samodzielnymi programami yt-dlp, FFmpeg i FFprobe; nie wymaga
instalowania interpretera Python na Windows, jeżeli używany jest samodzielny
yt-dlp.exe. Sam yt-dlp nadal jest projektem napisanym w Pythonie.

## Uruchomienie

Zainstaluj Rust (rustup), umieść yt-dlp, ffmpeg i ffprobe w PATH lub obok
wynikowego pliku wykonywalnego. Niektóre źródła mogą wymagać Deno.

```sh
cd rust
cargo test
cargo build --release
cargo run -- search "daft punk" --source youtube
cargo run -- download "daft punk" -f mp3 -q 192 -o downloads
cargo run -- convert sample.mp4 -f flac -o downloads
```

Pobieraj tylko materiały, do których masz uprawnienia. Konwersja lokalna nie
wysyła plików do sieci. Rust nie dodaje telemetrii.

## Status

- Przeniesione: wyszukiwanie, listy wyników i playlist, profile formatów,
  pobieranie, konwersja lokalna, rozpoznawanie narzędzi, podstawowe CLI.
- MP4: preferowany H.264 (AVC), z fallbackiem do innych kodeków.
  To ogranicza ryzyko niezgodności odtwarzacza, lecz nie gwarantuje naprawy
  zgłoszonej awarii; potrzebne są testy z odtwarzaczem Windows.
- Do wykonania: GUI i integracja WebView2, kolejka z retry i postępem,
  historia i migracja .fala.json, anulowanie z UI, test regresji pobierania,
  pakowanie, podpisy i dokumentacja wydań, zgodność CLI 1:1.
- Anulowanie procesu jest dostępne w bibliotece; CLI jeszcze nie podłącza
  Ctrl+C. Na systemach innych niż Windows nie zatrzymuje całego drzewa.
- Lokalna publikacja przez hard link wymaga systemu plików z obsługą
  dowiązań twardych; obsługa FAT/exFAT wymaga osobnego rozwiązania.
- Kod i testy nie były jeszcze uruchomione. Nie jest to wersja do wydania.
