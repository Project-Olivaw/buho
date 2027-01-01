"""Puts the firmware on the robot's Lolin S2 Mini. Called by scripts/flash.sh.

The ESP32-S2 has no USB chip of its own beside it: what the computer sees depends on the program that runs.

    303a:3001, serial number buho-...   our firmware: a "1200 baud touch" restarts it into the loader
    303a:3001, another serial number     another robot: never touched
                                         (the name is the one of the body the firmware is built for, docs/software/bodies.md)
    303a:0002                            the loader in the chip's ROM: ready, but it does not say which robot it is
    nothing                              cable without data wires, or a new board: the buttons have to help once

What the first boards of the other robots taught (see lazaro/scripts/flash_s2.py):
  * the flasher stub of espflash runs into a timeout on this chip's ROM USB: --no-stub;
  * the loader answers one espflash command after each restart: so there is exactly one;
  * without the stub the last step may report an error although everything was written: the proof is the robot that answers.

    python flash_s2.py <elf>      install
    python flash_s2.py --check    which boards are there, does ours answer
"""

import json
import os
import pathlib
import re
import subprocess
import sys
import time

import serial
from serial.tools import list_ports



def name():
    """The robot's name, from the numbers of the body the firmware is built for."""
    root = pathlib.Path(__file__).resolve().parents[1]
    text = (root / os.environ.get("BUHO_BODY", "") / "hardware/params.toml").read_text()
    found = re.search(r'^\[robot\].*?^name\s*=\s*"([a-z0-9]+)"', text, re.M | re.S)
    return found[1] if found else sys.exit("hardware/params.toml has no [robot] name")


ROM, OURS = (0x303A, 0x0002), name() + "-"
BUTTONS = """
    Hold the button 0, press RST once, let go of 0.
    Nothing appears? Use a cable that carries data, and a port on the computer itself."""


def say(text):
    print("==> " + text, flush=True)


def ports():
    return [p for p in list_ports.comports() if p.vid == 0x303A and not p.device.startswith("/dev/tty.")]


def in_loader():
    return [p.device for p in ports() if (p.vid, p.pid) == ROM]


def running():
    return next((p.device for p in ports() if (p.serial_number or "").startswith(OURS)), None)


def wait(what, seconds):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        found = what()
        if found:
            return found
        time.sleep(0.25)
    return None


def loader():
    """The port of a board in its loader."""
    ready = in_loader()
    if len(ready) > 1:
        sys.exit("more than one board is in its loader; unplug the ones that are not the desk robot")
    ours = running()
    if ready and ours:
        sys.exit(f"the desk robot runs on {ours}, and another board waits in its loader on {ready[0]}; unplug the other one")
    if ready:
        say(f"a board waits in its loader on {ready[0]}")
        return ready[0]
    if ours:
        say(f"the robot runs on {ours}: restarting it into the loader")
        try:
            touch = serial.Serial(ours, 1200)
            touch.dtr = False
            time.sleep(0.2)
            touch.close()
        except serial.SerialException as e:
            say(f"that did not work ({e}); is `buho daemon` still running?")
        found = wait(in_loader, 10)
        if found:
            return found[0]
    for p in ports():
        say(f"{p.device} is another robot ({p.serial_number or p.product}); it is left alone")
    say("put the board into its loader:" + BUTTONS)
    found = wait(in_loader, 120)
    return found[0] if found else sys.exit("no board in its loader within two minutes")


def flash(elf):
    port = loader()
    time.sleep(0.5)
    say("writing, about a minute; do not press anything")
    run = subprocess.run(
        ["espflash", "flash", "--chip", "esp32s2", "--port", port, "--before", "no-reset", "--after", "no-reset", "--no-stub", elf],
        capture_output=True, text=True)
    out = run.stdout + run.stderr
    if run.returncode and "FlashEnd" not in out:
        print(out[-1500:])
        sys.exit("not written. The loader answers once after each restart: use the buttons and run this again." + BUTTONS)
    say("written; restarting")
    subprocess.run(["espflash", "reset", "--chip", "esp32s2", "--port", port, "--before", "no-reset", "--after", "watchdog-reset"], capture_output=True)
    robot = wait(running, 8)
    if not robot:
        say("press RST once (not 0)")
        robot = wait(running, 90) or sys.exit("the robot does not show up")
    answer(robot)


def answer(port):
    """The proof: it says who it is."""
    time.sleep(1)
    with serial.Serial(port, 115200, timeout=0.2) as s:
        s.write(b'\n{"do":"hello","v":1}\n')
        end = time.monotonic() + 3
        while time.monotonic() < end:
            line = s.readline()
            if line.startswith(b'{"ev":"info"'):
                info = json.loads(line)
                eyes = ", ".join(side for side in ("left", "right") if info[f"eye_{side}"]) or "none"
                return say(f"robot {info['serial']}: firmware {info['fw']}, last start: {info['reset']}, displays that answer: {eyes}")
    sys.exit(f"{port} does not answer")


def check():
    if not ports():
        sys.exit("no board on USB")
    for p in ports():
        if (p.vid, p.pid) == ROM:
            say(f"{p.device}: in its loader, ready")
        elif (p.serial_number or "").startswith(OURS):
            answer(p.device)
        else:
            say(f"{p.device}: another robot, {p.serial_number or p.product}")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    check() if sys.argv[1] == "--check" else flash(sys.argv[1])
