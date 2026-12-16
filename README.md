<p align="center">
  <img src="assets/Fala.png" width="104" alt="Fala">
</p>

<h1 align="center">Fala</h1>

<p align="center"><strong>Lekki program do pobierania i konwersji multimediów dla Windows.</strong></p>

<div align="center">

[![Najnowsze wydanie](https://img.shields.io/github/v/release/3mmajestic/Fala?color=8250DF&label=Fala)](https://github.com/3mmajestic/Fala/releases/latest)
![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D4)
![Rust](https://img.shields.io/badge/Rust-egui-DEA584?logo=rust)
[![MIT](https://img.shields.io/badge/License-MIT-2ea44f)](LICENSE)

**[Pobierz Fala.exe](https://github.com/3mmajestic/Fala/releases/latest/download/Fala.exe)** · [Wszystkie wydania](https://github.com/3mmajestic/Fala/releases) · Polski / [English](README.en.md)

</div>

Fala pozwala zapisywać audio i wideo oraz wyodrębniać dźwięk z własnych plików MP4. Od wersji 0.3.0 aplikacja korzysta z natywnego interfejsu egui i silnika napisanego w Rust, bez konieczności instalowania Pythona czy WebView2.

<p align="center">
  <img src="docs/images/fala-native-preview.webp" width="850" alt="Natywny interfejs Fali: wyszukiwanie, ustawienia pobierania i nawigacja">
</p>
<p align="center"><sub>Autentyczny zrzut z testów interfejsu Rust (v0.3.0-alpha.2).</sub></p>

[Możliwości](#możliwości) · [Formaty](#formaty) · [Pierwsze uruchomienie](#pierwsze-uruchomienie) · [Prywatność](#prywatność-i-bezpieczeństwo) · [Dla programistów](#dla-programistów)

## Możliwości

| Funkcja | Co umożliwia |
| --- | --- |
| Wyszukiwanie | Znajdowanie materiałów na YouTube i SoundCloud na podstawie tytułu lub adresu URL. |
| Kolejka | Wybieranie pojedynczych pozycji z playlist, śledzenie postępu, anulowanie i ponawianie nieudanych zadań. |
| Konwersja lokalna | Wyodrębnianie audio z plików MP4 na dysku, bez wysyłania ich do zewnętrznej usługi. |
| Organizacja plików | Wybór folderu zapisu, dołączanie metadanych i okładki oraz eksport bez nadpisywania istniejących plików. |
| Historia i logi | Dostęp do ostatnich eksportów oraz komunikatów pomocnych przy diagnozowaniu błędów. |
| Personalizacja | Polski i angielski interfejs, neutralny ciemny motyw oraz własny kolor akcentu. |

Program pozostaje niezależnym, darmowym narzędziem bez wbudowanego odtwarzacza, kont, reklam i abonamentu.

## Formaty

| Rodzaj | Dostępne opcje |
| --- | --- |
| Wideo | MP4 — do 4K, zależnie od materiału źródłowego |
| Audio | MP3, M4A, AAC, Opus, OGG, FLAC, WAV, ALAC lub format oryginalny |
| Pliki wejściowe do konwersji | Lokalne MP4 |

Jakość można dostosować przed dodaniem zadania do kolejki. Wyższy bitrate ani format bezstratny nie przywrócą jakości utraconej w źródle.

## Pierwsze uruchomienie

**Wymagania:** Windows 10 lub 11 x64. Fala jest przenośną aplikacją EXE; narzędzia multimedialne instalowane są oddzielnie.

1. Pobierz [Fala.exe](https://github.com/3mmajestic/Fala/releases/latest/download/Fala.exe) z najnowszego wydania.
2. Pobierz samodzielny [yt-dlp.exe](https://github.com/yt-dlp/yt-dlp/releases) oraz [FFmpeg i FFprobe](https://ffmpeg.org/download.html#build-windows) z oficjalnych źródeł.
3. Umieść narzędzia obok Fali lub dodaj je do systemowego PATH.
4. Uruchom program i wybierz folder zapisu.

Przykładowa konfiguracja przenośna:

```text
Fala/
├── Fala.exe
├── yt-dlp.exe
├── ffmpeg.exe
└── ffprobe.exe
```

Niektóre źródła mogą wymagać dodatkowo [Deno](https://deno.com/). Opcjonalny plik SHA256SUMS.txt z wydania pozwala sprawdzić integralność EXE: [instrukcja weryfikacji](docs/Wydania.md).

### Korzystanie z aplikacji

W zakładce **Odkrywaj** wybierz źródło i wpisz tytuł lub wklej link. Ustaw tryb Audio lub Wideo, format oraz jakość, zaznacz wyniki i dodaj je do kolejki. Aby przekonwertować własny plik, użyj opcji **Importuj MP4**.

### Rozwiązywanie problemów

| Problem | Co sprawdzić |
| --- | --- |
| Brak narzędzi | Lokalizację yt-dlp, FFmpeg i FFprobe, następnie uruchom ponownie aplikację. |
| Błąd pobierania | Logi kolejki, połączenie internetowe i aktualność yt-dlp; użyj opcji ponowienia. |
| Niedostępna jakość | Wybierz inną rozdzielczość lub ustawienie Najlepsza. |

Jeżeli problem nadal występuje, [zgłoś go na GitHubie](https://github.com/3mmajestic/Fala/issues). Przed udostępnieniem logów usuń prywatne ścieżki i adresy URL.

## Prywatność i bezpieczeństwo

Fala nie zbiera telemetrii ani nie wysyła autorowi historii użytkowania. Ustawienia i maksymalnie 100 wpisów historii pozostają lokalnie w `%USERPROFILE%\.fala.json`. Logi (do 400 zdarzeń) są przechowywane w pamięci. Pliki trafiają do wybranego folderu, a aplikacja sprząta własne katalogi robocze po kontrolowanym zakończeniu zadania.

Wyszukiwanie i pobieranie wymagają połączenia z serwisami źródłowymi. Zewnętrzne programy podlegają własnym zasadom i licencjom. Kod Fali jest publiczny, a zależności sprawdzane są w CI za pomocą RustSec; nie jest to niezależny audyt bezpieczeństwa.

Korzystaj wyłącznie z materiałów, do których masz uprawnienia, przestrzegając prawa i regulaminów serwisów.

[Polityka prywatności](PRIVACY.md) · [Zgłaszanie podatności](SECURITY.md)

## Dla programistów

Zainstaluj Rust (rustup), Microsoft C++ Build Tools oraz wymagane narzędzia multimedialne. W katalogu repozytorium uruchom:

| Polecenie | Działanie |
| --- | --- |
| `Start.bat` | Uruchomienie aplikacji ze źródeł |
| `Build_EXE.bat` | Kompilacja wydania do `dist/Fala.exe` |
| `cargo test --locked --manifest-path rust/Cargo.toml` | Testy silnika |
| `cargo test --locked --manifest-path rust/Cargo.toml --features gui` | Testy z natywnym GUI |

Zależności są przypięte w Cargo.lock. Kompilacje Windows, testy integracyjne i audyt zależności wykonuje GitHub Actions.

[Dokumentacja Rust i CLI](rust/README.md) · [GitHub Actions](https://github.com/3mmajestic/Fala/actions) · [Informacje o v0.3.0](docs/releases/v0.3.0.md)

## Licencja

Kod Fali jest dostępny na licencji [MIT](LICENSE) © 2026 3mmajestic. Licencje komponentów zewnętrznych można przeczytać i skopiować bez internetu w **Ustawienia → O programie → Licencje i autorzy**. Zobacz również [informacje o komponentach](THIRD_PARTY_NOTICES.md).

---

Jeśli Fala Ci się przydaje, możesz zostawić gwiazdkę ⭐ na GitHubie.
