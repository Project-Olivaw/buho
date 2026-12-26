# Wiring

**Designed, not built yet.** Pins 15, 16, 18, 33 and 35 are used the same way in two other Olivaw robots; 4, 17, 37 and 39 are new here. The numbers
come from `hardware/params.toml`, and the firmware takes them from the same file.

One USB-C cable carries power and data. No battery. The pins are named by the labels printed **on the back** of the S2 Mini. Clones can have another
order, so read the label and do not count pins.

## The pin map

| S2 Mini pin | Goes to | Wire |
| --- | --- | --- |
| `VBUS` (5 V from the cable) | servo rail +, capacitor + | red |
| `GND` | servo rail -, capacitor -, both displays' `GND`, buzzer ground, button | black |
| `3V3` | `VCC` of both displays | purple |
| `16` | **yaw** servo, signal (orange lead) | orange |
| `18` | **pitch** servo, signal (orange lead) | orange |
| `33` | **left** display `SDA` | yellow |
| `35` | **left** display `SCL` | teal |
| `37` | **right** display `SDA` | yellow |
| `39` | **right** display `SCL` | teal |
| `4` | touch: copper tape inside the top of the head, or a button to `GND` | grey |
| `17` | optional buzzer stage | white |
| `15` | nothing: the blue LED on the board | |
| `0` | nothing: the button `0` on the board, for the first flash | |

**Left and right are the robot's own**, as in `left hand`: the left eye is on your right when it looks at you.

## Parts besides the board

| Part | Where | Why |
| --- | --- | --- |
| 1000 uF, 10 V or more, electrolytic | across the servo rail, close to the plugs, **stripe to GND** | A servo that starts pulls a short, large current. Without the capacitor the 5 V dips and the board restarts |
| 100 nF, ceramic (optional) | next to it | Fast spikes |
| 2 x 3-pin and 2 x 4-pin plugs (optional) | servos, displays | So that the head comes off |

The servo's leads: brown is GND, red is 5 V, orange is the signal.

## Wires through the joints

These cross **both** joints, from the base to the head: `3V3`, `GND`, `33`, `35`, `37`, `39` and `4`, seven thin wires. The pitch servo's three wires cross
only the yaw joint if that servo sits in the neck. Leave a loose loop at each joint, long enough for the whole range in `[joints]`.

Keep the touch wire (`4`) away from the servo wires. Its length and place change its reading, so the robot learns its own zero again every time it
starts. Do not hold the head while you plug it in.

## Touch: tape or button

**Tape:** a piece of copper tape of about 30 x 30 mm, flat against the inside of the top of the head, soldered to the wire of pin `4`. Nothing else. The
firmware pulls the pin low, lets the chip's own pull-up charge it and counts how long that takes. A hand near the tape makes it slower.

**Button:** between `4` and `GND`. The firmware sees a pin that never charges and treats it as pressed. No setting to change.

The pinned `esp-hal` has no driver for the ESP32-S2's touch unit, so the firmware does not use it. Pin 4 is one of the touch pins, so a driver can take
over later without new wiring. How well tape works through the printed shell is `[measure]`.

## Displays: why two buses

These 0.96 inch modules all answer at the address 0x3C, and changing it means moving a tiny resistor. The ESP32-S2 has two I2C controllers, so each eye
has its own two wires and no module is changed. Check the order of the pins on yours: `GND VCC SCL SDA` is common, `VCC GND SCL SDA` exists too, and a
swap of the first two destroys the module.

## Buzzer (optional, off by default)

The transistor stage from [olivaw-voice](https://github.com/Project-Olivaw/olivaw-voice/blob/master/docs/02-buzzer.md): pin `17` through 1 kohm to the base of an NPN
transistor, 10 kohm from base to ground, the buzzer with its series resistor between 5 V and the collector, a diode across a magnetic buzzer. Never
connect the buzzer straight to the pin. A robot without it works the same.

## Current

| | Current |
| --- | --- |
| Board, radio off | about 0.10 A `[measure]` |
| Two displays | about 0.04 A `[measure]` |
| Two servos, both blocked | about 1.4 A (datasheet) |
| What the firmware allows both servos in motion | 0.6 A sustained `[design]` |
| What the port gives | USB 2: 0.5 A. USB 3: 0.9 A. A USB-C port: 1.5 A or more in most computers |

The firmware keeps it low: slow ramps, both joints share one speed budget, the servos are switched on one after the other, and off when the head has been still for
0.4 s. If the robot restarts when it moves, `buho status` says `reset: brownout`: use a shorter cable, a port on the computer itself, or check the
capacitor.

## In this order, testing after each step

1. **Board alone.** Flash it (`docs/software/flash.md`). The LED blinks slowly.
2. **Left display**, then the right one. `buho bench eye_left`, `buho bench eye_right`: each shows its own side in words.
3. **Capacitor and yaw servo, horn not mounted.** `buho bench centre` puts the servo in the middle and holds it. Now push the horn on, pointing straight ahead.
4. **Pitch servo**, the same, with the head level.
5. **Limits.** `buho bench yaw` and `buho bench pitch` move slowly from end to end. Watch the wires, and keep a finger near the plug.
6. **Touch.** `buho bench touch` prints the reading. A hand on the head must change it by a clear step.
7. **Buzzer**, if there is one: `buho bench buzzer`.
