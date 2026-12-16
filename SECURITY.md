# Bezpieczeństwo / Security

## Polski
Bezpieczeństwo użytkowników jest priorytetem. Kod jest publiczny i dostępny do bezpłatnej weryfikacji. Fala nie przeszła niezależnego audytu bezpieczeństwa. Projekt jest migrowany do Rust; nie gwarantujemy terminów poprawek.

Nie uruchamiaj paczek z nieznanych źródeł. Pobieraj z oficjalnych [wydań](https://github.com/3mmajestic/Fala/releases) i porównuj SHA-256. Nie publikuj poufnych logów ani szczegółów podatności. Jeżeli GitHub udostępnia prywatne zgłaszanie podatności, użyj zakładki Security. W przeciwnym razie poproś autora o prywatny kanał kontaktu bez ujawniania szczegółów.

## English
User security is a priority. The source is publicly available for free inspection. Fala has not undergone an independent security audit. The project is migrating to Rust and no fix timeline is guaranteed.

Use official [releases](https://github.com/3mmajestic/Fala/releases) and verify SHA-256. Do not publicly disclose sensitive logs or vulnerability details. If GitHub private vulnerability reporting is enabled, use the Security tab. Otherwise request a private contact channel from the maintainer without disclosing details.

## Rust preview — automated checks

CI scans its shared Cargo.lock with RustSec cargo-audit; vulnerability findings block the draft release job. Review advisories and warnings before release. The scan does not cover external executable binaries (yt-dlp, FFmpeg, FFprobe, optional Deno), does not guarantee absence of vulnerabilities, and is not an independent audit. See [release checklist](docs/Release-checklist.md).
