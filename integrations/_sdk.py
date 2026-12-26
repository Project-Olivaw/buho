"""Finds the Python SDK of this repository, so that every integration runs without installing anything. In your own project: `pip install` the SDK
or copy `sdk/python/buho`, and write `from buho import Buho`."""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "sdk" / "python"))

from buho import Buho, BuhoError, Drawing  # noqa: E402, F401


def slug(name: str) -> str:
    """A name as a source may have it: small letters, digits, `. _ -`."""
    return "".join(c if c.isascii() and (c.isalnum() or c in "._-") else "-" for c in name.lower()).strip("-")[:24] or "x"
