<p align="center">
  <img src="assets/Fala.png" width="128" height="128" alt="Fala logo">
</p>

<h1 align="center">Fala</h1>

<div align="center">

![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4?logo=windows&logoColor=white) ![Rust](https://img.shields.io/badge/Rust-stable-DEA584?logo=rust) ![egui](https://img.shields.io/badge/GUI-egui%20%2F%20eframe-8250DF) ![Kod](https://img.shields.io/badge/Kod-v0.3.0-8250DF) [![MIT](https://img.shields.io/badge/Licencja-MIT-2ea44f)](LICENSE)

**Pobierz film, zapisz muzykę lub wyodrębnij dźwięk z własnego MP4.**

Windows 10 i 11 x64  ·  Polski / [English](README.en.md)

**[Pobierz Falę — wydania Windows](https://github.com/3mmajestic/Fala/releases)** · [Instrukcja i SHA-256](docs/Wydania.md)

</div>

> [!NOTE]
> **Migracja z Pythona do Rust została ukończona.** Kod v0.3.0 korzysta z natywnego egui i licencji MIT. Aktualnie opublikowane pliki znajdziesz w [Releases](https://github.com/3mmajestic/Fala/releases); jeśli v0.3.0 jeszcze tam nie ma, trwa zatwierdzanie wydania. Poprzednie wydanie v0.2.0 pozostaje w historii.

<div align="center">

[Start](#pierwsze-uruchomienie) · [Formaty](#formaty-i-jakość) · [Funkcje](#najważniejsze-funkcje) · [Prywatność](#prywatność-i-dane) · [Zasady korzystania](#zasady-korzystania) · [Pomoc](#pomoc)

</div>

![Fala z przykładowymi wynikami wyszukiwania i dwoma filmami wybranymi do pobrania w MP4 do 1080p](docs/fala.png)

*Zrzut ekranu historycznej wersji v0.2.0.*

Wklej link, wyszukaj nagranie w YouTube lub SoundCloud albo wybierz plik z dysku. Możesz zaznaczyć tylko kilka pozycji z playlisty i zapisać ten sam materiał jako film MP4 oraz osobny plik audio. **Konwersja własnych plików MP4 działa lokalnie.**

## Pierwsze uruchomienie

Poniższe kroki dotyczą Fali v0.3.0 (Rust). Nie wymaga Pythona ani WebView2.

1. Pobierz `Fala.exe` z wydania v0.3.0, gdy jest już dostępne w [Releases](https://github.com/3mmajestic/Fala/releases). Opcjonalnie sprawdź SHA-256.
2. Pobierz samodzielny [yt-dlp.exe](https://github.com/yt-dlp/yt-dlp/releases) oraz [FFmpeg i FFprobe](https://ffmpeg.org/download.html#build-windows) z oficjalnych źródeł. Umieść je obok Fala.exe albo w PATH. Niektóre źródła wymagają również [Deno](https://deno.com/).
3. Uruchom Fala.exe i wybierz język oraz folder zapisu. Licencje komponentów są dostępne offline w Ustawienia → O programie → Licencje i autorzy.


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

Copyright © 2026 3mmajestic. Kod Fali jest udostępniany na warunkach licencji [MIT](LICENSE); komponenty zewnętrzne zachowują własne licencje.

[Prywatność](PRIVACY.md) · [Bezpieczeństwo](SECURITY.md)

## Pomoc

- Brak FFmpeg/FFprobe: sprawdź ich lokalizację i uruchom aplikację ponownie.
- Nieudane pobranie: sprawdź logi kolejki i użyj opcji ponowienia.
- Niedostępna jakość: wybierz ustawienie Najlepsza. Niektóre materiały YouTube wymagają [Deno](https://deno.com/).

## Dla programistów

Kod Fali v0.3.0 wykorzystuje Rust + egui. Zainstaluj Rust (rustup), Microsoft C++ Build Tools oraz osobne narzędzia `yt-dlp.exe`, `ffmpeg.exe` i `ffprobe.exe` (w PATH lub w katalogu projektu). Uruchom `Start.bat` ze źródeł lub `Build_EXE.bat`, aby zbudować EXE w `dist/`. Testy: `cargo test --locked --manifest-path rust/Cargo.toml`.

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

Kod Fali udostępniany jest na licencji [MIT](LICENSE). Komponenty zewnętrzne mają własne licencje, dostępne w ustawieniach wersji Rust (O programie → Licencje i autorzy). Wydanie Rust dostarcza Fala.exe z sumą SHA-256; yt-dlp, FFmpeg i FFprobe należy zainstalować osobno.

## Weryfikacja wydania

38/38 zgłoszonych testów ręcznych na kompilacjach Rust zakończyło się pomyślnie. RC1 przeszedł CI; zależności są przypięte w Cargo.lock. Szczegóły: [informacje o v0.3.0](docs/releases/v0.3.0.md) i [checklista](docs/Release-checklist.md).
