#!/usr/bin/env python3
"""
Fala – pobiera wideo MP4 i audio z YouTube, SoundCloud, Bandcamp i setek innych stron.

Silnik: yt-dlp + ffmpeg.  Interfejs: GUI (pywebview) albo wiersz poleceń.

Instalacja:
    pip install -U "yt-dlp[default]" mutagen pywebview
    + ffmpeg w PATH  (Windows: winget install Gyan.FFmpeg | macOS: brew install ffmpeg
                      | Linux: sudo apt install ffmpeg)

Użycie:
    python music_dl.py                                   # GUI
    python music_dl.py "https://youtu.be/XXXX" -f flac   # CLI, link
    python music_dl.py "daft punk get lucky" -f mp3 -q 320   # CLI, wyszukiwanie
"""
from __future__ import annotations

import argparse
import itertools
import os
import re
import shutil
import sys
import threading
from pathlib import Path

try:
    import yt_dlp
    from yt_dlp.utils import DownloadCancelled, DownloadError
except ImportError:
    sys.exit('Brak yt-dlp. Zainstaluj:  pip install -U "yt-dlp[default]" mutagen')

URL_RE = re.compile(r"^https?://", re.I)
DEFAULT_DIR = Path.home() / "Music" / "MusicDownloader"

# (id kodeka w yt-dlp, nazwa w menu)
FORMATS = [
    ("mp4", "MP4"),
    ("best", "Oryginał – najlepsza jakość (bez rekompresji)"),
    ("mp3", "MP3"),
    ("m4a", "M4A (AAC)"),
    ("opus", "Opus"),
    ("vorbis", "OGG Vorbis"),
    ("aac", "AAC (surowy)"),
    ("flac", "FLAC (bezstratny)"),
    ("wav", "WAV (bezstratny)"),
    ("alac", "ALAC (bezstratny, .m4a)"),
]
LOSSY = {"mp3", "m4a", "aac", "opus", "vorbis"}  # tu ma sens wybór bitrate
THUMB_OK = {"best", "mp3", "m4a", "opus", "vorbis", "flac", "alac"}  # tu można wstawić okładkę
BITRATES = ["320", "256", "192", "128", "96"]

QUALITY_NOTE = (
    "Uwaga: YouTube zwykle oferuje audio ok. 128–160 kbps (Opus/AAC). Konwersja do FLAC/WAV albo "
    "320 kbps nie poprawia jakości – tylko zwiększa rozmiar pliku. Najlepsza jakość to „Oryginał”. "
    "SoundCloud/Bandcamp itp. czasem dają lepsze źródło."
)


# --------------------------------------------------------------------------- rdzeń

class _Logger:
    """Przekierowuje komunikaty yt-dlp do naszego logu (zamiast do konsoli)."""

    def __init__(self, log, on_event):
        self.log = log
        self.on_event = on_event

    def debug(self, msg):
        pass

    def info(self, msg):
        pass

    def warning(self, msg):
        if self.on_event:
            self.on_event("warning", None, msg)
        else:
            self.log(f"⚠ {msg}")

    def error(self, msg):
        pass  # błąd przyjdzie też jako wyjątek DownloadError


def fmt_duration(sec) -> str:
    if not sec:
        return ""
    try:
        sec = int(sec)
    except (TypeError, ValueError, OverflowError):
        return ""
    h, rem = divmod(sec, 3600)
    m, s = divmod(rem, 60)
    return f"{h}:{m:02d}:{s:02d}" if h else f"{m}:{s:02d}"


def quality_value(label: str) -> str:
    """'320 kbps' -> '320', 'VBR V0 ...' -> '0'."""
    if label.upper().startswith("VBR"):
        return "0"
    m = re.match(r"\d+", label)
    return m.group(0) if m else "320"


def resolve(query: str, source: str = "youtube", limit: int = 15, maxitems: int = 200):
    """Link albo fraza -> lista {title, channel, duration, url} (bez pobierania)."""
    if URL_RE.match(query):
        target = query
    else:
        prefix = {"youtube": "ytsearch", "soundcloud": "scsearch"}[source]
        target = f"{prefix}{limit}:{query}"
    opts = {"quiet": True, "no_warnings": True, "skip_download": True,
            "extract_flat": "in_playlist"}
    with yt_dlp.YoutubeDL(opts) as ydl:
        info = ydl.extract_info(target, download=False)
    if not info:
        return []
    entries = info.get("entries")
    entries = [info] if entries is None else itertools.islice(entries, maxitems)
    items = []
    for e in entries:
        if not e:
            continue
        url = e.get("webpage_url") or e.get("url") or e.get("original_url")
        if not url or not URL_RE.match(url):
            continue
        items.append({
            "title": e.get("title") or url,
            "channel": e.get("channel") or e.get("uploader") or "",
            "duration": e.get("duration"),
            "url": url,
        })
    return items


