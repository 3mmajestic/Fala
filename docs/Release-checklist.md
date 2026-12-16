# Fala v0.3.0 — release checklist

## Automated gates

- [ ] Resolve a single Cargo.lock for each CI run; Linux, Windows and RustSec use that exact lockfile with locked builds.
- [ ] Linux and Windows unit and media integration tests (real FFmpeg and yt-dlp; local HTTP fixture).
- [ ] RustSec report: no unresolved vulnerability findings; review warnings and target applicability. This scans the Rust lockfile, not the binaries of external tools.
- [ ] Review dependency-licenses.json and include required license texts and notices; inventory alone is not a complete license bundle.
- [ ] ZIP SHA-256 verified and EXE version/icon checked.

## Manual Windows 10/11 verification

- [ ] Search YouTube and SoundCloud, paste URL, select multiple results.
- [ ] Download MP3, FLAC and MP4 at several resolutions; play outputs in the system player.
- [ ] Local MP4 conversion, duplicate names, folder names with percent signs and Unicode.
- [ ] Cancel during search/download, close during work, retry a failed queue, inspect logs.
- [ ] Missing tools, network loss, inaccessible output folder, corrupted input.
- [ ] Verify language, accent persistence, keyboard controls, 100/125/150% DPI, window resizing.
- [ ] Run idle startup/memory measurement on the same PC and conditions before/after changes.
- [ ] Verify official external tool provenance, licenses and SHA-256; review remaining known limitations.

## Measurement

Baseline from successful commit b68a93c: Fala.exe 6,853,120 bytes; ZIP 3,189,928 bytes; SHA-256 verified. Excludes media tools.

From PowerShell on an interactive Windows desktop, close Fala and run:

```powershell
.\docs\Measure-Fala.ps1 -Exe .\dist\Fala.exe -Runs 3
```

This measures approximate time until a main-window handle exists (50 ms polling), then working set and private bytes after 3 seconds idle. It is not a frame-render benchmark and does not include subprocess RAM during downloads. Do not compare results across different computers or conditions without qualification. Save fala-benchmark.json locally if needed.

## Release approval

No stable release until the automated gates and manual checks are reviewed. Keep main unchanged until the maintainer approves merging. Pin the reviewed Cargo.lock in the repository before publishing for reproducibility across CI runs; the shared CI lock artifact currently guarantees consistency within one run only. The preview package still requires separate media tools. This is not an independent security audit.

## Testy autora — 16 grudnia 2026

Autor zgłosił 23/23 zaliczonych testów ręcznych na swoim komputerze (wyszukiwanie YouTube/SoundCloud, MP3/FLAC/MP4 1080p i odtwarzanie, kolejka, konwersja lokalna, ponowne pobieranie, anulowanie, zamykanie podczas pracy, utrata sieci, retry, błędny URL, brak yt-dlp, historia, foldery Unicode i %, logi, język, akcent i zmiana rozmiaru okna). Jedyna uwaga: pozostałości metadata po zamknięciu podczas pobierania. Pomiar orientacyjny autora: 48,4 MB RAM, 0% CPU w spoczynku, uruchomienie poniżej 1 s. Nie jest to pomiar na wielu komputerach ani benchmark obciążenia.

CI dla 29fe1b0: sukces (run 49869845387). Raport RustSec: 0 wykrytych podatności, 6 ostrzeżeń unmaintained (chrono, paste, ttf-parser, zbus_names, zvariant, zvariant_derive); wymagają przeglądu, nie są ignorowane. Paczka: EXE 6 864 384 B, ZIP 3 193 868 B, SHA-256 zgodna. Po zmianie katalogów roboczych ponów testy anulowania i eksportu; powyższe wyniki dotyczą poprzedniego buildu.

### License and lockfile review

The Windows dependency metadata from run 49869845387 identifies license expressions for all listed third-party packages; Fala itself has no declared license. The egui default fonts have additional OFL-1.1 and Ubuntu-font-1.0 terms. CI now generates a candidate notice bundle from package sources, including per-package inventory and flags for further review. This does not certify license compliance. The maintainer must decide Fala's own licensing and review the bundle before publishing.

The audited Cargo.lock in the Windows artifact and resolve artifact was byte-for-byte identical (SHA-256 `bd56f986af9bd1e2ca32d47f3af4e1faa24266d2fd008adb9a865cc8d0ff04e0`, 406 packages including target-specific dependencies). It is not yet committed; pin this reviewed file and re-run CI before release. On Windows, the prior resolved dependency tree contains chrono and ttf-parser; the remaining four unmaintained warnings concern other portions of the lock graph. Recheck all advisories before approving a release.

## Final regression report (maintainer)

Maintainer reports 6/6 regression checks passed on 218d6a8 (run 49877157909): cancellation and close clean up metadata/workspaces, MP3 metadata/cover and MP4 playback work, repeated downloads do not overwrite, unrelated files remain intact. Fala's own license selected: MIT, copyright 2026 3mmajestic. The reviewed lockfile from this run matches the earlier audited SHA-256; it still needs to be committed. New candidate packaging embeds notices in the executable and keeps the separate CI review artifact; verify the generated inventory and any missing texts before a public release. The prior 208-entry inventory flagged 20 entries (11 appeared in the Windows dependency tree), including egui packages with missing root notices. The new collector uses the Windows dependency tree and adds the upstream egui 0.31.1 license files; recheck remaining flags. Retest the new About / Licenses screen offline and confirm checksum for the final executable. No stable publication yet.

## RC1 acceptance and release gates — 16 December 2026

The maintainer reports all 9 final GUI/license/single-EXE tests passed on 91afc17 (run 49886342513), in addition to the earlier 23/23 functional and 6/6 regression checks: 38/38 total reported checks across the tested builds. The actual executable from that successful CI run is 8,457,728 bytes (8.07 MiB), SHA-256 `a55dc3bef4e4aeaa9839e3680b6ef25d6a59794f5b377ef78e69e5cf04835277`, verified against its published checksum. RustSec: zero vulnerability findings, six unmaintained warnings remain. The embedded Windows inventory contains 149 packages, four missing notices (clipboard-win 5.5.0, gl_generator 0.14.0, khronos_api 3.1.0, profiling 1.0.18). Font notices are present. The RC1 collector attempts to recover these texts from the precise clean VCS revision recorded by Cargo; missing/failed retrievals remain flagged. A draft cannot be created if those flags remain. Full manual license review is still required even if no flags remain.

RC1 changes the root package version to 0.3.0-rc.1 without upgrading any dependency. The verified original lockfile (406 packages; SHA-256 `bd56f986af9bd1e2ca32d47f3af4e1faa24266d2fd008adb9a865cc8d0ff04e0`) is restored from run 49886342513 and only the local Fala version entry is changed; resulting SHA-256 `df790a2e624161f80ef13e31c3585af8728d91c3b1c2f9911bbef6612d0fd941`. CI uses that exact file and runs locked. After all checks pass, the narrow one-time pin job commits only rust/Cargo.lock to migration/rust, fast-forward only. Once tracked, the bootstrap/pin path is skipped. A token-generated commit does not trigger a new workflow automatically; verify the pinned file and remove the bootstrap job before stable release. No automatic release or merge. Draft creation additionally requires a tracked lockfile, a matching version tag and inventory without unresolved missing-notice flags.

## Stable release preparation

- [x] RC1 CI 49888934274 successful (Linux, Windows, RustSec, lockfile pin).
- [x] RC1 lockfile committed in 7e2db5395428160252805ffd5a1e6e79a4a79a43; matches CI artifact SHA-256 `df790a2e624161f80ef13e31c3585af8728d91c3b1c2f9911bbef6612d0fd941` (406 packages).
- [x] RC1 EXE SHA-256 verified: `6fa88c35b98e7dc0d1b994dc15347c2f724ba670dcac3018afd904c1872d99d2`, 8,500,736 bytes.
- [x] RC1 Windows inventory: 149 packages, zero missing-notice flags; recovered license files checked against upstream revisions. Store the four previously missing license sets locally and include the ANGLE submodule BSD license in the next build. Review is not legal certification.
- [x] Maintainer accepted 38 reported checks and RC1; earlier idle measurements remain hardware-specific.
- [x] Prepare stable version 0.3.0; only the local Fala package version changes in Cargo.lock (expected SHA-256 `160dff732d56921a4c3b72d16229ef6e994648f64ee4727190217f6087ba76c2`). Remove temporary lockfile bootstrap/write job. Resolve main README conflict without losing history.
- [ ] Final stable CI, including freshly collected notice inventory and EXE checksum.
- [ ] Confirm main contains the approved source and verify stable draft is created with the correct EXE and checksum.
- [ ] Maintainer smoke test of the actual stable executable; final approval of draft and publication. No automatic public release.

RustSec 49888934274: 0 vulnerability findings; six unmaintained advisories (chrono RUSTSEC-2026-0543, paste RUSTSEC-2024-0436, ttf-parser RUSTSEC-2026-0192, zbus_names RUSTSEC-2026-0371, zvariant RUSTSEC-2026-0370, zvariant_derive RUSTSEC-2026-0372). Keep visible, review future upgrades rather than bypassing warnings. External binaries and the operating system are outside this scan. EXE is unsigned; SHA-256 verifies integrity only.
