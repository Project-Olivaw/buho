#!/usr/bin/env python3
"""25 minutes of work, 5 minutes of break. The robot keeps the time and works beside you; when the time is over it asks, and a pat on its head
starts the next part. Without a robot: the Enter key.

    python3 integrations/pomodoro.py
    python3 integrations/pomodoro.py --work 50 --rest 10
"""
import argparse
import queue
import sys
import threading
import time

from _sdk import Buho

buho = Buho("pomodoro")
go: queue.Queue = queue.Queue()


def listen_to_pats() -> None:
    for event in buho.events():
        if event["ev"] == "touch":
            go.put("pat")


def listen_to_enter() -> None:
    for _ in sys.stdin:
        go.put("enter")


def part(name: str, icon: str, minutes: float) -> None:
    """Runs to its end, and shows the rest every five minutes and in the last one."""
    end = time.monotonic() + minutes * 60
    print(f"{name}: {minutes:g} minutes", flush=True)
    buho.working(icon=icon, ttl_s=int(minutes * 60) + 60)
    marks = [m for m in range(5, int(minutes), 5)] + [1]
    while (left := end - time.monotonic()) > 0:
        if marks and left <= max(marks) * 60:
            m = max(marks)
            marks.remove(m)
            if m < minutes:
                buho.show(icon="clock", text=f"{m}:00", hold_ms=3000)
        time.sleep(min(1, left))


def wait() -> None:
    """Until a hand or a key."""
    while not go.empty():
        go.get()
    print("pat its head, or press Enter", flush=True)
    go.get()
    buho.idle()


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--work", type=float, default=25, help="minutes")
    p.add_argument("--rest", type=float, default=5, help="minutes")
    p.add_argument("--rounds", type=int, default=0, help="0: until Ctrl C")
    a = p.parse_args()
    for listener in (listen_to_pats, listen_to_enter):
        threading.Thread(target=listener, daemon=True).start()
    done = 0
    while not a.rounds or done < a.rounds:
        part("work", "clock", a.work)
        buho.needs_you(icon="cup")
        wait()
        part("break", "cup", a.rest)
        done += 1
        if done != a.rounds:
            buho.needs_you(icon="clock")
            wait()
    buho.done()


if __name__ == "__main__":
    try:
        main()
    except KeyboardInterrupt:
        buho.idle()
