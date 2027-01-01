# Firmware

> **Designed, compiled, not flashed.** It builds for the ESP32-S2, and the part that decides what the robot does is the same code as in the simulator. No board has run it yet.
> Numbers with `[measure]` in `params.toml` have to be checked on the bench.

## Once

```sh
cargo install espup espflash --locked
espup install                 # Rust for the Xtensa processor, about 2 GB
```

## Put it on the board

```sh
scripts/flash.sh              # builds, restarts the robot into its loader, writes, asks who it is
scripts/flash.sh --check      # only: is it there, does it answer
```

The first time on a new board the buttons have to help: hold **0**, press **RST**, let go of **0**. Later the script does it over USB. Stop `buho daemon` before, it holds the
port. Boards of other robots are never touched: the script looks for the serial number that starts with the robot's own name,
`buho-...` here, and the name of [another body](bodies.md) when it is built for one.

## The first ten minutes, one part at a time

Do this **before** the horns are pushed on, with the wiring of [wiring.md](wiring.md). In one terminal `buho daemon`, in another:

| | Command | What should happen |
| --- | --- | --- |
| 1 | `buho status` | Serial number, firmware, and the displays that answer |
| 2 | `buho bench eye_left`, then `eye_right` | The display on the robot's own left (then right) shows its side. The wrong one: swap the two plugs |
| 3 | `buho bench centre` | Both servos go to the middle and hold. **Now push the horns on**, head straight ahead and level |
| 4 | `buho bench yaw` | Slowly to the robot's left, then right. The other way round: `yaw_sign = -1.0` in `params.toml`, build again |
| 5 | `buho bench pitch` | Slowly up, then down. The same with `pitch_sign` |
| 6 | `buho trim yaw 2.5` | A horn fits only in steps, so the middle is a little off. Try numbers, then once more with `--save` |
| 7 | `buho bench touch` and `buho events` | The number grows when a hand is near |
| 8 | `buho bench buzzer` | A greeting, if there is a buzzer |
| 9 | `buho bench end` | Awake |

## When something is wrong

- **`reset: brownout` in `buho status`:** the 5 V went down when a servo started. A short, thick cable, a port on the computer itself, and the capacitor from wiring.md.
- **The robot restarts, `reset: watchdog`:** a mistake in the firmware. A program that hangs is restarted after 3 s, and the servos let go.
- **It does not appear on USB:** many cables only charge. Then the buttons, as for a new board.
- **The log:** `buho daemon` prints it on lines that begin with `robot:`.

## How it is built

`firmware/` has only wires: less than 900 lines. Lines and touch go into `buho-core`, pulses and pictures come out. The control runs every 20 ms in an interrupt, because this chip
calculates with floats in software and a slow picture must not make the head jerk. The displays draw when nothing else runs and send only the columns that changed. How many
pictures a second that gives is printed in the log every five minutes; it has not been measured.

The `esp-*` crates are one pinned set, the same as in `lazaro`. `scripts/firmware.sh build --release` is `cargo` with the toolchain and a memory limit.
