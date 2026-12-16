<p align="center">
  <img src="assets/Fala.png" width="128" height="128" alt="Fala logo">
</p>

<h1 align="center">Fala</h1>

<div align="center">

![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4?logo=windows&logoColor=white) ![Rust](https://img.shields.io/badge/Rust-stable-DEA584?logo=rust) ![egui](https://img.shields.io/badge/GUI-egui%20%2F%20eframe-8250DF) [![Wersja](https://img.shields.io/badge/Wersja-v0.2.0-8250DF)](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0) [![Rozwój](https://img.shields.io/badge/Rozw%C3%B3j-Migracja%20do%20Rust-DEA584?logo=rust)](https://github.com/3mmajestic/Fala/pull/1)

**Pobierz film, zapisz muzykę lub wyodrębnij dźwięk z własnego MP4.**

Windows 10 i 11 x64  ·  Polski / [English](README.en.md)

**[Pobierz Falę v0.2.0 na Windows](https://github.com/3mmajestic/Fala/releases/download/v0.2.0/Fala-Windows-x64.zip)**  ·  [Co nowego](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0)  ·  [SHA-256](https://github.com/3mmajestic/Fala/releases/download/v0.2.0/SHA256SUMS.txt)

</div>

> [!NOTE]
> **Fala jest obecnie przepisywana z Pythona na Rust.** Prace nad projektem zostały wznowione. Nowa wersja wykorzystuje Rust oraz natywny interfejs egui, a jej rozwój można śledzić w [gałęzi `migration/rust`](https://github.com/3mmajestic/Fala/tree/migration/rust) oraz w [Pull Request #1](https://github.com/3mmajestic/Fala/pull/1). Wersja v0.2.0 pozostaje dostępna do pobrania do czasu wydania nowej, stabilnej wersji.

> [!CAUTION]
> **W starszym wydaniu v0.2.0 występował problem z odtwarzaniem MP4.** Testy autora wersji Rust, w tym odtwarzanie pobranego MP4, zakończyły się pomyślnie. Wersja v0.3.0-rc.1 jest przygotowywana na gałęzi migracji.

<div align="center">

[Start](#pierwsze-uruchomienie) · [Formaty](#formaty-i-jakość) · [Funkcje](#najważniejsze-funkcje) · [Prywatność](#prywatność-i-dane) · [Zasady korzystania](#zasady-korzystania) · [Pomoc](#pomoc)

</div>

![Fala z przykładowymi wynikami wyszukiwania i dwoma filmami wybranymi do pobrania w MP4 do 1080p](docs/fala.png)

*Zrzut ekranu historycznej wersji v0.2.0.*

Wklej link, wyszukaj nagranie w YouTube lub SoundCloud albo wybierz plik z dysku. Możesz zaznaczyć tylko kilka pozycji z playlisty i zapisać ten sam materiał jako film MP4 oraz osobny plik audio. **Konwersja własnych plików MP4 działa lokalnie.**

## Pierwsze uruchomienie

Poniższe kroki dotyczą stabilnej wersji v0.2.0. Wersja Rust nie wymaga WebView2; zobacz [instrukcję testową](rust/README.md).

1. Pobierz [Fala v0.2.0](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0) i wypakuj cały ZIP.
2. Przygotuj [FFmpeg i FFprobe](https://ffmpeg.org/download.html#build-windows) — umieść oba pliki EXE obok Fala.exe lub w PATH.
3. Uruchom Fala.exe, wybierz język i folder zapisu. W razie potrzeby zainstaluj [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

## Kierunek rozwoju

Fala pozostaje lekkim narzędziem do pobierania i konwersji multimediów, bez wbudowanego odtwarzacza. Natywny interfejs inspirowany MOST umożliwia wybór własnego koloru akcentu w ustawieniach, z neutralnym ciemnym tłem i spójną kolorystyką aktywnych elementów.

## Najważniejsze funkcje

- Wyszukiwanie i pobieranie materiałów z YouTube i SoundCloud.
- Wybieranie pozycji z playlist i pobieranie w kolejce.
- Lokalna konwersja własnych plików MP4 na audio.
- Historia, logi, anulowanie i ponawianie nieudanych zadań.

## Formaty i jakość

| Wideo | Audio |
| --- | --- |
| MP4: do 4K, zależnie od źródła | MP3, M4A, AAC, Opus, OGG, FLAC, WAV, ALAC lub oryginał |

Wyższy bitrate ani konwersja bezstratna nie przywracają utraconej jakości.

## Prywatność i dane

**Przejrzysty kod źródłowy.** Kod Fali jest publicznie dostępny bez opłat na GitHubie. Każdy może go samodzielnie przejrzeć i zweryfikować. Projekt jest tworzony z myślą o bezpieczeństwie użytkowników, ale nie przeszedł niezależnego audytu bezpieczeństwa.

**Bez logowania, bez kont, bez telemetrii i bez chmury Fali.** Aplikacja nie wymaga logowania do żadnego konta w ramach obsługiwanych funkcji. Nie wysyła autorowi historii, logów, plików ani statystyk użytkowania.

- Pobrane i przekonwertowane pliki pozostają na Twoim komputerze, w wybranym folderze.
- Ustawienia i historia (do 100 wpisów) są zapisywane lokalnie w `%USERPROFILE%\.fala.json`. Możesz usunąć ten plik po zamknięciu aplikacji, bez usuwania multimediów.
- Logi (do 400 zdarzeń) pozostają w pamięci do rozpoczęcia nowej serii lub zamknięcia aplikacji. Możesz je skopiować samodzielnie.
- Podczas pobierania i konwersji mogą powstawać pliki tymczasowe oraz pamięć podręczna komponentów.
- Konwersja własnych MP4 odbywa się lokalnie, bez przesyłania ich do zewnętrznego serwisu.

Wyszukiwanie i pobieranie wymagają internetu: yt-dlp kontaktuje się z serwisami źródłowymi, które otrzymują zapytania lub adresy zasobów i widzą adres IP. Obowiązują zasady [Google](https://policies.google.com/privacy?hl=pl), [SoundCloud](https://help.soundcloud.com/hc/en-us/articles/115003570428-Privacy-on-SoundCloud) oraz, w starszej wersji v0.2.0, diagnostyki [Microsoft WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy).

Przed udostępnieniem logów lub komunikatów terminala usuń prywatne ścieżki, tytuły i poufne adresy URL.

## Zasady korzystania

Fala to darmowy, niezależny projekt hobbystyczny 3mmajestic, bez nastawienia na zysk, reklam i abonamentów. Kod źródłowy jest publicznie dostępny na GitHubie. Projekt nie gwarantuje pełnego bezpieczeństwa ani stałego wsparcia.

Pobieraj wyłącznie materiały, do których masz odpowiednie uprawnienia. Przestrzegaj prawa i regulaminów [YouTube](https://www.youtube.com/static?template=terms) oraz [SoundCloud](https://soundcloud.com/terms-of-use). Nie obchodź zabezpieczeń ani ograniczeń dostępu. Fala nie jest powiązana z tymi serwisami.

[Komponenty zewnętrzne](THIRD_PARTY_NOTICES.md)

Copyright © 2026 3mmajestic (własny kod i materiały). Publiczny wgląd nie oznacza ogólnej zgody na redystrybucję.

[Prywatność](PRIVACY.md) · [Bezpieczeństwo](SECURITY.md)

## Pomoc

- Brak FFmpeg/FFprobe: sprawdź ich lokalizację i uruchom aplikację ponownie.
- Nieudane pobranie: sprawdź logi kolejki i użyj opcji ponowienia.
- Niedostępna jakość: wybierz ustawienie Najlepsza. Niektóre materiały YouTube wymagają [Deno](https://deno.com/).

## Dla programistów

Ta gałąź zawiera wersję rozwojową Rust + egui (v0.3.0-alpha.2). Zainstaluj Rust (rustup), Microsoft C++ Build Tools oraz osobne narzędzia `yt-dlp.exe`, `ffmpeg.exe` i `ffprobe.exe` (w PATH lub w katalogu projektu). Uruchom `Start.bat` ze źródeł lub `Build_EXE.bat`, aby zbudować EXE w `dist/`. Testy: `cargo test --manifest-path rust/Cargo.toml`.

[Szczegóły migracji i CLI](rust/README.md) · [Kompilacje testowe Rust](https://github.com/3mmajestic/Fala/actions/workflows/rust-preview.yml)

[Instrukcja wydań i weryfikacji SHA-256](docs/Wydania.md)

## Wiadomość od autora

Fala powstała z pasji do programowania i chęci stworzenia czegoś użytecznego dla innych. Projekt nie jest nastawiony na zysk. Jeśli aplikacja Ci się spodobała, możesz zostawić gwiazdkę ⭐ na [GitHubie](https://github.com/3mmajestic/Fala). To drobny gest, który motywuje mnie do tworzenia kolejnych projektów.

Dziękuję za zainteresowanie!

— 3mmajestic

**Poznaj także MOST! 🧡**

MOST to rozwijana aplikacja do szyfrowanego przesyłania plików w sieci lokalnej.

**[Odwiedź stronę MOST](https://3mmajestic.github.io/MOST-Website/)** · [Wypróbuj interaktywne demo](https://3mmajestic.github.io/MOST-Website/demo/)

## Licencja

Kod Fali udostępniany jest na licencji [MIT](LICENSE). Komponenty zewnętrzne mają własne licencje, dostępne w ustawieniach wersji Rust (O programie → Licencje i autorzy). Wydanie testowe dostarcza Fala.exe z sumą SHA-256; yt-dlp, FFmpeg i FFprobe należy zainstalować osobno.

## Kandydat do wydania

Fala v0.3.0-rc.1 jest przygotowywana w `migration/rust`. Autor zaliczył 38/38 zgłoszonych testów na wcześniejszych kompilacjach Rust. Finalne CI i przegląd licencji pozostają wymagane. Wersja nie jest jeszcze opublikowana.
