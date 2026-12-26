#!/usr/bin/env python3
"""Looks up when the red number on an app's Dock icon grows: Outlook, Teams, Slack, Mail and every other app that has one. Mac only.

    python3 integrations/badges.py                           the known apps, as soon as they run
    python3 integrations/badges.py com.microsoft.Outlook     only this one
    python3 integrations/badges.py --list                    apps that run now, with their numbers

It asks macOS (`lsappinfo`) for the number and nothing else. It cannot see who wrote or what, needs no permission and no password.
The app has to run, and its badge has to be on in System Settings, Notifications.
"""
import argparse
import re
import subprocess
import sys
import time

from _sdk import Buho, slug

KNOWN = {
    "com.microsoft.Outlook": "mail",
    "com.apple.mail": "mail",
    "com.microsoft.teams2": "chat",
    "com.tinyspeck.slackmacgap": "chat",
    "com.apple.MobileSMS": "chat",
    "net.whatsapp.WhatsApp": "chat",
    "com.hnc.Discord": "chat",
}
LABEL = re.compile(r'"StatusLabel"=\{ "label"="([^"]*)"')


def ask(*args: str) -> str:
    return subprocess.run(["lsappinfo", *args], capture_output=True, text=True, timeout=5).stdout


def badge(app: str) -> int:
    """The number on the icon. 0: none, or the app does not run. A dot or a word counts as 1."""
    # `info -only StatusLabel` is the form everybody uses, but on macOS 27.3 it says NULL while `-long` has the label.
    found = LABEL.search(ask("info", "-long", app))
    label = found.group(1) if found else ""
    digits = re.sub(r"\D", "", label)
    return int(digits) if digits else int(bool(label.strip()))


def running() -> list:
    return sorted(set(re.findall(r'bundleID="([^"]+)"', ask("list"))))


class Watch:
    """One app. Reports a number that grows, and forgets when everything is read."""

    def __init__(self, app: str) -> None:
        self.app, self.last = app, badge(app)  # what was already there is no news
        self.icon = KNOWN.get(app, "bell")
        self.buho = Buho("badge/" + slug(app.rsplit(".", 1)[-1]))

    def look(self) -> None:
        now = badge(self.app)
        if now > self.last:
            self.buho.message(now, icon=self.icon)
        elif now == 0 and self.last:
            self.buho.idle()
        self.last = now


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("app", nargs="*", help="bundle identifiers")
    p.add_argument("--every", type=float, default=5, help="seconds")
    p.add_argument("--list", action="store_true")
    a = p.parse_args()
    if sys.platform != "darwin":
        sys.exit("this one reads the Dock of a Mac; see integrations/README.md for other computers")
    if a.list:
        for app in running():
            if not app.startswith("com.apple.") or app in KNOWN:
                print(f"{badge(app):4}  {app}")
        return
    watches = [Watch(app) for app in a.app or KNOWN]
    print("watching " + ", ".join(w.app for w in watches), flush=True)
    while True:
        time.sleep(a.every)
        for w in watches:
            w.look()


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass
