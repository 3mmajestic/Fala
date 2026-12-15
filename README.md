<div align="center">

# Fala

**Pobieraj filmy i muzykę. Wyciągaj dźwięk z własnych nagrań.**

Windows x64  ·  Polski / [English](README.en.md)  ·  Python 3.12

[Uruchomienie](#uruchomienie)  ·  [Formaty](#formaty)  ·  [Terminal](#terminal)  ·  [Tworzenie wydań](docs/Wydania.md)

![Fala z przykładowymi wynikami wyszukiwania i dwoma filmami wybranymi do pobrania](docs/fala.png)

</div>

## Uruchomienie

**Wersja EXE** — jeśli w sekcji Releases jest dostępne wydanie, pobierz `Fala-Windows-x64.zip` i rozpakuj pliki. Wykonaj krok 3 poniżej, umieszczając narzędzia obok `Fala.exe`, lub użyj instalacji FFmpeg i FFprobe dostępnej w PATH. Zainstaluj WebView2, jeśli go brakuje, i uruchom aplikację.

**Uruchomienie z kodu źródłowego**

1. Pobierz projekt przez **Code → Download ZIP** i rozpakuj archiwum.
2. Zainstaluj [Python 3.12](https://www.python.org/downloads/windows/) i zaznacz opcję dodania Pythona do PATH. Do wyświetlania okna potrzebujesz [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).
3. Pobierz [FFmpeg dla Windows](https://ffmpeg.org/download.html#build-windows). Skopiuj z katalogu `bin` pliki `ffmpeg.exe` i `ffprobe.exe` obok `Start.bat`.
4. Kliknij dwukrotnie `Start.bat`. Pierwszy start wymaga internetu i tworzy środowisko `.venv`. Pozostaw konsolę otwartą podczas pracy.

Przy każdym uruchomieniu okna wybierz **Polski** lub **English**. Kliknij globus w nagłówku, żeby zmienić język w trakcie pracy. Zaznaczenie, format i jakość zostaną zachowane.

Niektóre materiały YouTube mogą wymagać [Deno](https://deno.com/) w PATH.

## Formaty

| Cel | Wybór w aplikacji | Dostępne opcje |
| --- | --- | --- |
| Film z linku | Wideo | MP4 do 480p, 720p, 1080p, 1440p, 4K lub najlepsza dostępna jakość |
| Muzyka z linku | Audio | Oryginał, MP3, M4A, AAC, Opus, OGG, FLAC, WAV, ALAC |
| Dźwięk z dysku | Wybierz MP4 | Osiem formatów audio, także dla kilku plików jednocześnie |

## Jak korzystać

- Wpisz frazę dla YouTube lub SoundCloud albo wklej link. Domyślnie zaznaczony jest pierwszy wynik. Widok playlisty obejmuje do 200 pozycji.
- Wybierz **Wideo** i ustaw maksymalną rozdzielczość MP4. Dostępna jakość zależy od źródła.
- Użyj **Wybierz MP4**, aby zapisać audio z lokalnych filmów jako MP3, M4A, AAC, Opus, OGG, FLAC, WAV lub ALAC.
- Nazwa pobranego pliku zawiera format i wybraną jakość. Możesz zachować film i jego wersję audio w tym samym folderze.
- W **Kolejce** sprawdzisz postęp. **Historia** przechowuje do 100 ostatnich zapisów. Aplikacja zapisuje historię i folder docelowy lokalnie w `%USERPROFILE%\.fala.json`.

## Terminal

Po pierwszym uruchomieniu otwórz PowerShell w katalogu projektu.

```powershell
.\.venv\Scripts\python.exe music_dl.py --help
.\.venv\Scripts\python.exe music_dl.py "LINK" -f mp4 --height 1080
```

## Budowanie na Windows

Uruchom `Build_EXE.bat`. Skrypt utworzy `dist/Fala.exe` i skopiuje lokalne narzędzia FFmpeg i FFprobe, jeśli leżą obok skryptu. GitHub Actions pakuje samą aplikację z instrukcją instalacji zależności.

[Budowanie w GitHub Actions i publikacja wersji](docs/Wydania.md)

Test zapisu MP4 i MP3 z tego samego źródła wymaga FFmpeg i FFprobe.

```powershell
.\.venv\Scripts\python.exe -m unittest discover -s tests -v
```

## Technologie

[pywebview](https://pywebview.flowrl.com/) wyświetla interfejs, [yt-dlp](https://github.com/yt-dlp/yt-dlp) obsługuje źródła, a [FFmpeg](https://ffmpeg.org/) przetwarza multimedia.
