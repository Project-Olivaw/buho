<a href="https://github.com/Project-Olivaw"><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/olivaw-lockup-project-dark.png">
  <img src="docs/brand/olivaw-lockup-project-light.png" alt="Project Olivaw" width="300">
</picture></a>

# B.U.H.O.

> **Bench-top USB Head by Olivaw.** *Búho* is Spanish for owl: it turns its head and watches. It sits beside your computer and shows what your programs are doing.
> It looks up when a message arrives, stares at you when something needs an answer, is happy when a long job is done, and sleeps when nothing happens.

![The owl: white body, orange brows, black mechanics](docs/design/img/owl.jpg)

Part of [Project Olivaw](https://github.com/Project-Olivaw) ([brand](https://github.com/Project-Olivaw/.github/blob/main/brand/README.md)).
**Status: designed and simulated. Nothing is printed, flashed or measured.** The software runs today with a simulated robot; the firmware compiles.

Two small servos, two 0.96 inch displays as eyes, one ESP32-S2 board, one USB-C cable. No battery, no Wi-Fi, no account, no cloud. Everything else is 3D printed.

## Try it without a robot

You need [Rust](https://rustup.rs).

```sh
cargo run -p buho -- sim                                   # opens the owl in your browser
cargo run -p buho -- state needs_you --source test         # in a second terminal
cargo run -p buho -- run -- sleep 12                       # busy, then happy
```

Click its head to pat it: that means "seen".

![What it does: calm, busy, needs you, a message, done, failed, asleep](docs/software/img/states.jpg)

## Connect something

| What | How |
| --- | --- |
| Claude Code: works, asks, is done | [`integrations/claude-code`](integrations/claude-code/README.md) |
| Outlook, Teams, Slack or any Mac app with a number on its icon | [`integrations/badges.py`](integrations/README.md). Reads the number, never a message |
| A build, a test, any command | `buho run -- <command>` |
| A new song in Apple Music or Spotify | [`integrations/music.py`](integrations/README.md). Asks whether it plays, never what |
| GitHub Actions, a file that changes, a pomodoro timer | [`integrations/`](integrations/README.md) |
| Your own idea | One line in a shell, or the SDK for [TypeScript](sdk/typescript/README.md) or [Python](sdk/python/README.md). Start from [`template.py`](integrations/template.py) |

Your program says *what happened*, the owl decides how that looks. It is made to be bearable: silent, servos off when it is still, quiet hours, one reaction for the same event.
Programs send that something happened and how many, never the content.

## Build one

1. [Parts](hardware/bom.md), then [print it](hardware/print/PRINT.md): the fit test first.
2. The [assembly manual](docs/manual/README.md), with a picture for every step.
3. [Wiring](docs/software/wiring.md) and [flashing](docs/software/flash.md).

## Where things are

| Path | What |
| --- | --- |
| [`docs/spec.md`](docs/spec.md) | What it is, the decisions, the behaviour rules |
| [`docs/design.md`](docs/design.md) | The three concepts and why the owl |
| [`docs/software/`](docs/software) | [Protocol](docs/software/protocol.md), [daemon](docs/software/api.md), wiring, flashing |
| [`hardware/params.toml`](hardware/params.toml) | Every number, one source of truth |
| [`hardware/cad/`](hardware/cad) | The model in CadQuery, and the [check report](hardware/cad/CHECK_REPORT.md) |
| `crates/`, `firmware/` | Behaviour, protocol, daemon, simulator; the ESP32-S2 firmware |
| [`docs/software/bodies.md`](docs/software/bodies.md) | The same software for another robot: a smaller one with one display and one servo exists |
| `sdk/`, `integrations/` | For your programs |

`scripts/verify.sh` checks everything, `--quick` without the firmware.

## Licence and credit

You may build it, change it, share it and sell it, under the [CERN Open Hardware Licence v2, permissive](LICENSE). In short, the licence itself decides:

- **Keep the credit.** The [`NOTICE`](NOTICE) stays with copies and with changed versions, and you add a line that says what you changed and when.
- **Products too.** Whoever gets a product made from this must be able to find that notice: on the product's page, in its manual or on the box.

The line to copy:

> Based on B.U.H.O. by Juan Manuel Young Hoyos, Project Olivaw: https://github.com/Project-Olivaw/buho

If you post a video or a remix, please put the line where people see it.

## Author

Juan Manuel Young Hoyos · [@Youngermaster](https://github.com/Youngermaster)
