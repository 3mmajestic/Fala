# Fala — migracja Rust (alpha)

Wersja robocza, nie zastępuje jeszcze stabilnego wydania. Poprzedni kod Python pozostaje dostępny w tagu v0.2.0 i historii Git, ale nie jest potrzebny w tej gałęzi. Rust steruje samodzielnymi
programami yt-dlp, FFmpeg i FFprobe; instalacja interpretera Python nie jest
potrzebna na Windows, jeżeli używany jest samodzielny yt-dlp.exe.
Sam yt-dlp nadal jest projektem napisanym w Pythonie.

## Uruchomienie na Windows x64

Zainstaluj Rust (rustup), Microsoft C++ Build Tools, WebView2 Runtime oraz
umieść yt-dlp.exe, ffmpeg.exe i ffprobe.exe w PATH lub obok wynikowego EXE.
Niektóre źródła mogą wymagać Deno.

```powershell
cd rust
cargo test
cargo build --release --features gui --bin fala-desktop
cargo run --features gui --bin fala-desktop
```

CLI (bez GUI i bez WebView2):

```sh
cargo run -- search "daft punk" --source youtube
cargo run -- download "daft punk" -f mp3 -q 192 -o downloads
cargo run -- convert sample.mp4 -f flac -o downloads
```

Pobieraj tylko materiały, do których masz uprawnienia. Konwersja lokalna nie
wysyła plików do sieci. Rust nie dodaje telemetrii. Nie uruchamiaj wersji
Python i Rust równocześnie, gdy korzystają z tego samego pliku .fala.json.

## Status

- Przeniesione w kodzie: wyszukiwanie i playlisty, profile formatów,
  pobieranie, konwersja, wykrywanie narzędzi, podstawowe CLI, kolejka,
  ponawianie nieudanych zadań, anulowanie, historia, logi, wybór folderu,
  wybór lokalnych MP4. GUI wykorzystuje istniejący index.html oraz most
  Tauri zamiast pywebview; polskie i angielskie tłumaczenia pozostają.
- MP4: preferowany H.264 (AVC), z fallbackiem do innych kodeków.
  To ogranicza ryzyko niezgodności odtwarzacza, lecz nie gwarantuje naprawy
  zgłoszonej awarii; potrzebne są testy z odtwarzaczem Windows.
- Brakuje liczbowego postępu pobierania na żywo (GUI używa na razie
  postępu nieokreślonego), diagnostyki pośrednich etapów yt-dlp,
  zgodności CLI 1:1, pełnego zatrzymywania procesów przy zamykaniu okna,
  dodatkowych testów integracyjnych oraz pełnego procesu publikacji wydań.
- Anulowanie w bibliotece i GUI jest dostępne; CLI jeszcze nie podłącza
  Ctrl+C. Na systemach innych niż Windows nie zatrzymuje całego drzewa.
- Lokalna publikacja przez hard link wymaga systemu plików z obsługą
  dowiązań twardych; obsługa FAT/exFAT wymaga osobnego rozwiązania.
- Pierwszy workflow Rust zakończył się sukcesem: [CI](https://github.com/3mmajestic/Fala/actions/runs/49853602507). Zmiany po tej kompilacji wymagają ponownej weryfikacji. Nie jest to jeszcze wydanie stabilne.
