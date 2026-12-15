# Pierwsze wydanie Fali

## Test na Windows

W zakładce **Actions** wybierz **Fala Windows → Run workflow** na gałęzi głównej. Po zakończeniu pobierz artefakt **Fala-Windows**. Rozpakuj go, a następnie rozpakuj znajdujący się w środku plik **Fala-Windows-x64.zip**.

Automat sprawdza start programu z argumentem `--help`. Otwórz też okno aplikacji i sprawdź zapis MP3 z lokalnego filmu oraz pobranie własnego materiału MP4.

## Szkic wydania

W katalogu lokalnego repozytorium po wysłaniu zmian na GitHub oznacz sprawdzony commit. Przykład dla pierwszej wersji testowej w PowerShellu lub Git Bash.

```sh
git tag v0.1.0
git push origin v0.1.0
```

Wysłanie tagu uruchamia kompilację i tworzy szkic w **Releases**. Otwórz szkic, uzupełnij opis zmian i sprawdź dołączone pliki. Po sprawdzeniu wersji użyj **Publish release**. Przy kolejnych wydaniach wybieraj nowy numer wersji.

## Sprawdzenie pobranego pliku

W PowerShellu w folderze z pobraną paczką wykonaj poniższe polecenie i porównaj wynik z wartością w pliku `SHA256SUMS.txt`.

```powershell
Get-FileHash .\Fala-Windows-x64.zip -Algorithm SHA256
```
