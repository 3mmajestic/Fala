import json
import time
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch

import desktop


class QueueTest(unittest.TestCase):
    def wait_for_queue(self, api):
        deadline = time.monotonic() + 5
        while api.state()["busy"]:
            if time.monotonic() > deadline:
                self.fail("Queue did not stop")
            time.sleep(0.01)
        return api.state(include_logs=True)

    def test_retry_uses_only_failed_items_with_original_settings(self):
        requests = []

        def download(urls, folder, codec, quality, tags, **hooks):
            requests.append((urls[0], folder, codec, quality, tags))
            hooks["on_event"]("downloading", 25, "")
            if len(requests) == 2:
                hooks["on_error"]("Timeout https://example.invalid/media?token=private")
                return 0, 1
            path = folder / f"{urls[0]}.{codec}"
            path.touch()
            hooks["saved"](str(path))
            return 1, 1

        with TemporaryDirectory() as tmp, patch.object(desktop, "STATE", Path(tmp) / "state.json"), \
                patch.object(desktop.core, "download", download):
            api = desktop.Api()
            api._state["folder"] = tmp
            api._items = [dict(title=name, url=name) for name in ("A", "B")]
            api.start([0, 1], "mp3", "192", True)
            first = self.wait_for_queue(api)
            self.assertEqual([j["status"] for j in first["jobs"]], ["done", "failed"])
            self.assertNotIn("private", json.dumps(first["events"]))
            self.assertNotIn("events", api.state())
            api._items = [dict(title="C", url="C")]
            api._state["folder"] = str(Path(tmp) / "another")
            api.retry_failed()
            final = self.wait_for_queue(api)
            self.assertEqual([r[0] for r in requests], ["A", "B", "B"])
            self.assertEqual(requests[1], requests[2])
            self.assertEqual([j["status"] for j in final["jobs"]], ["done", "done"])
            self.assertEqual(len(final["history"]), 2)
            events = [entry["status"] for entry in final["events"]]
            self.assertIn("failed", events)
            self.assertIn("retry", events)
            self.assertEqual(events[-1], "batchEnd")
            self.assertNotIn("events", json.loads(desktop.STATE.read_text()))
            with self.assertRaises(ValueError):
                api.retry_failed()