def _title(info) -> str:
    try:
        if info and info.get("entries"):
            info = next(iter(info["entries"]), None) or info
        return (info or {}).get("title", "?")
    except Exception:
        return "?"


def download(urls, outdir, codec="mp3", quality="320", tags=True, playlist=False,
             progress=None, log=None, cancel: threading.Event | None = None, height=0, saved=None,
             on_error=None, on_event=None):
    """Pobiera listę adresów. Zwraca (ile_ok, ile_łącznie)."""
    progress = progress or (lambda pct, msg: None)
    log = log or print
    outdir = Path(outdir).expanduser()
    outdir.mkdir(parents=True, exist_ok=True)
    state = {"i": 0, "n": len(urls)}

    def dl_hook(d):
        if cancel is not None and cancel.is_set():
            raise DownloadCancelled("Anulowano")
        if d["status"] == "downloading":
            total = d.get("total_bytes") or d.get("total_bytes_estimate") or 0
            pct = d.get("downloaded_bytes", 0) / total * 100 if total else 0
            msg = f"[{state['i']}/{state['n']}] pobieranie {pct:4.1f}%"
            if d.get("speed"):
                msg += f" · {d['speed'] / 1024 / 1024:.2f} MB/s"
            progress(pct, msg)
            if on_event:
                on_event("downloading", pct if total else None, "")

    def pp_hook(d):
        if d["status"] == "started":
            if on_event:
                on_event("processing", None, d["postprocessor"])
            progress(100, f"[{state['i']}/{state['n']}] przetwarzanie ({d['postprocessor']})…")

    selection = "bestaudio/best"
    if codec == "mp4":
        cap = f"[height<={int(height)}]" if height else ""
        selection = f"bv[ext=mp4]{cap}+ba[ext=m4a]/b[ext=mp4]{cap}/bv{cap}+ba/b{cap}"
        pps = [{"key": "FFmpegVideoRemuxer", "preferedformat": "mp4"}]
    else:
        pps = [{"key": "FFmpegExtractAudio", "preferredcodec": codec}]
    if codec in LOSSY:
        pps[0]["preferredquality"] = quality

    # yt-dlp may remove its intermediate file after conversion. Give each
    # output profile its own stem so it cannot consume a previous export.
    profile = codec
    if codec in LOSSY:
        profile += "-v0" if quality == "0" else f"-{int(quality)}k"
    elif codec == "mp4" and height:
        profile += f"-{int(height)}p"
    filename = f"%(title).120s [%(extractor_key)s-%(id)s] [{profile}].%(ext)s"
    opts = {
        "format": selection,
        "merge_output_format": "mp4",
        "overwrites": False,
        "post_hooks": [saved] if saved else [],
        "outtmpl": str(outdir / filename),
        "noplaylist": not playlist,
        "windowsfilenames": True,
        "ffmpeg_location": ffmpeg_dir(),
        "quiet": True,
        "no_warnings": on_event is None,
        "logger": _Logger(log, on_event),
        "progress_hooks": [dl_hook],
        "postprocessor_hooks": [pp_hook],
    }
    if tags and codec in THUMB_OK:
        opts["writethumbnail"] = True
        pps += [
            {"key": "FFmpegThumbnailsConvertor", "format": "jpg", "when": "before_dl"},
            {"key": "FFmpegMetadata", "add_metadata": True},
            {"key": "EmbedThumbnail"},
        ]
    opts["postprocessors"] = pps

    ok = 0
    with yt_dlp.YoutubeDL(opts) as ydl:
        for i, url in enumerate(urls, 1):
            if cancel is not None and cancel.is_set():
                break
            state["i"] = i
            try:
                info = ydl.extract_info(url, download=True)
                log(f"✔ Gotowe: {_title(info)}")
                ok += 1
            except DownloadCancelled:
                log("⏹ Anulowano.")
                break
            except DownloadError as e:
                msg = re.sub(r"\x1b\[[0-9;]*m", "", str(e)).strip()
                if on_error:
                    on_error(msg)
                log(f"✖ Błąd ({url}): {msg}")
            except Exception as e:  # np. brak mutagen przy okładce
                if on_error:
                    on_error(str(e))
                log(f"✖ Nieoczekiwany błąd ({url}): {e}")
    progress(100 if ok else 0, f"Zakończono: {ok}/{len(urls)} OK")
    return ok, len(urls)


