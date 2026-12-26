"""Talks to the daemon on this computer."""
from __future__ import annotations

import http.client
import json
import os
import pathlib
import time
from collections.abc import Iterator
from contextlib import contextmanager

DEFAULT_PORT = 47174
POLITE_S = 0.08
"""The rule for every integration: nobody waits for a robot."""


class BuhoError(ValueError):
    """The daemon understood the request and refused it: a mistake in the program. That nobody is there is not an error."""

    def __init__(self, message: str, about: str = "") -> None:
        super().__init__(message)
        self.about = about


class Buho:
    """One source of events, for example `Buho("deploy")`.

    Every method gives True when the daemon took it, and False when there is no daemon or no robot, after 80 ms at most. You can ignore it.

    The name has small letters, digits and `. _ - /`. The part before `/` groups: `clear` with `ci/` forgets everything of `ci/...`.

    `options` of a state: `priority` ("low" moves only the eyes, "high" comes first), `count`, `icon`, and `ttl_s` for `working`.
    """

    def __init__(self, source: str) -> None:
        self.source = source

    def working(self, **options) -> bool:
        """Busy. Ends by itself after `ttl_s`, by default 30 minutes."""
        return self.state("working", **options)

    def needs_you(self, **options) -> bool:
        """A person has to answer. Stays until another state of the same source, or a pat on the head."""
        return self.state("needs_you", **options)

    def done(self, **options) -> bool:
        """Finished well. If `working` lasted less than ten seconds, only the eyes react."""
        return self.state("done", **options)

    def failed(self, **options) -> bool:
        return self.state("failed", **options)

    def message(self, count: int | None = None, **options) -> bool:
        """Something arrived. Send how many, never what."""
        return self.state("message", count=count, **options)

    def idle(self) -> bool:
        """Nothing any more from this source."""
        return self.state("idle")

    def state(self, state: str, **options) -> bool:
        return self.send(_only_set(do="state", state=state, source=self.source, **options))

    @contextmanager
    def during(self, **options) -> Iterator[None]:
        """`with buho.during(): ...` shows that a job runs, then how it ended."""
        self.working(**options)
        try:
            yield
        except BaseException:
            self.failed()
            raise
        self.done()

    def look(self, yaw: float, pitch: float, speed: float | None = None, hold_ms: int | None = None) -> bool:
        """Turns the head, in degrees. Positive yaw is the robot's left, positive pitch is up. The robot keeps its own limits."""
        return self.send(_only_set(do="look", yaw=yaw, pitch=pitch, speed=speed, hold_ms=hold_ms))

    def face(self, face: str, hold_ms: int | None = None) -> bool:
        return self.send(_only_set(do="face", face=face, hold_ms=hold_ms))

    def move(self, move: str, times: int = 1) -> bool:
        return self.send({"do": "move", "move": move, "times": times})

    def sound(self, sound: str) -> bool:
        return self.send({"do": "sound", "sound": sound})

    def show(self, icon: str | None = None, count: int | None = None, text: str | None = None, hold_ms: int | None = None) -> bool:
        """An icon on one eye, a number or up to five characters on the other."""
        return self.send(_only_set(do="show", icon=icon, count=count, text=text, hold_ms=hold_ms))

    def draw(self, left, right=None, hold_ms: int = 4000) -> bool:
        """Your own pictures (`Drawing`) instead of the eyes."""
        return self.send([*left.pages("left"), *(right or left).pages("right"), {"do": "show", "drawing": True, "hold_ms": hold_ms}])

    def seen(self) -> bool:
        """The same as a pat on the head."""
        return self.send({"do": "seen"})

    def stop(self) -> bool:
        """Ends what `look`, `face`, `show`, `draw` and `move` started."""
        return self.send({"do": "stop"})

    def send(self, command: dict | list[dict]) -> bool:
        """Any command of `docs/software/protocol.md`, or up to 32 of them. Raises `BuhoError` only for a mistake in the command."""
        try:
            with _ask("POST", "/v1/do", POLITE_S, json.dumps(command)) as answer:
                status, body = answer.status, json.loads(answer.read())
        except (OSError, http.client.HTTPException, ValueError):
            return False
        if status == 400:
            raise BuhoError(body.get("error", "refused"), body.get("about", ""))
        return status == 200

    def status(self) -> dict | None:
        """How things are now, or None without a daemon."""
        try:
            with _ask("GET", "/v1/status", 3) as answer:
                return json.loads(answer.read()) if answer.status == 200 else None
        except (OSError, http.client.HTTPException, ValueError):
            return None

    def events(self) -> Iterator[dict]:
        """Pats, reports and plugs, for ever: `for e in buho.events(): if e["ev"] == "touch": ...`

        Waits for a daemon that is not there yet, and connects again when it was away.
        """
        while True:
            try:
                with _ask("GET", "/v1/events", None) as answer:
                    if answer.status == 200:
                        for line in answer:
                            yield json.loads(line)
            except (OSError, http.client.HTTPException, ValueError):
                pass  # the daemon stopped; it may come back
            time.sleep(1)


def _only_set(**fields) -> dict:
    return {k: v for k, v in fields.items() if v is not None}


@contextmanager
def _ask(method: str, path: str, seconds: float | None, body: str | None = None) -> Iterator[http.client.HTTPResponse]:
    """The daemon writes its token to a file that only you can read; that is what keeps web pages out."""
    home = os.environ.get("BUHO_HOME") or pathlib.Path.home() / ".config" / "buho"
    token = (pathlib.Path(home) / "token").read_text().strip()
    port = int(os.environ.get("BUHO_PORT") or DEFAULT_PORT)
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=seconds)
    try:
        connection.request(method, path, body, {"Authorization": f"Bearer {token}", "Content-Type": "application/json"})
        yield connection.getresponse()
    finally:
        connection.close()
