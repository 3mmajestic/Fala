# Fala — native Rust (v0.3.1)

Natywny interfejs egui/eframe, bez HTML, JavaScript, Tauri i WebView2.
Kod poprzedniego wydania jest dostępny w tagu v0.2.0. Rust steruje
samodzielnymi programami yt-dlp, FFmpeg i FFprobe; Python nie jest
wymagany jako osobna instalacja, jeśli używany jest yt-dlp.exe.

## Windows x64

Zainstaluj Rust (rustup), Microsoft C++ Build Tools oraz yt-dlp.exe,
ffmpeg.exe i ffprobe.exe (obok programu lub w absolutnym katalogu PATH).
Niektóre źródła mogą wymagać Deno.

```powershell
.\Start.bat
.\Build_EXE.bat
cargo test --manifest-path rust/Cargo.toml
cargo test --manifest-path rust/Cargo.toml --features gui
```

CLI (z katalogu rust):

```sh
cargo run -- search "daft punk" --source youtube
cargo run -- download "daft punk" -f mp3 -q 192 -o downloads
cargo run -- convert sample.mp4 -f flac -o downloads
```

Pobieraj tylko materiały, do których masz uprawnienia. Lokalna konwersja
nie przesyła plików. Ustawienia i historia zachowują format .fala.json.
Nie uruchamiaj równolegle starych i nowych wersji z tym samym plikiem stanu.

## Nowości i ograniczenia

- Natywne okno, PL/EN, wyszukiwanie, wybór playlist, formaty, kolejka,
  ponawianie, logi, historia, dialogi plików i folderów.
- Procenty z yt-dlp, anulowanie CLI (Ctrl+C), oczekiwanie na zatrzymanie
  pracowników przy zamykaniu GUI. Procenty dotyczą bieżącego strumienia,
  nie sumarycznej wielkości wszystkich strumieni.
- Windows Job Objects z awaryjnym taskkill; Unix używa grup procesów.
  Przypisanie procesu do job następuje po jego uruchomieniu, więc pozostaje
  niewielkie okno wyścigu. Nie jest to izolacja bezpieczeństwa.
- Wykrywanie narzędzi po bezwzględnych ścieżkach, ignorowanie ustawień
  i katalogów wtyczek yt-dlp, ograniczenie przechwytywanego wyjścia.
  Narzędzia zewnętrzne muszą pochodzić z zaufanych źródeł.
- Eksport bez nadpisywania; na FAT/exFAT awaryjna kopia nie jest atomowa,
  ale po wykrytym błędzie lub anulowaniu usuwa częściowy wynik.
- Preferencja H.264 w MP4, bez gwarancji zgodności wszystkich fallbacków.
- LTO, usuwanie symboli i jeden codegen unit; rozmiar i pamięć wymagają
  pomiarów, nie deklarujemy z góry konkretnego zysku.
- Poprzednia wersja Rust przeszła CI oraz ręczny test Windows wykonany
  przez autora. Nowy interfejs i zmiany w silniku wymagają nowego CI
  oraz powtórzenia testów ręcznych przed wydaniem stabilnym.

Zobacz [procedurę wydań](../docs/Wydania.md).

## Weryfikacja bezpieczeństwa przed wydaniem

Przeprowadzono przegląd miejsc uruchamiania procesów, walidacji parametrów, zapisu plików i redakcji URL w logach. To nie jest niezależny audyt. Przed wydaniem sprawdź zależności na podstawie wygenerowanego Cargo.lock (np. cargo audit), przypnij lockfile do repozytorium i zweryfikuj licencje oraz narzędzia zewnętrzne. Workflow udostępnia Cargo.lock i cargo-tree.txt jako materiały do przeglądu.

## Kierunek projektu i personalizacja

