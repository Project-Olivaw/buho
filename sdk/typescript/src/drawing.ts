import type { Command, Eye } from "./protocol.ts";

/** One picture of 128 x 64 pixels for one eye. Column 0 is on the left for a person who looks at the robot. */
export class Drawing {
  static readonly WIDTH = 128;
  static readonly HEIGHT = 64;
  /** Eight strips of 128 columns; each byte is 8 pixels of a column, the lowest bit on top. */
  readonly #strips = new Uint8Array(1024);

  /** Lights a pixel or turns it off. Outside the picture nothing happens. */
  set(x: number, y: number, on = true): this {
    if (Number.isInteger(x) && Number.isInteger(y) && x >= 0 && y >= 0 && x < Drawing.WIDTH && y < Drawing.HEIGHT) {
      const at = (y >> 3) * Drawing.WIDTH + x;
      const bit = 1 << (y & 7);
      const old = this.#strips[at] ?? 0;
      this.#strips[at] = on ? old | bit : old & ~bit;
    }
    return this;
  }

  /** A filled rectangle. */
  rect(x: number, y: number, width: number, height: number, on = true): this {
    for (let dy = 0; dy < height; dy++) for (let dx = 0; dx < width; dx++) this.set(x + dx, y + dy, on);
    return this;
  }

  /** Text pictures are the quickest way to draw: one string per row, everything but space and `.` is lit, each character `scale` pixels wide. */
  static from(rows: readonly string[], scale = 1): Drawing {
    const d = new Drawing();
    const left = Math.floor((Drawing.WIDTH - Math.max(...rows.map((r) => r.length)) * scale) / 2);
    const top = Math.floor((Drawing.HEIGHT - rows.length * scale) / 2);
    rows.forEach((row, y) => [...row].forEach((c, x) => c !== " " && c !== "." && d.rect(left + x * scale, top + y * scale, scale, scale)));
    return d;
  }

  /** The commands that send it to one eye. They show nothing until `show` with `drawing`. */
  pages(eye: Eye): Command[] {
    return Array.from({ length: 8 }, (_, page) => {
      const strip = this.#strips.subarray(page * Drawing.WIDTH, (page + 1) * Drawing.WIDTH);
      return { do: "page", eye, page, data: Buffer.from(strip).toString("base64") };
    });
  }
}
