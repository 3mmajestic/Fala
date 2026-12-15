# Fala v0.2.0 · Komponenty zewnętrzne / Third-party notices

[Polski](README.md) · [English](README.en.md) · [Windows x64](https://github.com/3mmajestic/Fala/releases/tag/v0.2.0) · [GitHub Actions](https://github.com/3mmajestic/Fala/actions/runs/49590264500)

## Polski

Poniższe wersje pochodzą z kompilacji dla Windows x64. Własna instalacja z [requirements.txt](requirements.txt) może pobrać inne wersje. Nazwy i znaki należą do ich właścicieli.

Każdy komponent ma własne warunki licencji. Wykaz pomaga odnaleźć teksty licencji i źródła. Przed przekazaniem programu dalej sprawdź skład konkretnej paczki, w tym zależności pośrednie. Uwzględnij wymagane informacje o autorach, pełne licencje i obowiązki udostępnienia odpowiedniego kodu źródłowego, zwłaszcza w związku z Mutagen (GPL). Ten wykaz nie nadaje licencji na kod Fali ani na pobierane materiały.

## English

The versions below come from the Windows x64 build. Installing from [requirements.txt](requirements.txt) may resolve different versions. Names and trademarks belong to their respective owners.

Each component has its own license. This index points to license texts and source projects. Before redistributing a build, check its actual contents, including transitive dependencies. Account for required copyright notices, full license texts and any corresponding source obligations, particularly for Mutagen (GPL). This index grants no license to Fala’s own code or to downloaded media.

## Aplikacja i narzędzia / Application and build tools

| Komponent / Component | Zastosowanie / Purpose | Licencje / Licenses |
| --- | --- | --- |
| [CPython 3.12.10](https://github.com/python/cpython/tree/v3.12.10) | Środowisko Pythona / Python runtime | [PSF i pozostałe licencje / PSF and other licenses](https://docs.python.org/3.12/license.html) |
| [yt-dlp 2026.12.12](https://github.com/yt-dlp/yt-dlp) | Wyszukiwanie i pobieranie / Search and downloads | [Unlicense · PyPI](https://github.com/yt-dlp/yt-dlp#licensing) |
| [yt-dlp-ejs 0.9.0](https://github.com/yt-dlp/ejs) | Obsługa JavaScript / JavaScript support | [Unlicense, MIT, ISC](https://github.com/yt-dlp/yt-dlp#dependencies) |
| [Mutagen 1.48.1](https://github.com/quodlibet/mutagen) | Metadane audio / Audio metadata | [GPL-2.0-or-later](https://pypi.org/project/mutagen/) · [GPL v2](https://www.gnu.org/licenses/old-licenses/gpl-2.0.html) |
| [pywebview 6.2.1](https://github.com/r0x0r/pywebview) | Okno aplikacji / Desktop window | [BSD 3-Clause](https://github.com/r0x0r/pywebview/blob/master/LICENSE) · Copyright (c) 2014–2017, Roman Sirokov |
| [PyInstaller 6.22.3](https://github.com/pyinstaller/pyinstaller) | Tworzenie EXE / Executable packaging | [GPL z wyjątkiem i Apache 2.0 / GPL with exception and Apache 2.0](https://pyinstaller.org/en/stable/license.html) |

<details>
<summary>Pozostałe pakiety zainstalowane podczas kompilacji / Other packages installed during the build</summary>

Wykaz instalacji na maszynie budującej. Część pakietów służy wyłącznie do budowania i testów.

This is an inventory of packages installed on the build runner. Some are used only for building and testing.

**Zależności aplikacji / Application dependencies**

[bottle 0.13.5](https://pypi.org/project/bottle/0.13.5/) · [brotli 1.2.1](https://pypi.org/project/brotli/1.2.1/) · [certifi 2026.11.20](https://pypi.org/project/certifi/2026.11.20/) · [cffi 2.1.1](https://pypi.org/project/cffi/2.1.1/) · [charset_normalizer 3.5.3](https://pypi.org/project/charset_normalizer/3.5.3/) · [clr_loader 0.3.1](https://pypi.org/project/clr_loader/0.3.1/) · [idna 3.22](https://pypi.org/project/idna/3.22/) · [proxy_tools 0.1.0](https://pypi.org/project/proxy_tools/0.1.0/) · [pycparser 3.12](https://pypi.org/project/pycparser/3.12/) · [pycryptodomex 3.24.2](https://pypi.org/project/pycryptodomex/3.24.2/) · [pythonnet 3.2.1](https://pypi.org/project/pythonnet/3.2.1/) · [requests 2.34.2](https://pypi.org/project/requests/2.34.2/) · [typing_extensions 4.16.0](https://pypi.org/project/typing_extensions/4.16.0/) · [urllib3 2.8.1](https://pypi.org/project/urllib3/2.8.1/) · [websockets 17.4](https://pypi.org/project/websockets/17.4/) · [yt-dlp-ejs 0.9.0](https://pypi.org/project/yt-dlp-ejs/0.9.0/)

**Budowanie i testy / Build and tests**

[altgraph 0.17.5](https://pypi.org/project/altgraph/0.17.5/) · [packaging 26.4](https://pypi.org/project/packaging/26.4/) · [pefile 2024.8.26](https://pypi.org/project/pefile/2024.8.26/) · [pyinstaller-hooks-contrib 2026.11](https://pypi.org/project/pyinstaller-hooks-contrib/2026.11/) · [pywin32-ctypes 0.2.3](https://pypi.org/project/pywin32-ctypes/0.2.3/) · [setuptools 84.2.1](https://pypi.org/project/setuptools/84.2.1/)

</details>

## Instalowane osobno / Installed separately

Paczka `Fala-Windows-x64.zip` zawiera `Fala.exe` i `Start.txt`. Poniższe narzędzia mają odrębne warunki korzystania.

The Windows ZIP contains `Fala.exe` and `Start.txt`. The following tools are supplied separately under their own terms.

- [FFmpeg i FFprobe / FFmpeg and FFprobe](https://ffmpeg.org/legal.html) — konwersja i analiza plików / media conversion and inspection. Licencja zależy od kompilacji / license depends on the build.
- [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) — wyświetlanie interfejsu / interface rendering.
- [Deno](https://github.com/denoland/deno/blob/main/LICENSE.md) — opcjonalna obsługa JavaScript / optional JavaScript runtime.
