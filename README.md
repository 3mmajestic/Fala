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

[Start](#pierwsze-uruchomienie) · [Formaty](#formaty-i-jakość) · [Logi i ponawianie](#kolejka-i-logi) · [Prywatność](#prywatność-i-dane) · [Zasady korzystania](#zasady-korzystania) · [Pomoc](#pomoc)

</div>

![Fala z przykładowymi wynikami wyszukiwania i dwoma filmami wybranymi do pobrania w MP4 do 1080p](docs/fala.png)

Wklej link, wyszukaj nagranie w YouTube lub SoundCloud albo wybierz plik z dysku. Możesz zaznaczyć tylko kilka pozycji z playlisty i zapisać ten sam materiał jako film MP4 oraz osobny plik audio. **Konwersja własnych plików MP4 działa lokalnie.**

## Pierwsze uruchomienie

1. Pobierz **[Fala-Windows-x64.zip](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0)** z sekcji **Releases → Assets** i rozpakuj cały ZIP. W środku znajdziesz `Fala.exe` i dwujęzyczną instrukcję `Start.txt`. Wersja EXE zawiera Pythona.
2. Przygotuj **FFmpeg i FFprobe**. Jeśli oba narzędzia są dostępne w `PATH`, przejdź do kroku 3. W innym przypadku pobierz [pakiet FFmpeg dla Windows](https://ffmpeg.org/download.html#build-windows), rozpakuj go i skopiuj z katalogu `bin` pliki `ffmpeg.exe` oraz `ffprobe.exe` do folderu z `Fala.exe`.
3. Uruchom `Fala.exe` i wybierz **Polski** lub **English**. Okno wymaga [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Zainstaluj go, jeśli brakuje go w systemie.
4. W panelu po prawej kliknij **Zmień**, aby ustawić folder zapisu. Domyślna lokalizacja to `%USERPROFILE%\Music\MusicDownloader`.

Przy każdym starcie Fala pyta o język. Przycisk z globusem pozwala zmienić go także w trakcie pracy. Zaznaczone pozycje, format i jakość pozostaną wybrane.

<details>
<summary><strong>Aktualizacja z v0.1.0 i sprawdzenie pliku ZIP</strong></summary>

Zamknij Falę i zastąp `Fala.exe` w dotychczasowym folderze. Zachowaj `ffmpeg.exe` i `ffprobe.exe`. Historia i wybrany folder zapisu pozostaną dostępne.

Przed rozpakowaniem możesz sprawdzić [sumę SHA-256](docs/Wydania.md#pobieranie-i-sprawdzanie-paczki). Porównaj wynik z plikiem `SHA256SUMS.txt` z tego samego wydania. Jeśli wartości się różnią, pobierz ZIP ponownie przed uruchomieniem programu.

</details>

## Trzy sposoby użycia

### Pobieranie filmu lub playlisty

Wklej link do pola wyszukiwania i naciśnij **Enter**. Fala pokazuje do 200 pozycji z playlisty. Początkowo zaznacza pierwszą. Wybierz nagrania lub kliknij **Zaznacz wszystko**, przełącz na **Wideo** i ustaw jakość. Przycisk **Pobierz** pokazuje liczbę wybranych pozycji.

### Wyszukiwanie muzyki

Wybierz **YouTube** lub **SoundCloud**, wpisz nazwę wykonawcy i tytuł, a potem kliknij **Szukaj**. Porównaj autorów i czas trwania na liście maksymalnie 15 wyników. Zaznacz utwory i wybierz **Audio**. Dla obsługiwanych formatów możesz włączyć **Tagi i okładka**. Dostępność metadanych zależy od źródła.

### Dźwięk z nagrania na dysku

Kliknij **Wybierz MP4** i wskaż jeden film lub kilka plików. Wybierz format dźwięku i kliknij **Konwertuj**. Fala odczyta pierwszą ścieżkę audio każdego filmu. Jeśli nazwa wynikowa jest zajęta, dopisze numer, na przykład `Koncert (2).mp3`. Konwersja odbywa się lokalnie.

## Formaty i jakość

| Cel | Ustawienie | Co otrzymasz |
| --- | --- | --- |
| Film | Wideo → MP4 | Najlepszy dostępny wariant lub limit 480p, 720p, 1080p, 1440p albo 4K |
| Dźwięk w jakości źródła | Audio → Oryginał | Najlepsza dostępna ścieżka audio z linku |
| Muzyka do odtwarzacza | MP3, M4A, AAC | 96, 128, 192, 256 lub 320 kb/s. MP3 obsługuje też VBR V0 |
| Małe pliki | Opus, OGG Vorbis | 96 lub 128 kb/s |
| Dalsza obróbka | FLAC, WAV, ALAC | Zapis bezstratny. ALAC trafia do kontenera M4A |

**„Do 1080p” wyznacza górny limit.** Jeśli źródło oferuje najwyżej 720p, Fala zapisze najwyżej 720p. Konwersja stratnego nagrania do FLAC lub zwiększenie bitrate nie przywróci utraconych szczegółów.

## Kolejka i logi

**Kolejka** pokazuje bieżącą lub ostatnią serię. Po kliknięciu **Anuluj** Fala zatrzyma pozostałe zadania. Trwający etap FFmpeg może się jeszcze zakończyć.

Jeśli z dziesięciu pobrań nie udały się dwa, możesz ponowić tylko te dwa.

1. Wybierz **Kolejka → Logi**. Wyłącz **Przewijaj automatycznie**, żeby zatrzymać widok na konkretnej godzinie.
2. Ustaw filtr **Błędy** lub **Ostrzeżenia**. **Kopiuj logi** przenosi do schowka tylko widoczne wpisy.
3. Po zakończeniu serii usuń przyczynę błędu i kliknij **Ponów nieudane**. Fala zachowa format, jakość i folder. Poprzednie próby pozostaną w dzienniku.

**Historia** pozwala przejść do zapisanego pliku przez ikonę folderu. Nazwa pobrania zawiera identyfikator źródła i ustawienia. Wersje `[mp4-1080p].mp4` i `[mp3-320k].mp3` mogą leżeć obok siebie. Powtórzenie tych samych ustawień może wykorzystać wcześniejszy plik.

## Prywatność i dane

**Fala nie zbiera telemetrii ani statystyk korzystania z programu.** Aplikacja nie wysyła autorowi danych osobowych, wyszukiwanych fraz, historii pobrań, logów, raportów o awariach ani informacji o tym, jak korzystasz z programu. Nie wymaga konta w Fali.

Program zapisuje ustawienia i historię lokalnie. Funkcje internetowe łączą się z wybranymi serwisami. Używany do wyświetlania okna składnik [Microsoft WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy) prowadzi własną diagnostykę zgodnie z zasadami Microsoftu i ustawieniami systemu Windows.

**Przed udostępnieniem informacji o błędzie** sprawdź też treść z terminala. Komunikat błędu może zawierać pełny link z tymczasowym kluczem dostępu, a ścieżka do pliku może ujawnić nazwę użytkownika Windows. Zachowaj plik `.fala.json` dla siebie.

| Funkcja | Co dzieje się z danymi |
| --- | --- |
| Wybierz MP4 | FFmpeg przetwarza film na komputerze. Fala nie wysyła wybranego nagrania do serwisu konwersji. |
| Wyszukiwanie i pobieranie | yt-dlp łączy się z serwisem źródłowym i serwerami multimediów. Otrzymują one odpowiednie zapytania lub adresy zasobów i widzą adres IP połączenia. Obowiązują ich zasady prywatności, m.in. [Google](https://policies.google.com/privacy?hl=pl) i [SoundCloud](https://help.soundcloud.com/hc/en-us/articles/115003570428-Privacy-on-SoundCloud). |
| Historia i ustawienia | Plik `%USERPROFILE%\.fala.json` zawiera folder docelowy i maksymalnie 100 wpisów historii z tytułami, ścieżkami i formatami. Aby je wyczyścić, zamknij Falę i usuń ten plik. Multimedia pozostaną na dysku. |
| Dziennik zadań | Fala przechowuje w pamięci 400 ostatnich zdarzeń do rozpoczęcia nowej serii lub zamknięcia aplikacji. Kopia w schowku systemowym może pozostać dłużej. |

> [!TIP]
> Przed udostępnieniem logów usuń z kopii prywatne tytuły, ścieżki z nazwą użytkownika, adresy i inne poufne fragmenty. Do zgłoszenia błędu zwykle wystarczy jeden wpis oraz wersja Fali.

## Zasady korzystania

Fala to niezależny, niekomercyjny projekt hobbystyczny 3mmajestic, tworzony z pasji do technologii i chęci nauki, bez nastawienia na zarabianie. Aplikacja jest udostępniana bezpłatnie, bez reklam, abonamentów i obowiązkowych kont w Fali. Kod źródłowy jest dostępny w tym repozytorium; zasady jego wykorzystania wynikają z obowiązujących licencji. Prywatność i bezpieczeństwo są priorytetami, jednak aplikacja nie daje gwarancji całkowitego bezpieczeństwa. Prace odbywają się w wolnym czasie, bez sztywnych terminów i gwarantowanego wsparcia.

Korzystaj z własnych materiałów lub takich, do których masz odpowiednie uprawnienia. Sprawdź, czy sposób pobierania jest dozwolony przez prawo i regulamin źródła, w tym [YouTube](https://www.youtube.com/static?template=terms) lub [SoundCloud](https://soundcloud.com/terms-of-use). Nie obchodź zabezpieczeń ani ograniczeń dostępu. Przed publikacją lub udostępnieniem nagrania, muzyki czy okładki sprawdź odrębnie prawa do takiego wykorzystania.

Fala jest niezależnym projektem. YouTube i SoundCloud nie są jego wydawcami ani partnerami. Właściciele serwisów mogą zmienić dostępność materiałów i obsługiwane formaty.

[Komponenty zewnętrzne, wersje i licencje](THIRD_PARTY_NOTICES.md)

## Pomoc

| Objaw | Co sprawdzić |
| --- | --- |
| Brak FFmpeg lub FFprobe | Sprawdź, czy oba pliki EXE znajdują się obok `Fala.exe` lub w `PATH`. Uruchom Falę ponownie. |
| Przycisk pobierania jest nieaktywny | Zaznacz co najmniej jedną pozycję, sprawdź komunikat o FFmpeg i poczekaj na zakończenie bieżącej serii. |
| Wybrany wariant jest niedostępny | Spróbuj ustawienia **Najlepsza**. Dostępne ścieżki i kodeki zależą od serwisu. |
| Problem z materiałem YouTube | Sprawdź najnowsze wydanie Fali. Niektóre materiały wymagają [Deno](https://deno.com/) w `PATH`. |
| Film nie zawiera ścieżki audio | Otwórz plik w odtwarzaczu i sprawdź, czy zawiera dźwięk. |
| Historia wskazuje brakujący plik | Sprawdź, czy plik został przeniesiony, przemianowany lub usunięty. |

## Dla programistów

Python obsługuje kolejkę w osobnym wątku i korzysta bezpośrednio z yt-dlp. FFmpeg wykonuje konwersję, a pywebview wyświetla lokalny interfejs HTML. Przy analizie wydajności warto osobno zmierzyć start EXE, czas odpowiedzi serwisu oraz czas kodowania.

<details>
<summary><strong>Uruchomienie ze źródeł i terminal</strong></summary>

Pobierz kod przez **Code → Download ZIP** lub sklonuj repozytorium. Zainstaluj [Pythona 3.12](https://www.python.org/downloads/windows/) z opcją dodania do PATH. Przygotuj WebView2 i narzędzia FFmpeg jak wyżej, umieszczając pliki EXE obok `Start.bat`. Pierwszy start skryptu pobiera zależności do `.venv`. Pozostaw okno konsoli otwarte.

Po pierwszym uruchomieniu otwórz PowerShell w katalogu projektu. W przykładach zastąp `URL` własnym linkiem.

```powershell
.\.venv\Scripts\python.exe music_dl.py --help
.\.venv\Scripts\python.exe music_dl.py "URL" -f mp4 --height 1080
.\.venv\Scripts\python.exe music_dl.py "URL" -f mp3 -q 192 --no-tags
.\.venv\Scripts\python.exe music_dl.py "URL" --playlist -f flac -o ".\Album"
```

Bez argumentów otwiera się okno. W terminalu fraza wyszukuje pierwszy wynik YouTube. Opcja `--playlist` dotyczy całej playlisty. Kod wyjścia 1 sygnalizuje nieudane pobranie co najmniej jednego z przekazanych celów.

</details>

<details>
<summary><strong>Budowanie, testy i struktura projektu</strong></summary>

`Build_EXE.bat` tworzy `dist\Fala.exe` i kopiuje lokalne FFmpeg i FFprobe, jeśli leżą obok skryptu. Testy sprawdzają ponawianie nieudanych zadań oraz zapis MP3 bez nadpisywania MP4. Test multimediów wymaga FFmpeg i FFprobe. Korzysta z tymczasowego lokalnego serwera HTTP. Drugie polecenie uruchom po zbudowaniu EXE na Windows, aby porównać osadzoną ikonę z oryginałem.

```powershell
.\.venv\Scripts\python.exe -m unittest discover -s tests -v
.\.venv\Scripts\python.exe tests\check_icon.py
```

| Plik | Rola |
| --- | --- |
| [music_dl.py](music_dl.py) | Wyszukiwanie, pobieranie przez yt-dlp, przetwarzanie FFmpeg i CLI |
| [desktop.py](desktop.py) | Kolejka, lokalna konwersja, historia i komunikacja z pywebview |
| [index.html](index.html) | Widoki, interakcje i polskie oraz angielskie teksty interfejsu |
| [windows.yml](.github/workflows/windows.yml) | Test, kompilacja Windows, sprawdzenie startu EXE i pakowanie |

[Instrukcja tworzenia wydań i sprawdzania SHA-256](docs/Wydania.md)

</details>

## Wiadomość od autora

Fala powstała z pasji do programowania i chęci stworzenia czegoś użytecznego dla innych. Projekt nie jest nastawiony na zysk. Jeśli aplikacja Ci się spodobała, możesz zostawić gwiazdkę ⭐ na [GitHubie](https://github.com/3mmajestic/Fala). To drobny gest, który motywuje mnie do tworzenia kolejnych projektów.

Dziękuję za zainteresowanie!

— 3mmajestic
