# Simulator

```sh
cargo run --release -p buho -- sim
```

`buho sim` is the daemon with a simulated robot. The behaviour is not imitated: it is `buho-core`, the same code as in the firmware, with the same limits for speed and angle.
The page shows the pose and the pictures that the displays would get, pixel by pixel: two, or one for a [body](../docs/software/bodies.md) with one display. It works offline; everything is inside the program.

What it does not show: weight, the play of the gears, current, how bright an OLED is. The joints follow perfectly.

- `web/` is the page, without a framework or a build step. `gl.js` draws, `body.js` has a simple body of its own for the case that `assets/` is empty.
- `assets/base.stl`, `neck.stl`, `head.stl` (of the body the program was built for) come from `hardware/cad/build.py`, in millimetres, each in the frame of its joint (see "Frames" in [`docs/spec.md`](../docs/spec.md)).
- Where the glass is comes from `[sim]` in `hardware/params.toml`. `scripts/verify.sh` compares it with the CAD.

**Colours.** An STL has none, but a binary STL has two spare bytes per triangle. If bit 15 is set, the page reads them as red, green and blue with 5 bits each, from high to low.
Without it, `base` and `head` are white and `neck` is black.

**The stream** `/v1/sim/ws`, for a page of your own: binary messages, little endian. Byte 0 is `1` (the version), byte 1 has flags (from bit 0: yaw servo on, pitch servo on, asleep, LED, displays on), byte 2 is
the contrast, byte 3 is 0, then yaw and pitch in degrees as 32 bit floats, then 1024 bytes for the left and 1024 for the right display in the layout of
[protocol.md](../docs/software/protocol.md). Text messages are sounds: `{"sound":[[hertz, microseconds, duty in thousandths], ...]}`.

Pictures for the documents: `node scripts/shots.mjs`.
