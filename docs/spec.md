# The spec: what this robot is, and who owns what

**B.U.H.O.**, Bench-top USB Head by Olivaw, chosen on 25 December 2026 together with the owl design. *Búho* is Spanish for owl. In code, commands and folders it
is `buho`.

## What it is

A small robot head that sits beside a computer and turns software events into body language. It looks up when a message arrives, stares at you when
something needs an answer, does a short happy move when a long job is done, and sleeps when nothing happens. One USB-C cable gives it power and
data. No battery, no Wi-Fi, no cloud. Everything except servos, displays, board and screws is printed.

It is a platform: any program can move it with one line, and people can write integrations before they have built one, because the simulator runs
the same code as the robot.

## Decisions

| | Decision | Why |
| --- | --- | --- |
| Joints | 2 x MG90S: `yaw` (the head turns) and `pitch` (it nods) | Exactly the two spares on the bench. Looking at you, looking away, nodding and shaking the head need no more |
| Face | 2 x SSD1306 0.96 inch, one per eye, each on its own I2C bus | Exactly the two spare displays. Two buses, because these modules share the address 0x3C. For a few seconds the eyes can show an icon and a number |
| Board | Lolin S2 Mini, native USB serial | On the bench, one cable, same esp-hal set as `lazaro` |
| Power | From the USB port only | See the budget in `hardware/params.toml`. Never both servos at full effort, slow ramps, servos off when still |
| Silence | The head is balanced on its pitch axis, so it stays where it is with the servos off | A servo that hums on a desk all day gets unplugged |
| Sound | Optional passive buzzer, **off by default** | Offices. `olivaw-voice` has the sounds |
| Touch | A pat on the head means "seen": copper tape inside the shell on an ESP32-S2 touch pin. Fallback: a button | No extra part to buy |
| Computer side | One small daemon owns the serial port; everything else talks to it on localhost | Claude, mail and your own script can all use the robot at once |
| Languages | Rust for firmware, daemon, CLI and simulator, sharing one protocol crate. SDKs in TypeScript (strict) and Python (standard library only) | One source of truth for the messages, one binary to install |

## Behaviour rules

1. **Meaning first.** Programs report a *state* (`working`, `needs_you`, `done`, `failed`, `message`, `idle`) with a source and a priority. The robot decides how that
   looks. Raw control (angles, faces, drawings, moves) exists too, for people who want to play.
2. **`needs_you` stays** until it is resolved or patted. Everything else is short. `done` lasts seconds, then the robot is calm again.
3. **It must never be annoying.** Same event twice in a short time: one reaction. Quiet hours, mute, and a "displays only" mode.
4. **It never blocks anybody.** An integration that cannot reach the daemon gives up silently in under 100 ms.
5. **It fails calm.** No message from the computer: it falls asleep, servos off. Bad message: ignored and reported, never a jump.
6. **The limits live in the robot.** Angles, speed and current are limited in the firmware, whatever the computer asks.

## Privacy and safety

- The daemon listens on 127.0.0.1 only, and a web page must not be able to drive it: token in a file only the user can read, Host and Origin checked.
- Integrations send *that* something happened and how many, never the content. No subject, sender or prompt text by default, none in any log.
- Mail: the default is the app's badge number on the Mac (`lsappinfo`, no permission needed, reads no mail, works for Outlook, Teams, Slack and others).
  Signing in to a company mailbox is documented as an option that needs the employer's rules, never the default.

## The two halves

| Half | Owns | Gives the other |
| --- | --- | --- |
| **Body** | `hardware/` except `[pins]` and `[motion]` speeds in `params.toml`, `docs/manual/`, `docs/design.md`, `docs/design/` | Joint limits after the collision check (`[joints]`), three meshes in `sim/assets/`: `base.stl`, `neck.stl`, `head.stl`, in millimetres, each in its own joint frame |
| **Brain** | `Cargo.toml`, `crates/`, `firmware/`, `sdk/`, `integrations/`, `sim/` except `sim/assets/`, `docs/software/`, `scripts/`, `[pins]` and `[motion]` in `params.toml` | The pin map with the wiring the manual draws, in `docs/software/wiring.md` |
| **Lead** | This file, `README.md`, `CLAUDE.md`, commits | |

**Frames.** x forward (where the face looks), y left, z up, millimetres. `base`: origin on the desk under the yaw axis. `neck`: origin on the yaw axis at the height of
the pitch axis; turns with yaw. `head`: same origin; turns with pitch. Positive yaw looks left, positive pitch looks up. Zero is straight ahead.
`joints.pitch_axis_z_mm` is the height of that origin over the desk.

**Truth.** Numbers live in `hardware/params.toml` and nowhere else, tagged `[design]`, `[measure]` (typical, to be checked on the real part) or `[owned]`. Nothing here has been
printed, flashed or seen. Simulated is not built: every document says which it is.
