# Wydania Fali na Windows

## Pobieranie i sprawdzanie paczki

W sekcji [Releases](https://github.com/3mmajestic/Fala/releases) wybierz wersję i pobierz `Fala-Windows-x64.zip` oraz `SHA256SUMS.txt` z tego samego wydania. W PowerShellu w folderze z pobranymi plikami uruchom poniższe polecenia.

```powershell
$expected = ((Get-Content .\SHA256SUMS.txt -First 1) -split '\s+')[0]
$actual = (Get-FileHash .\Fala-Windows-x64.zip -Algorithm SHA256).Hash
if ($actual -ne $expected) { throw 'Suma SHA-256 jest inna. Pobierz paczkę ponownie.' }
'Suma SHA-256 jest zgodna.'
```

Po rozpakowaniu otwórz `Start.txt`. Stabilne wydania Python korzystają z osobnej instalacji FFmpeg i FFprobe.

## Budowanie wersji testowej Rust

W [Fala Rust preview](https://github.com/3mmajestic/Fala/actions/workflows/rust-preview.yml) wybierz **Run workflow** i gałąź **migration/rust**. Po zielonej kompilacji pobierz artefakt **Fala-Rust-preview-Windows-x64**. Zawiera `Fala.exe` i `Start.txt`; osobno przygotuj yt-dlp, FFmpeg i FFprobe zgodnie z [instrukcją](Start.txt).

Lokalnie uruchom `Build_EXE.bat`. Wynikiem jest `dist/Fala.exe` i instrukcja Start.txt. Workflow sprawdza testy Rust i buduje wersję GUI dla Windows. Testy ręczne na Windows 10/11 nadal są potrzebne.

## Przygotowanie wydania Rust

Automatyczna publikacja stabilnej wersji Rust nie jest jeszcze skonfigurowana. Przed publikacją zweryfikuj działanie GUI, pobierania i konwersji, skład paczki i licencje zależności, przygotuj ZIP oraz sumę SHA-256 i opis wydania. Nie publikuj kompilacji testowej jako stabilnej wersji bez weryfikacji.
