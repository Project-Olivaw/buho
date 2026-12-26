"""python3 integrations/tests/slow_test_real_programs.py: the real `claude` program with the plugin, and a real app with a real Dock badge.

`claude` runs with an empty home folder and a stand-in for the API on this computer: no account, no settings of yours, nothing sent, nothing paid.
Parts whose program is missing are skipped, and say so."""
import contextlib
import fcntl
import http.server
import json
import os
import pathlib
import pty
import re
import shutil
import struct
import subprocess
import sys
import termios
import threading
import time
import unittest

from desk import INTEGRATIONS, Desk

CLAUDE = shutil.which("claude")
PLUGIN = INTEGRATIONS / "claude-code/plugin"
PLIST = """<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleIdentifier</key><string>test.buho.badge</string><key>CFBundleName</key><string>BadgeTest</string>
<key>CFBundleExecutable</key><string>BadgeTest</string><key>CFBundlePackageType</key><string>APPL</string></dict></plist>"""


class Api(http.server.BaseHTTPRequestHandler):
    """Answers every question with "ok" after a second and a half. With `tool`, it wants to run a command first."""

    tool = False

    def do_POST(self) -> None:
        asked = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        time.sleep(1.5)
        message = {"id": "msg_1", "type": "message", "role": "assistant", "model": "claude-test", "content": [], "stop_reason": None, "stop_sequence": None,
                   "usage": {"input_tokens": 1, "output_tokens": 1}}
        block, delta, end = {"type": "text", "text": ""}, {"type": "text_delta", "text": "ok"}, "end_turn"
        if self.tool and b'"name":"Bash"' in asked and b"tool_result" not in asked:  # small questions beside the conversation have no tools
            block = {"type": "tool_use", "id": "toolu_1", "name": "Bash", "input": {}}
            delta = {"type": "input_json_delta", "partial_json": json.dumps({"command": "touch SECRET", "description": "SECRET"})}
            end = "tool_use"
        events = [
            {"type": "message_start", "message": message},
            {"type": "content_block_start", "index": 0, "content_block": block},
            {"type": "content_block_delta", "index": 0, "delta": delta},
            {"type": "content_block_stop", "index": 0},
            {"type": "message_delta", "delta": {"stop_reason": end, "stop_sequence": None}, "usage": {"output_tokens": 1}},
            {"type": "message_stop"},
        ]
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.end_headers()
        self.wfile.write("".join(f"event: {e['type']}\ndata: {json.dumps(e)}\n\n" for e in events).encode())

    def log_message(self, *_) -> None:
        pass


class RealPrograms(Desk):
    def api(self, tool: bool) -> None:
        """Starts the stand-in and points `claude` to it, with an empty configuration of its own."""
        api = http.server.ThreadingHTTPServer(("127.0.0.1", 0), type("Api", (Api,), {"tool": tool}))
        threading.Thread(target=api.serve_forever, daemon=True).start()
        self.addCleanup(api.server_close)
        self.addCleanup(api.shutdown)
        self.env |= {
            "ANTHROPIC_BASE_URL": f"http://127.0.0.1:{api.server_port}", "ANTHROPIC_API_KEY": "not-a-key", "CLAUDE_CONFIG_DIR": str(self.home / "claude"),
            "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1", "DISABLE_AUTOUPDATER": "1",
        }
        (self.home / "claude").mkdir()
        (self.home / "claude/.claude.json").write_text(json.dumps({  # as if the first questions had been answered, in this temporary folder
            "hasCompletedOnboarding": True, "theme": "dark", "customApiKeyResponses": {"approved": ["not-a-key"], "rejected": []},
            "projects": {str(self.home): {"hasTrustDialogAccepted": True}},
        }))

    @unittest.skipUnless(CLAUDE, "no `claude` program")
    def test_claude_code_asks_for_a_permission(self) -> None:
        self.api(tool=True)
        terminal, inside = pty.openpty()
        fcntl.ioctl(inside, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
        screen: list = []

        def read() -> None:
            with contextlib.suppress(OSError):  # the program ended
                while data := os.read(terminal, 4096):
                    screen.append(data)

        threading.Thread(target=read, daemon=True).start()
        self.env["TERM"] = "xterm-256color"
        run = self.start(CLAUDE, "--permission-mode", "manual", "--plugin-dir", PLUGIN, "SECRET words", stdin=inside, stdout=inside, stderr=inside, start_new_session=True)
        try:
            self.shows("working", "claude/", 30)
            shown = self.shows("needs_you", "claude/", 12)
            self.assertTrue(shown["source"].endswith("/bash"), shown)
            self.assertNotIn("SECRET", json.dumps(self.ask("status")))
            os.write(terminal, b"\x1b")  # Escape: no. The test never allows anything.
            self.wait("calm after the no", lambda s: not s["report"]["waiting"])
        except AssertionError:
            text = re.sub(r"\x1b\[[0-9;?]*[A-Za-z]|\x1b\][^\x07]*\x07|[\r\x0f]", " ", b"".join(screen).decode(errors="replace"))
            print(re.sub(r"\s+", " ", text)[-2500:])
            raise
        finally:
            run.kill()
            os.close(inside)

    @unittest.skipUnless(CLAUDE, "no `claude` program")
    def test_claude_code_works_and_ends(self) -> None:
        self.api(tool=False)
        run = self.start(CLAUDE, "--plugin-dir", PLUGIN, "-p", "SECRET words", stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        status = self.wait("working", lambda s: s["report"]["state"] == "working" and s["report"]["source"].startswith("claude/"), 30)
        self.assertNotIn("SECRET", json.dumps(status))
        out = run.communicate(timeout=30)[0].decode()
        self.assertEqual((run.returncode, out.strip()), (0, "ok"), out)
        self.wait("the end of working", lambda s: not s["states"])

    @unittest.skipUnless(sys.platform == "darwin" and shutil.which("swiftc"), "needs a Mac with swiftc")
    def test_a_real_badge(self) -> None:
        app = self.home / "BadgeTest.app/Contents"
        (app / "MacOS").mkdir(parents=True)
        (app / "Info.plist").write_text(PLIST)
        subprocess.run(["swiftc", str(pathlib.Path(__file__).with_name("badge_app.swift")), "-o", str(app / "MacOS/BadgeTest")], check=True)
        # `open` hands it to the system, as if a person had started it. It ends by itself.
        subprocess.run(["open", "-g", "-n", str(app.parent), "--args", "-", "2", "3", "-"], check=True)
        time.sleep(1)
        self.integration("badges.py", "test.buho.badge", "--every", "0.3")
        self.shows("message", "badge/badge")
        time.sleep(7)


if __name__ == "__main__":
    unittest.main(verbosity=2)
