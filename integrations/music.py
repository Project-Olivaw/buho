#!/usr/bin/env python3
"""A note on its face and a short groove when music starts and at every new song, in Apple Music or Spotify. Mac only.

    python3 integrations/music.py                 every new song
    python3 integrations/music.py --calm          the note only, the head stays still
    python3 integrations/music.py --pat pause     a pat on its head pauses and plays again (`--pat next`: the next song)

It asks the app whether it plays and for the number of the song, because that is how it notices a new one. The number stays in this program:
it never asks for a title or an artist, and nothing leaves this computer. No account and no key. An app that does not run is left alone.
The first time, macOS asks whether your terminal may control Music or Spotify; without a yes this cannot work.
"""
import argparse
import subprocess
import sys
import threading
import time

from _sdk import Buho
from badges import running

# The app, and what it calls the number of a song.
APPS = {"com.apple.Music": "persistent ID", "com.spotify.client": "id"}
ASK = """tell application id "{app}"
    set now to player state as text
    try
        set song to {number} of current track as text
    on error
        set song to ""
    end try
    return now & "|" & song
end tell"""
ORDERS = {"pause": "playpause", "next": "next track"}
REFUSED = "-1743"  # macOS: this program may not talk to that app
SHOW_MS = 2500


class Player:
    """What plays, and in which app, so that a pat has somebody to tell."""

    def __init__(self) -> None:
        self.app, self.refused = "", set()

    def tell(self, app: str, words: str) -> str:
        """What the app answers, or nothing."""
        script = words if words.startswith("tell ") else f'tell application id "{app}" to {words}'
        try:
            done = subprocess.run(["osascript", "-e", script], capture_output=True, text=True, timeout=5)
        except (OSError, subprocess.TimeoutExpired):
            return ""
        if REFUSED in done.stderr and app not in self.refused:
            self.refused.add(app)
            print(f"macOS does not let this terminal ask {app}: System Settings, Privacy & Security, Automation", flush=True)
        return done.stdout.strip()

    def song(self) -> str:
        """Different for every song, and empty when nothing plays."""
        up = set(running())
        for app, number in APPS.items():
            if app not in up:
                continue
            state, _, song = self.tell(app, ASK.format(app=app, number=number)).partition("|")
            if state == "playing":
                self.app = app
                return f"{app} {song}"
            if state == "paused":
                self.app = self.app or app
        return ""


def listen_to_pats(buho: Buho, player: Player, order: str) -> None:
    for event in buho.events():
        # A pat that answered a question of another program was not meant for the music.
        if event.get("ev") == "touch" and event.get("touch") == "pat" and not event.get("seen") and player.app:
            player.tell(player.app, ORDERS[order])


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--calm", action="store_true", help="the note only")
    p.add_argument("--pat", choices=sorted(ORDERS), help="what a pat on its head does")
    p.add_argument("--every", type=float, default=2, help="seconds")
    a = p.parse_args()
    if sys.platform != "darwin":
        sys.exit("this one asks the music apps of a Mac")
    buho, player = Buho("music"), Player()
    if a.pat:
        threading.Thread(target=listen_to_pats, args=(buho, player, a.pat), daemon=True).start()
    was = player.song()  # what plays already is no news
    while True:
        time.sleep(a.every)
        now = player.song()
        if now and now != was:
            buho.show(icon="note", hold_ms=SHOW_MS)
            if not a.calm:
                buho.move("groove")
        was = now


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass
