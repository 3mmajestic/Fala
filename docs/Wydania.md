# Wydania Fali na Windows

## Fala v0.3.0 (Rust)

W [Releases](https://github.com/3mmajestic/Fala/releases) wybierz opublikowane wydanie. Fala v0.3.0 jest dystrybuowana jako pojedynczy `Fala.exe` (Windows x64) i opcjonalny `SHA256SUMS.txt`. Nie trzeba rozpakowywać dodatkowych folderów licencyjnych. Pobierz osobno yt-dlp, FFmpeg i FFprobe z oficjalnych źródeł według [instrukcji](Start.txt).

W PowerShellu, w folderze z pobranymi plikami:

```powershell
$expected = ((Get-Content .\SHA256SUMS.txt -First 1) -split '\s+')[0]
$actual = (Get-FileHash .\Fala.exe -Algorithm SHA256).Hash
if ($actual -ne $expected) { throw 'Suma SHA-256 jest inna. Pobierz plik ponownie.' }
'Suma SHA-256 jest zgodna.'
```

Licencje i autorzy: Ustawienia → O programie → Licencje i autorzy. Suma SHA-256 sprawdza integralność, nie zastępuje podpisu cyfrowego. EXE nie ma podpisu Authenticode.

## Kompilacja ze źródeł

`Build_EXE.bat` tworzy `dist/Fala.exe` na podstawie przypiętego Cargo.lock i osadza teksty licencji. Workflow [Fala Rust build and release](https://github.com/3mmajestic/Fala/actions/workflows/rust-preview.yml) udostępnia artefakt **Fala-Rust-preview-Windows-x64** (EXE i suma), **Fala-License-review** (materiały kontrolne) oraz raport RustSec.

## Publikacja

Po pozytywnym CI dla v0.3.0 na main uruchom ręcznie workflow z parametrem `v0.3.0` na main, aby przygotować szkic wydania. Dla kolejnych wersji użyj parametru zgodnego z Cargo.toml. Stabilne szkice są dopuszczalne tylko z main; prerelease także z migration/rust. Istniejące wydania i tagi nie są nadpisywane.

Przed kliknięciem Publish release sprawdź [checklistę](Release-checklist.md), wersję EXE, licencje, SHA-256 i krótki test uruchomienia/pobrania na Windows. Szkic nie jest publicznym wydaniem.

## Starsze wersje

v0.2.0 i wcześniejsze wydania pozostają w historii. Starszy ZIP ma własną sumę SHA-256 dotyczącą ZIP, a nie Fala.exe. Postępuj według instrukcji z danego wydania.
