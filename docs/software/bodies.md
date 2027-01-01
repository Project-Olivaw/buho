# Bodies: one software, more than one robot

The mind (`crates/buho-core`), the protocol, the firmware, the program on the computer, both SDKs and every integration do not belong to one robot. They belong
to a **body**: a folder with two things in it.

| In the folder | What |
| --- | --- |
| `hardware/params.toml` | Every number of that robot, with the same sections and names as [ours](../../hardware/params.toml) |
| `sim/assets/base.stl`, `neck.stl`, `head.stl` | Its shape for the simulator, in the frames of [`docs/spec.md`](../spec.md). Optional: without them the page draws a simple body |

This repository is the body of B.U.H.O. itself. The software is built for another one with the environment variable `BUHO_BODY`, the folder's path from the
root of this repository, or an absolute one:

```sh
BUHO_BODY=../vigia cargo run --release -p buho -- sim        # the simulator of that robot
BUHO_BODY=../vigia scripts/flash.sh                          # its firmware
BUHO_BODY=../vigia cargo test                                # the same tests, with its numbers
```

`scripts/verify.sh` runs the lints, the tests and the firmware build for every body it finds beside this repository. `node scripts/shots.mjs` with the same
variable takes that robot's pictures from its simulator, into its own `docs/software/img/`.

## What a body may change

| In `params.toml` | The software then |
| --- | --- |
| `[robot] name` | Says that name in `info` and puts it at the start of the USB serial number. Small letters, at most 8. A new name also goes into `ROBOTS` in `crates/buho-proto/src/lib.rs`: the daemon opens no port of a name it does not know |
| `[displays] count = 1` | Draws both eyes on the one display (the left one's pins). An icon and a number share it: the icon on the left, the number beside it. `info` says `"eye_right":false`. The second display is never touched |
| `[joints] yaw_min_deg = 0` and `yaw_max_deg = 0` | Has no yaw joint. A `look` with a yaw is moved to zero and answered with `"limited":true`. Every move with a name still plays: what it would do sideways becomes a smaller nod, so "no" is a low double nod and not nothing. The yaw servo's pin never gets a signal |
| `[sim] view_reach_mm`, `view_aim_z_mm` | Puts the camera of the simulator page that far away and lets it look at that height, so a small robot fills the picture like a large one |
| every other number | Uses it: limits, speeds, attitudes, cooldowns, pins |

What a body cannot change is what the states mean and how the robot behaves. That is the point: a program written for one robot works with the other, and a
person who knows one can read the other.

## The bodies there are

| Robot | Folder | Joints | Displays |
| --- | --- | --- | --- |
| B.U.H.O. | this repository | yaw and pitch | two, one for each eye |
| V.I.G.Í.A. (a working name) | [`Project-Olivaw/vigia`](https://github.com/Project-Olivaw/vigia) | pitch | one, with both eyes |

The daemon talks to either robot without being built again: the choice of a body matters for the firmware, the simulator and the tests. The simulator is one
robot at a time, the one it was built for.

Both robots have been simulated. Neither has been built yet.