Fala pozostaje lekkim downloaderem i konwerterem, bez wbudowanego odtwarzacza. GUI jest inspirowane MOST, ale domyślnie zachowuje fiolet Fali. W zakładce Ustawienia można wybrać preset lub dowolny kolor RGB z podglądem na żywo, zapisać akcent, cofnąć niezapisane zmiany lub przywrócić fiolet. Kolory akcentu i przycisków są korygowane dla kontrastu. Kolor akcentu i język są zapisywane lokalnie w `.fala.json` razem z historią i folderem. Starszy plik ustawień działa bez migracji ręcznej.
 
Ciemne tło pozostaje neutralne; wspólna paleta akcentu obejmuje nawigację, zaznaczenia, fokus, stany hover, przyciski, wskaźniki postępu oraz panele podglądu. Kolory komunikatów sukcesu i błędów pozostają niezależne. Ustawienia są podzielone na Wygląd, Zachowanie i O programie.

## Stabilizacja przed wydaniem

Wyszukiwanie ma limit 120 s; narzędzia sieciowe mają ograniczone ponowienia i timeout połączenia. Lokalna konwersja wymusza demultiplekser MOV/MP4 oraz protokół file (nie jest to sandbox systemowy). Brak narzędzia, błędy zapisu i inne częste problemy mają czytelne komunikaty PL/EN. Cargo.lock jest przypięty w repozytorium i używany z --locked w testach Linux/Windows, buildzie i RustSec. Zobacz [checklistę wydania](../docs/Release-checklist.md) i skrypt pomiarów Windows.

## Pliki robocze pobierania

Każde pobieranie korzysta z osobnego katalogu `.fala-download-*` w folderze docelowym. Po zakończeniu lub kontrolowanym anulowaniu usuwany jest wyłącznie ten katalog roboczy, a ukończone pliki są przenoszone bez nadpisywania (kolizje otrzymują numer). Ponowne pobranie zaczyna od początku; nie wznawia częściowych plików po zamknięciu aplikacji. Po awarii systemu lub wymuszonym zakończeniu procesu katalog roboczy może pozostać — nie usuwamy automatycznie cudzych plików ani starych katalogów. Na systemach bez hard linków publikacja korzysta z kopii bez nadpisywania, która nie jest atomowa.

## Licencja i pojedynczy EXE

Kod Fali: MIT (../LICENSE). Build_EXE.bat przygotowuje informacje o licencjach z rzeczywistych zależności Cargo i osadza je w pliku Fala.exe. W ustawieniach → O programie → Licencje i autorzy można czytać, wyszukiwać i kopiować teksty bez internetu. Zwykły `cargo run --features gui --bin fala-desktop` bez wygenerowanego pakietu jest buildem deweloperskim i pokazuje jedynie licencję Fali oraz roboczy indeks. CI udostępnia sam EXE z SHA-256 oraz osobny artefakt audytowy. yt-dlp, FFmpeg i FFprobe nadal wymagają osobnej instalacji. Wymagana końcowa weryfikacja licencji zależności przed dystrybucją.

## v0.3.1

Poprawki pobierania, ponawiania i playlist w CLI; bez zmiany wersji zależności. Zobacz [informacje o wydaniu](../docs/releases/v0.3.1.md).

Audyt pomija jedną podatność: RUSTSEC-2026-0724 w `zbus` 5.19.0. Biblioteka trafia do projektu przez `rfd` → `ashpd` tylko na Linuksie i systemach BSD, więc nie ma jej w `Fala.exe` dla Windows. Poprawka wymaga `zbus` 6.9.0. Usuń wyjątek z workflow, gdy `rfd` przejdzie na poprawioną wersję.

## v0.3.0

RC1 przeszedł testy i audyt. W wersji 0.3.0 zmieniono jedynie wersję pakietu Fala w Cargo.toml i Cargo.lock, bez aktualizacji zależności, oraz uzupełniono informacje licencyjne i proces wydawniczy. Licencje brakujące w paczkach Cargo są przechowywane lokalnie w docs/licenses wraz z rewizjami źródłowymi. Zobacz [checklistę](../docs/Release-checklist.md) i [informacje o wydaniu](../docs/releases/v0.3.0.md).
