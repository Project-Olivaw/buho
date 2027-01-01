"""python3 -m unittest discover -s integrations/tests: from each integration to the simulated robot. Nothing leaves this computer."""
import subprocess
import time
import unittest

from desk import Desk

GH = """
import json, pathlib, sys
state = pathlib.Path(__file__).with_name("gh.state").read_text()
if sys.argv[1] == "search":
    print(json.dumps([{"number": n} for n in range(state.count("review"))]))
else:
    status, end = ("completed", state.split()[0]) if "ing" not in state.split()[0] else ("in_progress", "")
    print(json.dumps([{"databaseId": 77, "status": status, "conclusion": end}, {"databaseId": 1, "status": "completed", "conclusion": "failure"}]))
"""
LSAPPINFO = """
import pathlib, sys
label = pathlib.Path(__file__).with_name("label").read_text()
if sys.argv[1:3] == ["info", "-long"] and sys.argv[3] == "com.microsoft.Outlook":
    print('"CFBundleName"="Microsoft Outlook"\\n"StatusLabel"=' + ('{ "label"="' + label + '" }' if label else '[ NULL ] '))
"""
PLAYER = """
import pathlib, sys
here = pathlib.Path(__file__)
if here.name == "lsappinfo":
    print('"Spotify" ASN:0x0-0x1c01c: bundleID="com.spotify.client"')
elif "player state" in sys.argv[2]:
    print(here.with_name("song").read_text())
else:
    with here.with_name("orders").open("a") as orders:
        orders.write(sys.argv[2] + "\\n")
"""


class Integrations(Desk):
    def test_template(self) -> None:
        self.integration("template.py", "--below", "1e9")
        self.shows("needs_you", "disk")

    def test_watch(self) -> None:
        source = self.home / "code"
        source.mkdir()
        (source / "exit").write_text("3")
        self.integration("watch.py", "--path", source, "--every", "0.1", "--", "sh", "-c", f"sleep 0.5; exit $(cat {source}/exit)")
        self.shows("working", "watch/sh")
        self.shows("failed", "watch/sh")
        self.shows("idle")
        (source / "exit").write_text("0")
        self.shows("working", "watch/sh")
        self.shows("done", "watch/sh")

    def test_github(self) -> None:
        self.tool("gh", GH)
        now = self.home / "bin/gh.state"
        now.write_text("running")
        self.integration("github.py", "--repo", "someone/project", "--reviews", "--every", "0.2")
        self.shows("working", "github/project/77")
        now.write_text("failure")
        self.shows("failed", "github/project/77")
        now.write_text("failure review")
        self.shows("message", "github/reviews")
        self.assertEqual(self.ask("status")["states"], [], "an old failed run is no news")

    @unittest.skipUnless(__import__("sys").platform == "darwin", "a Mac program")
    def test_badges(self) -> None:
        self.tool("lsappinfo", LSAPPINFO)
        label = self.home / "bin/label"
        label.write_text("4")
        self.integration("badges.py", "com.microsoft.Outlook", "--every", "0.2")
        time.sleep(1)
        self.assertEqual(self.ask("status")["report"]["state"], "idle", "what was there before is no news")
        label.write_text("5")
        self.shows("message", "badge/outlook")

    @unittest.skipUnless(__import__("sys").platform == "darwin", "a Mac program")
    def test_music(self) -> None:
        for name in ("lsappinfo", "osascript"):
            self.tool(name, PLAYER)
        song, orders = self.home / "bin/song", self.home / "bin/orders"
        song.write_text("playing|spotify:track:1")
        self.integration("music.py", "--every", "0.2", "--pat", "next")
        self.wait("a still head", lambda s: not s["report"]["servos"])
        time.sleep(1)
        self.assertFalse(self.ask("status")["report"]["servos"], "what plays already is no news")
        song.write_text("playing|spotify:track:2")
        self.wait("a groove for the new song", lambda s: s["report"]["servos"])
        self.pat()
        self.wait("the next song", lambda _: orders.exists())
        self.assertEqual(orders.read_text(), 'tell application id "com.spotify.client" to next track\n')
        self.ask("do", {"do": "state", "state": "needs_you", "source": "claude/a"})
        self.shows("needs_you", "claude/a")
        self.pat()
        time.sleep(1)
        self.assertEqual(orders.read_text().count("next track"), 1, "a pat that answers a question is not for the music")

    def test_pomodoro(self) -> None:
        run = self.integration("pomodoro.py", "--work", "0.02", "--rest", "0.02", "--rounds", "1", stdin=subprocess.PIPE)
        self.shows("working", "pomodoro")
        self.shows("needs_you", "pomodoro")
        time.sleep(0.3)
        self.assertIsNone(run.poll(), "it waits for the hand")
        self.pat()
        self.assertEqual(run.wait(10), 0)
        run.stdin.close()
        self.shows("done", "pomodoro")


if __name__ == "__main__":
    unittest.main()
