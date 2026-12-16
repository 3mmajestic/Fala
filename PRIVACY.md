# Prywatność / Privacy

## Polski
Fala nie wymaga konta ani logowania dla obsługiwanych funkcji. Nie ma własnej chmury, telemetrii ani analityki użytkowania. Nie przesyła autorowi plików, historii ani logów.

Pobrane i przekonwertowane pliki pozostają w wybranym folderze. Ustawienia i do 100 wpisów historii są zapisywane w lokalnym pliku `%USERPROFILE%\.fala.json`. Logi (do 400 zdarzeń) pozostają w pamięci do nowej serii lub zamknięcia programu. Mogą powstawać pliki tymczasowe i pamięć podręczna zależności. Konwersja własnych MP4 jest lokalna.

Wyszukiwanie i pobieranie kontaktuje się z serwisami źródłowymi, które widzą adres IP i otrzymują zapytania lub adresy zasobów. Starsze wydanie v0.2.0 korzysta z WebView2, które może prowadzić własną diagnostykę. Wersja Rust z egui nie korzysta z WebView2. Obowiązują zasady [Google](https://policies.google.com/privacy), [SoundCloud](https://help.soundcloud.com/hc/en-us/articles/115003570428-Privacy-on-SoundCloud) i [Microsoft](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy).

Aby wyczyścić historię i ustawienia, zamknij Falę i usuń `.fala.json`. Nie usuwa to multimediów ani ewentualnych danych komponentów zewnętrznych. Przed udostępnieniem logów usuń poufne dane.

## English
Fala requires no accounts or sign-in for supported features. It has no Fala cloud, telemetry or usage analytics and does not send files, history or logs to the author.

Downloaded and converted files remain in the chosen folder. Settings and up to 100 history entries are stored locally in `%USERPROFILE%\.fala.json`. Logs (up to 400 events) remain in memory until a new batch or application exit. Temporary files and dependency caches may be created. Conversion of your own MP4 files is local.

Search and downloads contact source services, which receive queries or resource URLs and see your IP address. The older v0.2.0 release uses WebView2, which may perform its own diagnostics. The native egui Rust preview does not use WebView2. See the privacy policies linked above.

Close Fala and delete `.fala.json` to clear settings and history. This does not delete media or necessarily clear third-party component data. Remove sensitive information before sharing logs.

Motyw i język interfejsu Rust są zapisywane lokalnie w tym samym `.fala.json`. / The Rust UI theme and language are stored locally in the same `.fala.json` file.
