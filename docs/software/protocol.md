# The protocol, version 1

What the computer and the robot say to each other on the USB serial port. One JSON object per line, at most 320 bytes, ASCII, ended by a line feed. You can type it
yourself in any serial terminal. Programs normally do not: they talk to the daemon ([api.md](api.md)), which passes the same objects on.

The code is in `crates/buho-proto`; every line in `fixtures/` is a test for the robot and for both SDKs, and [`fixtures/words.json`](../../fixtures/words.json) has every
name that is allowed.

## From the computer

`do` says what. An `id` (a whole number) is optional and comes back in the answer. Unknown fields are ignored, so that old robots understand new programs.

| Line | Fields | |
| --- | --- | --- |
| `{"do":"hello","v":1}` | `v` | Who are you? The answer is `info` |
| `{"do":"beat"}` | | Sign of life. After 15 s without any line the robot forgets everything and sleeps |
| `{"do":"status"}` | | The answer is `report` |
| `{"do":"state","state":"needs_you","source":"claude/1a2b3c4d"}` | `state`, `source`; optional `priority`, `count`, `icon`, `ttl_s` | **The one that matters.** What a program is doing |
| `{"do":"clear","source":"ci/"}` | optional `source` | Forget a source. With `/` at the end: everything below it. Without `source`: all |
| `{"do":"seen"}` | | The same as a pat |
| `{"do":"look","yaw":40,"pitch":10}` | `yaw`, `pitch` in degrees, one of them is enough; optional `speed` 0.05 to 1, `hold_ms` | Turns the head |
| `{"do":"face","face":"love"}` | `face`; optional `hold_ms` | An expression |
| `{"do":"show","icon":"mail","count":3}` | `icon`, `count`, `text` (up to 5 characters) or `drawing`; optional `hold_ms` | An icon on one eye, a number or text on the other. A robot with one display shows them side by side |
| `{"do":"page","eye":"left","page":0,"data":"..."}` | `eye`, `page` 0 to 7, `data`: 128 bytes in base64 | One strip of an own drawing, see below |
| `{"do":"move","move":"nod","times":2}` | `move`; optional `times` | A move with a name |
| `{"do":"sound","sound":"greeting"}` | `sound` | Only heard when it is not muted |
| `{"do":"mode","mute":false,"still":false,"quiet":false,"bright":60}` | all optional | What is missing stays as it is. The robot starts muted |
| `{"do":"stop"}` | | Ends whatever runs, servos off |
| `{"do":"bench","part":"centre"}` | `part` | Tests one part while you build, until `end` |
| `{"do":"trim","joint":"yaw","deg":-3.5,"save":true}` | `joint`, `deg` -20 to 20; optional `save` | Corrects the middle of a servo |

**States.** `working` is calm and lasts until the next state of the same source, or until `ttl_s` (30 minutes). `needs_you` stays until another state of that source, `clear`, or
a pat; it asks again after 20 s, 1, 3 and 10 minutes, then only the eyes wait. `done`, `failed` and `message` are short reactions and leave nothing behind. `idle` forgets the
source. When several sources want something, `needs_you` wins over `working`, then `priority`, then the older one.

**Never annoying.** The same `message` source within 20 s gives one reaction. A job that ended within 10 s of its `working` moves only the eyes. `priority` `low` always moves
only the eyes. The numbers are in [`hardware/params.toml`](../../hardware/params.toml), section `[behaviour]`.

**Source.** Small letters, digits, `.`, `_`, `-`, `/`, at most 40. The narrow alphabet is on purpose: a subject line does not fit in.

**Angles.** Positive yaw is the robot's own left, positive pitch is up, zero is straight ahead. What is outside the limits goes to the limit, and the answer says `limited`. Speed,
acceleration and the budget for both servos together are limited in the robot, whatever the line says.

**Drawings.** 128 x 64 pixels per eye in eight strips from top to bottom. A byte is eight pixels of one column, the lowest bit on top, the first byte on the left as you look at
the robot. Send the strips that you need, then `{"do":"show","drawing":true}`. The SDKs have a `Drawing` that does this.

## From the robot

| Line | When |
| --- | --- |
| `{"ev":"info","robot":"buho","v":1,"fw":"0.1.0","serial":"a1b2c3","sim":false,"reset":"power","yaw_min":-80.0,...}` | After `hello` and when the port is opened. `reset` is why it started: `power`, `software`, `watchdog`, `brownout`, `other` |
| `{"ev":"ack","id":7}` | A line with an `id` was accepted. `"limited":true`: an angle was moved to its limit |
| `{"ev":"error","id":9,"code":"bad_value","about":"state"}` | Refused, nothing of it was done. Codes: `bad_json`, `unknown_command`, `missing_field`, `bad_value`, `too_long`, `not_there`, `busy` |
| `{"ev":"touch","touch":"pat","seen":2}` | A hand. `pat`: `seen` questions are marked as seen. `hold`: longer than a second |
| `{"ev":"report","state":"needs_you","source":"claude/1a2b3c4d","waiting":1,...}` | When what it shows changes, and after `status` |
| `{"ev":"bench","part":"touch","value":412}` | Readings in bench mode |
| `# INFO left eye: display found` | The log of the firmware. Not JSON, always starts with `# ` |

## Which robot is it

USB vendor and product number are 303a:3001, the ones of Espressif's serial example, and other robots of Project Olivaw have the same. The name is in the USB **serial number**,
the robot's name, a dash and three bytes of the chip's address: `buho-a1b2c3`. The daemon opens no port without a name it knows (`ROBOTS` in `crates/buho-proto`).

**Other robots.** The same lines are spoken by every [body](bodies.md) of this software. `info` says which one it is in `robot`, and what it has: `yaw_min` and
`yaw_max` both zero mean that it cannot turn, `"eye_right":false` that it has one display. Nothing else differs, and a program does not have to look.

## Later versions

New commands and fields can come within version 1: old robots answer `unknown_command` or ignore the field. The number changes only when an old line means something else. The
daemon does not talk to a robot with another number and says so.
