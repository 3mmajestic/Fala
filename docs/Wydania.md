# Wydania Fali na Windows

## Pobieranie i sprawdzanie paczki

W sekcji [Releases](https://github.com/3mmajestic/Fala/releases) wybierz wersję i pobierz `Fala-Windows-x64.zip` oraz `SHA256SUMS.txt` z tego samego wydania. W PowerShellu w folderze z pobranymi plikami uruchom poniższe polecenia.

```powershell
$expected = ((Get-Content .\SHA256SUMS.txt -First 1) -split '\s+')[0]
$actual = (Get-FileHash .\Fala-Windows-x64.zip -Algorithm SHA256).Hash
if ($actual -ne $expected) { throw 'Suma SHA-256 jest inna. Pobierz paczkę ponownie.' }
'Suma SHA-256 jest zgodna.'
```

Po rozpakowaniu otwórz `Start.txt`. Aplikacja korzysta z osobnej instalacji FFmpeg i FFprobe.

## Budowanie wersji testowej

W [Fala Windows](https://github.com/3mmajestic/Fala/actions/workflows/windows.yml) wybierz **Run workflow**, gałąź **main** i pozostaw pole wersji puste. Po zakończeniu pobierz artefakt **Fala-Windows** i rozpakuj go. W środku znajdziesz ZIP aplikacji oraz sumę kontrolną.

Automat sprawdza zachowanie MP4 po eksporcie MP3, ponawianie nieudanych zadań, zgodność ikon w EXE z `assets/Fala.ico` i start programu z argumentem `--help`. Na komputerze z Windows warto też otworzyć okno, zmienić język i sprawdzić konwersję własnego filmu.

## Przygotowanie kolejnego wydania

1. Wybierz nowy numer, np. `v0.2.1`. Zapisz opis zmian w `docs/releases/v0.2.1.md` i wyślij zmiany na `main`.
2. Uruchom **Fala Windows** na `main` z tym numerem w polu wersji. Możesz też wysłać tag Git w formacie `vX.Y.Z`, co uruchomi budowanie z oznaczonego commitu. Wybierz jedną metodę dla danej wersji.
3. Po testach i kompilacji GitHub Actions sprawdza sumę SHA-256 oraz zawartość ZIP-a i tworzy szkic wydania z plikami.
4. Porównaj wersje zainstalowanych pakietów z [wykazem komponentów](../THIRD_PARTY_NOTICES.md). Przy zmianie ikony zaktualizuj również `assets/Fala.png` w nagłówkach obu README. Sprawdź odnośniki do wersji, pliku ZIP i sumy kontrolnej.
5. W **Releases** otwórz szkic, sprawdź wersję, opis i oba załączniki. Użyj **Publish release**, aby udostępnić wydanie osobom z dostępem do repozytorium.
