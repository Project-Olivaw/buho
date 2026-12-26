#!/usr/bin/env python3
"""Shows GitHub Actions of one repository: busy while something runs, then how it ended. With `--reviews`: looks up when somebody asks you for a review.

    python3 integrations/github.py                      the repository of this folder
    python3 integrations/github.py --repo owner/name --branch main --reviews

Uses the `gh` program with your own login; it stores nothing and sends only GET questions. One question every 20 seconds is far below the limits.
"""
import argparse
import json
import subprocess
import sys
import time

from _sdk import Buho, slug

GOOD = {"success", "neutral", "skipped"}
NO_NEWS = {"cancelled", "stale"}


def gh(*args: str):
    """The answer of `gh` as data, or None when it did not work: no network, not signed in."""
    try:
        run = subprocess.run(["gh", *args], capture_output=True, text=True, timeout=30)
    except FileNotFoundError:
        sys.exit("the GitHub program `gh` is missing: https://cli.github.com")
    except subprocess.TimeoutExpired:
        return None
    if run.returncode:
        print(run.stderr.strip()[:300], file=sys.stderr, flush=True)
        return None
    return json.loads(run.stdout or "[]")


class Actions:
    def __init__(self, repo: str, branch: str) -> None:
        self.ask = ["run", "list", "--limit", "20", "--json", "databaseId,status,conclusion"]
        self.ask += ["--repo", repo] if repo else []
        self.ask += ["--branch", branch] if branch else []
        self.name = "github/" + (slug(repo.rsplit("/", 1)[-1]) if repo else "here")
        self.open: set = set()

    def look(self) -> None:
        runs = gh(*self.ask)
        for run in runs or []:
            number, buho = run["databaseId"], Buho(f"{self.name}/{run['databaseId'] % 1_000_000}")
            if run["status"] != "completed":
                if number not in self.open:
                    self.open.add(number)
                    buho.working(icon="gear", ttl_s=6 * 3600)
            elif number in self.open:  # only runs that were seen running: old ones are no news
                self.open.remove(number)
                end = run["conclusion"]
                buho.idle() if end in NO_NEWS else buho.done() if end in GOOD else buho.failed()


class Reviews:
    def __init__(self) -> None:
        self.buho, self.last = Buho("github/reviews"), None

    def look(self) -> None:
        found = gh("search", "prs", "--review-requested=@me", "--state=open", "--limit", "50", "--json", "number")
        if found is None:
            return
        now = len(found)
        if self.last is not None and now > self.last:
            self.buho.message(now, icon="code")
        elif not now and self.last:
            self.buho.idle()
        self.last = now


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--repo", default="", help="owner/name")
    p.add_argument("--branch", default="")
    p.add_argument("--reviews", action="store_true")
    p.add_argument("--every", type=float, default=20, help="seconds")
    a = p.parse_args()
    parts = [Actions(a.repo, a.branch)] + ([Reviews()] if a.reviews else [])
    while True:
        for part in parts:
            part.look()
        time.sleep(a.every)


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass
