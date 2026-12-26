"""A simulated robot with its daemon, in a folder and on a port of its own. Your settings, your daemon and your robot are not touched."""
import json
import os
import pathlib
import socket
import subprocess
import sys
import tempfile
import time
import unittest
import urllib.request

INTEGRATIONS = pathlib.Path(__file__).resolve().parents[1]
ROOT = INTEGRATIONS.parent
PROGRAM = pathlib.Path(os.environ.get("BUHO_BIN") or ROOT / "target/debug/buho")


@unittest.skipUnless(PROGRAM.exists(), f"no {PROGRAM}: cargo build")
class Desk(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory(prefix="buho-test-")
        self.addCleanup(folder.cleanup)
        self.home = pathlib.Path(folder.name).resolve()
        (self.home / "bin").mkdir()
        with socket.create_server(("127.0.0.1", 0)) as s:
            self.port = s.getsockname()[1]
        self.env = {
            "HOME": str(self.home), "BUHO_HOME": str(self.home / "buho"), "BUHO_PORT": str(self.port), "PYTHONDONTWRITEBYTECODE": "1",
            "PATH": os.pathsep.join([str(self.home / "bin"), str(PROGRAM.parent), os.environ["PATH"]]), "TMPDIR": folder.name,
        }
        self.start(PROGRAM, "sim", "--no-open")
        self.wait("the robot", lambda s: s["report"])

    def start(self, *command, **more) -> subprocess.Popen:
        quiet = {"stdin": subprocess.DEVNULL, "stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL, "env": self.env, "cwd": self.home}
        process = subprocess.Popen([str(c) for c in command], **{**quiet, **more})
        self.addCleanup(process.wait)
        self.addCleanup(process.kill)
        return process

    def integration(self, name: str, *args, **more) -> subprocess.Popen:
        return self.start(sys.executable, INTEGRATIONS / name, *args, **more)

    def tool(self, name: str, python: str) -> None:
        """A stand-in for a program on the PATH."""
        path = self.home / "bin" / name
        path.write_text(f"#!{sys.executable}\n{python}")
        path.chmod(0o755)

    def ask(self, path: str, body=None) -> dict:
        token = (self.home / "buho/token").read_text().strip()
        data = None if body is None else json.dumps(body).encode()
        headers = {"Authorization": f"Bearer {token}", "Content-Type": "application/json"}
        with urllib.request.urlopen(urllib.request.Request(f"http://127.0.0.1:{self.port}/v1/{path}", data, headers), timeout=3) as r:
            return json.load(r)

    def wait(self, what: str, ok, seconds: float = 15) -> dict:
        end, status = time.monotonic() + seconds, None
        while time.monotonic() < end:
            try:
                status = self.ask("status")
                if ok(status):
                    return status
            except OSError:
                pass  # it starts
            time.sleep(0.04)
        self.fail(f"{what} did not happen: {json.dumps(status, indent=1)}")

    def shows(self, state: str, source: str = "", seconds: float = 15) -> dict:
        """Waits until the robot shows this state of this source."""
        def ok(s) -> bool:
            return s["report"]["state"] == state and s["report"].get("source", "").startswith(source)
        return self.wait(f"{state} from {source or 'anybody'}", ok, seconds)["report"]

    def pat(self) -> None:
        self.ask("sim/touch", {"down": True})
        time.sleep(0.2)
        self.ask("sim/touch", {"down": False})
