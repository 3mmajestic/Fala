"""Regression test for losing an earlier MP4 during audio extraction."""
import os
import subprocess
import threading
import unittest
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from tempfile import TemporaryDirectory

import music_dl


@unittest.skipUnless(music_dl.ffmpeg_ok(), "Requires FFmpeg and FFprobe")
class DownloadTest(unittest.TestCase):
    def test_video_survives_audio_export(self):
        with TemporaryDirectory() as directory:
            root = Path(directory)
            ffmpeg = Path(music_dl.ffmpeg_dir()) / ("ffmpeg.exe" if os.name == "nt" else "ffmpeg")
            source = root / "sample.mp4"
            subprocess.run(
                [str(ffmpeg), "-v", "error", "-f", "lavfi", "-i", "color=s=128x96:d=1",
                 "-f", "lavfi", "-i", "sine=duration=1", "-c:v", "mpeg4", "-c:a", "aac", str(source)],
                check=True,
            )
            handler = partial(SimpleHTTPRequestHandler, directory=directory)
            with ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
                thread = threading.Thread(target=server.serve_forever, daemon=True)
                thread.start()
                try:
                    url = f"http://127.0.0.1:{server.server_port}/sample.mp4"
                    files = []
                    for codec in ("mp4", "mp3"):
                        result = music_dl.download([url], root / "out", codec, saved=files.append)
                        self.assertEqual(result, (1, 1))
                    video, audio = map(Path, files)
                    self.assertEqual(video.read_bytes(), source.read_bytes())
                    self.assertEqual(audio.suffix, ".mp3")
                    self.assertGreater(audio.stat().st_size, 0)
                finally:
                    server.shutdown()
                    thread.join()
