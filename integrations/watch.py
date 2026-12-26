#!/usr/bin/env python3
"""Runs your tests or your build again whenever a file changes, and the robot shows how it went.

    python3 integrations/watch.py -- cargo test
    python3 integrations/watch.py --path src --path test -- pnpm test

For one run only there is `buho run -- cargo test`.
"""
import argparse
import os
import subprocess
import sys
import time

from _sdk import Buho, slug

SKIP = {".git", "node_modules", "target", "dist", "build", "__pycache__", ".venv", ".next", "coverage"}


def newest(paths: list) -> tuple:
    """Changes when a file is written, added or removed."""
    count, latest = 0, 0
    for path in paths:
        for folder, folders, files in os.walk(path):
            folders[:] = [f for f in folders if f not in SKIP and not f.startswith(".")]
            for name in files:
                try:
                    latest = max(latest, os.stat(os.path.join(folder, name)).st_mtime_ns)
                    count += 1
                except OSError:
                    pass  # gone in between
    return count, latest


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--path", action="append", help="folder to watch, more than once if you like; default: this one")
    p.add_argument("--every", type=float, default=1, help="seconds between two looks at the files")
    p.add_argument("--once", action="store_true", help="stop after the first run")
    p.add_argument("command", nargs="+")
    a = p.parse_args()
    paths = a.path or ["."]
    buho = Buho("watch/" + slug(os.path.basename(a.command[0])))
    while True:
        buho.working()
        code = subprocess.run(a.command).returncode
        buho.failed() if code else buho.done()
        print(f"--- {'failed, exit code ' + str(code) if code else 'ok'}; waiting for a change", flush=True)
        if a.once:
            sys.exit(code)
        seen = newest(paths)  # after the run, because many commands write files themselves; an edit during a run is not noticed
        while newest(paths) == seen:
            time.sleep(a.every)
        time.sleep(0.2)  # editors write in several steps


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass
