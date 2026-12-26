#!/usr/bin/env python3
"""TEMPLATE for a new integration: copy it, change `look()`, done. As it is, it watches how much space is left on the disk.

    python3 integrations/template.py --below 20

The four rules (docs/spec.md):
  1. Report what happened, not how it should look: `working`, `needs_you`, `done`, `failed`, `message`, `idle`.
  2. Report changes, not the same thing every few seconds.
  3. Never send content: no names of people, no subjects, no text. How many is fine.
  4. Take back a `needs_you` when it is over: `idle()`. And never wait for the robot: the SDK does not, so do not add it.
"""
import argparse
import shutil
import time

from _sdk import Buho


def look(below_gb: float) -> bool:
    """True when a person has to do something."""
    return shutil.disk_usage("/").free < below_gb * 1e9


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--below", type=float, default=20, help="GB")
    p.add_argument("--every", type=float, default=60, help="seconds")
    a = p.parse_args()
    buho, was = Buho("disk"), False
    while True:
        now = look(a.below)
        if now != was:
            buho.needs_you(icon="bell") if now else buho.idle()
        was = now
        time.sleep(a.every)


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        pass