def ffmpeg_dir() -> str | None:
    """Szuka ffmpeg + ffprobe: w paczce .exe, obok programu, a na końcu w PATH."""
    win = sys.platform == "win32"
    exe, probe = ("ffmpeg.exe", "ffprobe.exe") if win else ("ffmpeg", "ffprobe")
    candidates = []
    if getattr(sys, "frozen", False):  # uruchomiony jako .exe z PyInstallera
        if hasattr(sys, "_MEIPASS"):
            candidates.append(Path(sys._MEIPASS))
        candidates.append(Path(sys.executable).parent)
    else:
        candidates.append(Path(__file__).resolve().parent)
    candidates.append(candidates[-1] / "dist")
    for d in candidates:
        if (d / exe).exists() and (d / probe).exists():
            return str(d)
    w = shutil.which("ffmpeg")
    if w and shutil.which("ffprobe"):
        return str(Path(w).parent)
    return None


def ffmpeg_ok() -> bool:
    return ffmpeg_dir() is not None


FFMPEG_HELP = (
    "Nie znaleziono ffmpeg w PATH – bez niego nie da się konwertować audio.\n\n"
    "Windows:  winget install Gyan.FFmpeg   (potem uruchom terminal ponownie)\n"
    "macOS:    brew install ffmpeg\n"
    "Linux:    sudo apt install ffmpeg"
)



def run_gui():
    import webview
    from desktop import Api
    api = Api()
    html = Path(__file__).with_name("index.html").read_text(encoding="utf-8")
    window = webview.create_window("Fala", html=html, js_api=api, width=1180,
                                  height=800, min_size=(900, 650), background_color="#101015")
    api._window = window
    window.events.closed += api.cancel
    # Frozen Windows builds use the icon embedded in the executable.
    icon = Path(__file__).parent / "assets" / "Fala.ico"
    webview.start(icon=str(icon) if icon.is_file() else None)


def run_cli(args):
    if not ffmpeg_ok():
        sys.exit(FFMPEG_HELP)
    targets = [q if URL_RE.match(q) else f"ytsearch1:{q}" for q in args.query]

    def progress(pct, msg):
        sys.stdout.write("\r" + msg.ljust(72))
        sys.stdout.flush()

    ok, n = download(targets, args.output, args.format, args.quality,
                     tags=not args.no_tags, playlist=args.playlist, height=args.height,
                     progress=progress, log=lambda m: print("\n" + m))
    print(f"\nGotowe: {ok}/{n}  →  {Path(args.output).expanduser()}")
    if ok != n:
        raise SystemExit(1)


def main():
    # .exe zbudowany z --windowed nie ma konsoli: sys.stdout/stderr == None
    for name in ("stdout", "stderr"):
        stream = getattr(sys, name)
        if stream is None:
            setattr(sys, name, open(os.devnull, "w", encoding="utf-8"))
        elif hasattr(stream, "reconfigure") and not stream.isatty():
            # Windows can default to CP1252 when redirected by a CI runner.
            stream.reconfigure(encoding="utf-8", errors="backslashreplace")
    ap = argparse.ArgumentParser(description="Pobieranie MP4 i audio z YouTube i innych stron (yt-dlp + ffmpeg).")
    ap.add_argument("query", nargs="*", help="link(i) albo fraza do wyszukania (bez argumentów: GUI)")
    ap.add_argument("-f", "--format", default="mp3", choices=[c for c, _ in FORMATS],
                    help="best = oryginał bez rekompresji (domyślnie: mp3)")
    ap.add_argument("-q", "--quality", default="320",
                    help="kbps dla formatów stratnych (320/256/192/128/96); 0 = VBR V0 dla mp3")
    ap.add_argument("-o", "--output", default=str(DEFAULT_DIR), help="folder docelowy")
    ap.add_argument("--no-tags", action="store_true", help="bez tagów i okładki")
    ap.add_argument("--playlist", action="store_true", help="pobierz całą playlistę z linku")
    ap.add_argument("--height", type=int, choices=[0,480,720,1080,1440,2160], default=0,
                    help="maksymalna wysokość MP4, 0 = bez limitu")
    ap.add_argument("--gui", action="store_true", help="uruchom GUI")
    args = ap.parse_args()
    if args.gui or not args.query:
        run_gui()
    else:
        run_cli(args)


if __name__ == "__main__":
    main()
