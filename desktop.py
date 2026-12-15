import json
import os
import re
import subprocess
import sys
import tempfile
import threading
from collections import deque
from pathlib import Path
from time import strftime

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
        self._batch = None
        self._events = deque(maxlen=400)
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

    def state(self, include_logs=False):
        with self._lock:
            snapshot = json.loads(json.dumps(self._state))
            if include_logs:
                snapshot["events"] = list(self._events)
            return snapshot

    def _record(self, status, title="", detail="", pct=None):
        # Called under the queue lock. Only the current batch is kept in memory.
        self._events.append(dict(
            time=strftime("%H:%M:%S"), status=status, title=title, detail=detail, pct=pct
        ))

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
            self._batch = (items, folder, self._local, codec, quality, tags)
            self._state["jobs"] = [
                dict(title=item["title"], status="waiting", pct=None, codec=codec)
                for item in items
            ]
            self._events.clear()
            self._record("batchStart", detail=f"{len(items)} · {codec.upper()}")
            self._launch(range(len(items)))

    def retry_failed(self):
        with self._lock:
            jobs = self._state["jobs"]
            failed = [i for i, job in enumerate(jobs) if job["status"] == "failed"]
            if self._state["busy"] or not failed:
                raise ValueError("checkQueue")
            for index in failed:
                jobs[index].update(status="waiting", pct=None, detail="")
            self._record("retry", detail=str(len(failed)))
            self._launch(failed)

    def _launch(self, indices):
        self._cancel.clear()
        worker = threading.Thread(target=self._run, args=(indices,), daemon=True)
        self._state["busy"] = True
        try:
            worker.start()
        except RuntimeError as exc:
            self._state["busy"] = False
            for index in indices:
                self._state["jobs"][index].update(status="failed", detail=str(exc))
            self._record("failed", detail=str(exc))
            raise

    def _update(self, job, status, pct=None, detail=""):
        # yt-dlp diagnostics may contain temporary, signed media links.
        detail = re.sub(r"https?://\S+", "[URL]", detail, flags=re.I)[:500]
        if pct is not None:
            pct = max(0, min(100, pct))
        with self._lock:
            if status == "warning":
                self._record(status, job["title"], detail)
                return
            previous = job["pct"]
            record = job["status"] != status or job.get("detail", "") != detail
            if pct is not None and (previous is None or pct // 25 != previous // 25):
                record = True
            if record:
                self._record(status, job["title"], detail, pct)
            job.update(status=status, pct=pct, detail=detail)

    def _run(self, indices):
        items, folder, local, codec, quality, tags = self._batch
        jobs = self._state["jobs"]
        try:
            for index in indices:
                if self._cancel.is_set():
                    break
                item = items[index]
                job = jobs[index]
                try:
                    self._update(job, "converting" if local else "connecting")
                    if local:
                        path = convert(Path(item["url"]), folder, codec, quality, self._cancel)
                    else:
                        paths, errors = [], []
                        ok, _ = core.download(
                            [item["url"]], folder, codec, quality, tags,
                            on_event=lambda *event: self._update(job, *event),
                            cancel=self._cancel, log=lambda _: None, saved=paths.append,
                            on_error=errors.append,
                            height=int(quality) if codec == "mp4" else 0)
                        path = Path(paths[-1]) if paths and ok else None
                        if not path and not self._cancel.is_set():
                            self._update(job, "failed", detail=errors[-1] if errors else "noOutput")
                            continue
                    if path and path.is_file():
                        with self._lock:
                            history = self._state["history"]
                            history.insert(0, dict(title=item["title"], path=str(path), codec=path.suffix[1:]))
                            del history[100:]
                            self._save()
                        self._update(job, "done", 100, path.name)
                    elif not self._cancel.is_set():
                        self._update(job, "failed", detail="noOutput")
                except Exception as exc:
                    if not self._cancel.is_set():
                        self._update(job, "failed", detail=str(exc))
        finally:
            with self._lock:
                if self._cancel.is_set():
                    for row in jobs:
                        if row["status"] not in {"done", "failed"}:
                            row.update(status="cancelled", pct=None, detail="")
                            self._record("cancelled", row["title"])
                done = sum(row["status"] == "done" for row in jobs)
                self._record("batchEnd", detail=f"{done}/{len(jobs)}")
                self._state["busy"] = False
