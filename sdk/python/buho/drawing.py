"""Own pictures for the eyes."""
from __future__ import annotations

import base64


class Drawing:
    """One picture of 128 x 64 pixels for one eye. Column 0 is on the left for a person who looks at the robot."""

    WIDTH, HEIGHT = 128, 64

    def __init__(self) -> None:
        self._strips = bytearray(1024)  # eight strips of 128 columns; a byte is 8 pixels of a column, the lowest bit on top

    def set(self, x: int, y: int, on: bool = True) -> Drawing:
        """Lights a pixel or turns it off. Outside the picture nothing happens."""
        if 0 <= x < self.WIDTH and 0 <= y < self.HEIGHT:
            at, bit = (y >> 3) * self.WIDTH + x, 1 << (y & 7)
            self._strips[at] = self._strips[at] | bit if on else self._strips[at] & ~bit
        return self

    def rect(self, x: int, y: int, width: int, height: int, on: bool = True) -> Drawing:
        """A filled rectangle."""
        for dy in range(height):
            for dx in range(width):
                self.set(x + dx, y + dy, on)
        return self

    @classmethod
    def of(cls, *rows: str, scale: int = 1) -> Drawing:
        """The quickest way to draw: one string per row, everything but space and `.` is lit, each character `scale` pixels wide. In the middle."""
        d = cls()
        left, top = (cls.WIDTH - max(map(len, rows)) * scale) // 2, (cls.HEIGHT - len(rows) * scale) // 2
        for y, row in enumerate(rows):
            for x, c in enumerate(row):
                if c not in " .":
                    d.rect(left + x * scale, top + y * scale, scale, scale)
        return d

    def pages(self, eye: str) -> list[dict]:
        """The commands that send it to the `left` or `right` eye. They show nothing until `show` with `drawing`."""
        strips = (self._strips[i : i + self.WIDTH] for i in range(0, 1024, self.WIDTH))
        return [{"do": "page", "eye": eye, "page": n, "data": base64.b64encode(s).decode()} for n, s in enumerate(strips)]
