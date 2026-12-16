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

Uruchom [Fala Rust preview](https://github.com/3mmajestic/Fala/actions/workflows/rust-preview.yml) na gałęzi **migration/rust**. Po zielonej kompilacji pobierz artefakt **Fala-Rust-preview-Windows-x64**, zawierający ZIP oraz SHA256SUMS.txt. Rozpakuj ZIP i przygotuj osobno yt-dlp, FFmpeg i FFprobe zgodnie z Start.txt.

Lokalnie uruchom `Build_EXE.bat`. Wynikiem jest `dist/Fala.exe` i instrukcja Start.txt. Workflow sprawdza testy Rust, buduje natywny interfejs Windows i przygotowuje sumę kontrolną.

## Szkic wydania

Po scaleniu workflow do gałęzi domyślnej (GitHub wymaga tego dla ręcznego uruchamiania) w **Fala Rust preview** można ręcznie podać unikalny numer wersji roboczej, np. `v0.3.0-alpha.2`, aby po przejściu wszystkich zadań przygotować szkic prerelease. Bez numeru powstaje wyłącznie artefakt testowy. Nie nadpisujemy istniejących wydań ani tagów i nie publikujemy automatycznie.

Przed publikacją sprawdź GUI na Windows 10/11, procenty pobierania, anulowanie, MP4 i formaty audio, retry, historię, sumę kontrolną, ikonę EXE, licencje i skład paczki. Dokładne informacje licencyjne wydania wymagają uzupełnienia. Dopiero po ręcznym zatwierdzeniu opublikuj wydanie.

## Kontrola przed wydaniem

Workflow udostępnia `build-metrics.json`, `dependency-licenses.json`, drzewo Cargo i wspólny lockfile oraz osobny raport RustSec. Szkic wydania wymaga przejścia testów i audytu. Przejrzyj [checklistę wydania](Release-checklist.md), uzupełnij wymagane informacje licencyjne i przypnij zweryfikowany lockfile przed publikacją.

Paczka testowa zawiera także `third-party/` z zebranymi tekstami licencji oraz `THIRD_PARTY_NOTICES.md`. Wygenerowany pakiet wymaga przeglądu przed publikacją. Nie zastępuje decyzji autora o licencji samej Fali.

## Samodzielny EXE (nowy format testowy)

Najnowszy artefakt Fala-Rust-preview-Windows-x64 zawiera Fala.exe i SHA256SUMS.txt. Suma dotyczy EXE, nie starszego ZIP. Uruchom `(Get-FileHash .\Fala.exe -Algorithm SHA256).Hash` i porównaj z SHA256SUMS.txt. Narzędzia zewnętrzne są nadal instalowane oddzielnie. Pełne zebrane informacje licencyjne są osadzone w ustawieniach → O programie → Licencje i autorzy; pliki kontrolne dla autora pozostają w osobnym artefakcie Fala-License-review. Nie publikuj przed weryfikacją brakujących informacji.

## v0.3.0-rc.1

Przygotowywany kandydat ma wersję 0.3.0-rc.1 w Cargo.toml. Workflow nie publikuje go automatycznie. Szkic wydania wymaga przypiętego Cargo.lock, zaliczonych testów i audytu, zgodnej wersji tagu i braku oznaczonych braków tekstów licencyjnych. Użytkownik pobiera Fala.exe i opcjonalnie SHA256SUMS.txt; narzędzia zewnętrzne instaluje osobno.
