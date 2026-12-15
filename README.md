<p align="center">
  <img src="assets/Fala.png" width="128" height="128" alt="Fala logo">
</p>

<h1 align="center">Fala</h1>

<div align="center">

![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4?logo=windows&logoColor=white) ![Python](https://img.shields.io/badge/Python-3.12-3776AB?logo=python&logoColor=white) [![Wersja](https://img.shields.io/badge/Wersja-v0.2.0-8250DF)](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0) ![Rozwój](https://img.shields.io/badge/Rozw%C3%B3j-Wstrzymany-BF8700)

**Pobierz film, zapisz muzykę lub wyodrębnij dźwięk z własnego MP4.**

*Ciekawostka: dźwięk rozchodzi się w postaci fal. Nazwa Fala nawiązuje do świata muzyki i dźwięku, a jej logo przypomina przebieg sygnału audio.*

Windows 10 i 11 x64  ·  Polski / [English](README.en.md)

**[Pobierz Falę v0.2.0 na Windows](https://github.com/3mmajestic/Fala/releases/download/v0.2.0/Fala-Windows-x64.zip)**  ·  [Co nowego](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0)  ·  [SHA-256](https://github.com/3mmajestic/Fala/releases/download/v0.2.0/SHA256SUMS.txt)

</div>

> [!NOTE]
> **Prace nad Falą są tymczasowo wstrzymane.** Termin wznowienia pozostaje otwarty. Wersja v0.2.0 jest dostępna do pobrania. Zmiany w serwisach zewnętrznych mogą z czasem wpłynąć na wyszukiwanie i pobieranie.

> [!CAUTION]
> **Występuje błąd z którym developer zapoznał się.** Po pobraniu pliku .mp4 film nie wyświetla się i odtwarzacz się crashuje. Zostanie to naprawione kiedy prace nad projektem zostaną wznowione.

> [!TIP]
> **Poznaj także MOST! 🧡**
> Podczas przerwy w rozwoju Fali pracuję nad MOST-em — aplikacją do bezpośredniego, szyfrowanego przesyłania plików w sieci lokalnej, docelowo darmową i open source, bez chmury, reklam i obowiązkowych kont. Projekt jest w fazie rozwoju.
> **[Odwiedź stronę MOST](https://3mmajestic.github.io/MOST-Website/)** · [Wypróbuj interaktywne demo](https://3mmajestic.github.io/MOST-Website/demo/)

<div align="center">

[Start](#pierwsze-uruchomienie) · [Formaty](#formaty-i-jakość) · [Funkcje](#najważniejsze-funkcje) · [Prywatność](#prywatność-i-dane) · [Zasady korzystania](#zasady-korzystania) · [Pomoc](#pomoc)

</div>

![Fala z przykładowymi wynikami wyszukiwania i dwoma filmami wybranymi do pobrania w MP4 do 1080p](docs/fala.png)

Wklej link, wyszukaj nagranie w YouTube lub SoundCloud albo wybierz plik z dysku. Możesz zaznaczyć tylko kilka pozycji z playlisty i zapisać ten sam materiał jako film MP4 oraz osobny plik audio. **Konwersja własnych plików MP4 działa lokalnie.**

## Pierwsze uruchomienie

1. Pobierz [Fala v0.2.0](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0) i wypakuj cały ZIP.
2. Przygotuj [FFmpeg i FFprobe](https://ffmpeg.org/download.html#build-windows) — umieść oba pliki EXE obok Fala.exe lub w PATH.
3. Uruchom Fala.exe, wybierz język i folder zapisu. W razie potrzeby zainstaluj [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).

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

Wyszukiwanie i pobieranie wymagają internetu: yt-dlp kontaktuje się z serwisami źródłowymi, które otrzymują zapytania lub adresy zasobów i widzą adres IP. Obowiązują zasady [Google](https://policies.google.com/privacy?hl=pl), [SoundCloud](https://help.soundcloud.com/hc/en-us/articles/115003570428-Privacy-on-SoundCloud) oraz diagnostyki [Microsoft WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy).

Przed udostępnieniem logów lub komunikatów terminala usuń prywatne ścieżki, tytuły i poufne adresy URL.

## Zasady korzystania

Fala to darmowy, niezależny projekt hobbystyczny 3mmajestic, bez nastawienia na zysk, reklam i abonamentów. Kod źródłowy jest publicznie dostępny na GitHubie na warunkach obowiązujących licencji. Projekt nie gwarantuje pełnego bezpieczeństwa ani stałego wsparcia.

Pobieraj wyłącznie materiały, do których masz odpowiednie uprawnienia. Przestrzegaj prawa i regulaminów [YouTube](https://www.youtube.com/static?template=terms) oraz [SoundCloud](https://soundcloud.com/terms-of-use). Nie obchodź zabezpieczeń ani ograniczeń dostępu. Fala nie jest powiązana z tymi serwisami.

[Komponenty zewnętrzne i licencje](THIRD_PARTY_NOTICES.md)

**Status licencji:** kod jest publiczny do wglądu, ale nie wybrano jeszcze licencji open source dla Fali. Zewnętrzne komponenty zachowują własne licencje.

Copyright © 2026 3mmajestic (własny kod i materiały). Publiczny wgląd nie oznacza ogólnej zgody na redystrybucję. Zgodność wydania EXE z licencjami zależności, szczególnie Mutagen (GPL), wymaga weryfikacji przed dalszą dystrybucją.

[Prywatność](PRIVACY.md) · [Bezpieczeństwo](SECURITY.md)

## Pomoc

- Brak FFmpeg/FFprobe: sprawdź ich lokalizację i uruchom aplikację ponownie.
- Nieudane pobranie: sprawdź logi kolejki i użyj opcji ponowienia.
- Niedostępna jakość: wybierz ustawienie Najlepsza. Niektóre materiały YouTube wymagają [Deno](https://deno.com/).

## Dla programistów

Python 3.12, yt-dlp, FFmpeg i pywebview. Uruchom `Start.bat` ze źródeł lub `Build_EXE.bat`, aby zbudować EXE. Testy: `python -m unittest discover -s tests -v` w środowisku projektu.

[Instrukcja wydań i weryfikacji SHA-256](docs/Wydania.md)

## Wiadomość od autora

Fala powstała z pasji do programowania i chęci stworzenia czegoś użytecznego dla innych. Projekt nie jest nastawiony na zysk. Jeśli aplikacja Ci się spodobała, możesz zostawić gwiazdkę ⭐ na [GitHubie](https://github.com/3mmajestic/Fala). To drobny gest, który motywuje mnie do tworzenia kolejnych projektów.

Dziękuję za zainteresowanie!

— 3mmajestic
