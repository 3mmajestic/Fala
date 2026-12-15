import json
import os
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

import music_dl as core

STATE = Path.home() / ".fala.json"
ENCODERS = {
    "mp3": ("libmp3lame", "mp3"), "m4a": ("aac", "m4a"),
    "aac": ("aac", "aac"), "opus": ("libopus", "opus"),
    "vorbis": ("libvorbis", "ogg"), "flac": ("flac", "flac"),
    "wav": ("pcm_s16le", "wav"), "alac": ("alac", "m4a"),
}


def convert(source, folder, codec, quality, cancel):
    encoder, ext = ENCODERS[codec]
    folder.mkdir(parents=True, exist_ok=True)
    binary = Path(core.ffmpeg_dir()) / ("ffmpeg.exe" if os.name == "nt" else "ffmpeg")
    flags = ["-q:a", "0"] if quality == "0" else ["-b:a", quality + "k"]
    with tempfile.TemporaryDirectory(dir=folder) as temp:
        output = Path(temp) / ("audio." + ext)
        command = [str(binary), "-nostdin", "-v", "error", "-i", str(source),
                   "-map", "0:a:0", "-vn", "-c:a", encoder]
        if codec in core.LOSSY:
            command.extend(flags)
        with tempfile.TemporaryFile() as errors:
            with subprocess.Popen(command + [str(output)], stderr=errors,
                                  creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0)) as process:
                while process.poll() is None:
                    if cancel.wait(0.15):
                        process.terminate()
                        return None
                if process.returncode:
                    errors.seek(0)
                    raise ValueError(errors.read(500).decode(errors="replace"))
        if cancel.is_set():
            return None
        target = folder / f"{source.stem}.{ext}"
        index = 1
        while target.exists():
            index += 1
            target = folder / f"{source.stem} ({index}).{ext}"
        output.rename(target)
        return target


class Api:
    def __init__(self):
        self._lock = threading.Lock()
        self._cancel = threading.Event()
        self._items = []
        self._local = False
        self._window = None
        self._state = dict(folder=str(core.DEFAULT_DIR), history=[], jobs=[], busy=False,
                           ffmpeg=core.ffmpeg_ok(), warning="")
        try:
            data = json.loads(STATE.read_text(encoding="utf-8"))
            folder = data.get("folder")
            if isinstance(folder, str) and folder.strip():
                self._state["folder"] = folder
            history = data.get("history", [])
            self._state["history"] = [
                record for record in history
                if isinstance(record, dict)
                and all(isinstance(record.get(k), str) for k in ("path", "codec", "title"))
            ][:100]
        except (OSError, ValueError, TypeError, AttributeError):
            pass

    def _save(self):
        try:
            data = {k: self._state[k] for k in ("folder", "history")}
            temp = STATE.with_suffix(f".{os.getpid()}.tmp")
            temp.write_text(json.dumps(data), encoding="utf-8")
            temp.replace(STATE)
            self._state["warning"] = ""
        except OSError:
            self._state["warning"] = "saveFailed"

    def state(self):
        with self._lock:
            return json.loads(json.dumps(self._state))

    def folder(self):
        import webview
        result = self._window.create_file_dialog(webview.FileDialog.FOLDER)
        if result:
            with self._lock:
                self._state["folder"] = result[0]
                self._save()

    def reveal(self, index):
        with self._lock:
            if index == -1:
                path = Path(self._state["folder"])
                path.mkdir(parents=True, exist_ok=True)
            else:
                path = Path(self._state["history"][index]["path"])
                if not path.is_file():
                    raise ValueError("fileMissing")
                if os.name == "nt":
                    subprocess.Popen(["explorer.exe", "/select,", str(path)])
                    return
                path = path.parent
        if os.name == "nt":
            os.startfile(path)
        else:
            subprocess.Popen(["open" if sys.platform == "darwin" else "xdg-open", str(path)])

    def find(self, query, source):
        if source == "local":
            import webview
            paths = self._window.create_file_dialog(webview.FileDialog.OPEN, allow_multiple=True,
                                                    file_types=("MP4 (*.mp4)",))
            if not paths:
                return None
            items = [dict(title=Path(p).name, channel="", url=p, duration=None)
                     for p in paths if p.lower().endswith(".mp4")]
        else:
            items = core.resolve(query.strip(), source)
        with self._lock:
            self._items = items
            self._local = source == "local"
        return [dict(title=i["title"], author=i["channel"], time=core.fmt_duration(i["duration"]))
                for i in items]

    def cancel(self):
        self._cancel.set()

    def start(self, indices, codec, quality, tags):
        with self._lock:
            if self._state["busy"] or not indices:
                raise ValueError("checkQueue")
            if codec not in dict(core.FORMATS) or (self._local and codec not in ENCODERS):
                raise ValueError("checkFormat")
            items = [self._items[i] for i in indices]
            folder = Path(self._state["folder"])
            self._cancel.clear()
            jobs = [dict(title=i["title"], status="waiting", pct=0, codec=codec) for i in items]
            self._state.update(busy=True, jobs=jobs)
            threading.Thread(target=self._run, daemon=True,
                             args=(items, jobs, folder, self._local, codec, quality, tags)).start()

    def _run(self, items, jobs, folder, local, codec, quality, tags):
        def update(status, pct=0, detail=""):
            with self._lock:
                job.update(status=status, pct=min(100, pct), detail=detail)

        try:
            for item, job in zip(items, jobs):
                if self._cancel.is_set():
                    break
                try:
                    update("converting" if local else "connecting")
                    if local:
                        path = convert(Path(item["url"]), folder, codec, quality, self._cancel)
                    else:
                        paths, errors = [], []
                        ok, _ = core.download(
                            [item["url"]], folder, codec, quality, tags,
                            progress=lambda p, m: update("processing" if p >= 100 else "downloading", p),
                            cancel=self._cancel, log=lambda _: None, saved=paths.append,
                            on_error=errors.append,
                            height=int(quality) if codec == "mp4" else 0)
                        path = Path(paths[-1]) if paths and ok else None
                        if not path and not self._cancel.is_set():
                            update("failed", detail=errors[-1] if errors else "noOutput")
                            continue
                    if path and path.is_file():
                        with self._lock:
                            history = self._state["history"]
                            history.insert(0, dict(title=item["title"], path=str(path), codec=path.suffix[1:]))
                            del history[100:]
                            self._save()
                        update("done", 100)
                    elif not self._cancel.is_set():
                        update("failed", detail="noOutput")
                except Exception as exc:
                    update("failed", detail=str(exc))
        finally:
            with self._lock:
                if self._cancel.is_set():
                    for row in jobs:
                        if row["status"] not in {"done", "failed"}:
                            row.update(status="cancelled", pct=0)
                self._state["busy"] = False
