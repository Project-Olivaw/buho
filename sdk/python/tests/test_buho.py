"""python3 -m unittest discover -s sdk/python/tests. Against the same files as the Rust and the TypeScript side, and against the real daemon
with its simulated robot (that needs `cargo build`; without the program the test is skipped, and says so)."""
import base64
import json
import os
import pathlib
import socket
import subprocess
import sys
import tempfile
import threading
import time
import unittest

HERE = pathlib.Path(__file__).resolve()
ROOT = HERE.parents[3]
sys.path.insert(0, str(HERE.parents[1]))
from buho import Buho, BuhoError, Drawing, words  # noqa: E402

PROGRAM = pathlib.Path(os.environ.get("BUHO_BIN") or ROOT / "target/debug/buho")


def fixture(name):
    return [json.loads(line) for line in (ROOT / "fixtures" / name).read_text().splitlines()]


class Paper(Buho):
    """Keeps what it would send."""

    def send(self, command):
        self.sent = command
        return True


class Protocol(unittest.TestCase):
    def test_words(self):
        for name, there in json.loads((ROOT / "fixtures/words.json").read_text()).items():
            if hasattr(words, name.upper()):
                self.assertEqual(list(getattr(words, name.upper())), there, name)

    def test_methods_write_the_lines_of_the_fixtures(self):
        lines = {f["says"]: f["line"] for f in fixture("commands.jsonl")}
        for says, source, call in (
            ("A job runs", "run/build", lambda b: b.working()),
            ("A job runs and may take two hours", "run/render", lambda b: b.working(ttl_s=7200)),
            ("Three unread messages", "mail", lambda b: b.message(3, icon="mail")),
            ("Finished", "run/build", lambda b: b.done()),
            ("Finished badly", "run/build", lambda b: b.failed(count=2, icon="cross")),
            ("Forget this source", "run/build", lambda b: b.idle()),
            ("The same as a pat", "x", lambda b: b.seen()),
            ("Look half left and a little up", "x", lambda b: b.look(40, 10, speed=0.5, hold_ms=2000)),
            ("An expression", "x", lambda b: b.face("love", 4000)),
            ("A picture and a number", "x", lambda b: b.show("mail", 12, hold_ms=2500)),
            ("A short text", "x", lambda b: b.show("clock", text="24:59", hold_ms=2500)),
            ("Nod twice", "x", lambda b: b.move("nod", 2)),
            ("A sound", "x", lambda b: b.sound("greeting")),
            ("Stop and let go", "x", lambda b: b.stop()),
        ):
            paper = Paper(source)
            call(paper)
            self.assertEqual(paper.sent, lines[says], says)

    def test_drawing(self):
        strip = next(f["line"] for f in fixture("commands.jsonl") if f["line"]["do"] == "page")
        d = Drawing()
        for x, byte in enumerate(base64.b64decode(strip["data"])):
            for y in range(8):
                d.set(x, y, bool(byte >> y & 1))
        self.assertEqual(d.pages("left")[0], strip)
        self.assertEqual(len(Drawing.of("#.#", scale=20).pages("right")), 8)


class Daemon(unittest.TestCase):
    def setUp(self):
        self.home = tempfile.TemporaryDirectory()
        self.addCleanup(self.home.cleanup)
        with socket.create_server(("127.0.0.1", 0)) as s:
            self.port = s.getsockname()[1]
        os.environ.update(BUHO_HOME=self.home.name, BUHO_PORT=str(self.port))

    def until(self, ok):
        end = time.monotonic() + 8
        while not ok():
            self.assertLess(time.monotonic(), end, "it did not happen in time")
            time.sleep(0.04)

    def test_nobody_waits(self):
        buho = Buho("test/py")

        def quick(what):
            start = time.monotonic()
            self.assertFalse(buho.done())
            self.assertLess(time.monotonic() - start, 0.1, what)

        quick("never used")
        pathlib.Path(self.home.name, "token").write_text("0" * 64)
        quick("no daemon")
        with socket.create_server(("127.0.0.1", self.port)):
            quick("a daemon that hangs")
        with self.assertRaises(KeyError), buho.during():
            raise KeyError

    @unittest.skipUnless(PROGRAM.exists(), f"no {PROGRAM}")
    def test_from_the_sdk_to_the_head(self):
        buho = Buho("test/py")
        daemon = subprocess.Popen([PROGRAM, "sim", "--no-open"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.addCleanup(daemon.wait)
        self.addCleanup(daemon.kill)
        report = lambda: (buho.status() or {}).get("report") or {}  # noqa: E731
        self.until(report)
        events = []
        threading.Thread(target=lambda: [events.append(e["ev"]) for e in buho.events()], daemon=True).start()
        self.until(lambda: "status" in events)
        with self.assertRaises(KeyError), buho.during():
            self.until(lambda: report()["state"] == "working")
            raise KeyError
        self.until(lambda: report()["state"] == "failed")
        self.assertTrue(buho.needs_you())
        self.until(lambda: report()["state"] == "needs_you")
        buho.seen()
        self.until(lambda: buho.status()["states"][0]["seen"])
        buho.idle()
        self.assertTrue(buho.look(30, 10))
        self.until(lambda: report()["yaw"] > 20)
        with self.assertRaises(BuhoError) as wrong:
            Buho("Re: Your invoice").done()
        self.assertEqual(wrong.exception.about, "source")
        self.assertIn("report", events)


if __name__ == "__main__":
    unittest.main()
