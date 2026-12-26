# Print it

**Sliced, not printed yet.** The robot has not been built.

Open a file in [OrcaSlicer](https://github.com/SoftFever/OrcaSlicer), slice, upload, print. The settings are inside, for a Creality Ender-3 V3 KE with a 0.4 mm nozzle; with another printer, pick yours after opening. Print in the order of the numbers, and never scale a part. Grams and times are the slicer's, supports included.

| Spool | Grams | Beds |
| --- | --- | --- |
| black PLA+ | 88 | 5 |
| black TPU 95A | 6 | 1 |
| orange PLA+ | 19 | 4 |
| white PLA+ | 72 | 1 |
| yellow Matte PLA | 1 | 1 |
| **All** | **185** | **12, 9h 37m** |

## 1 fit test

Print this first and try it on the real parts: one MG90S, its horn, a 623ZZ bearing, an M3 insert, one display. If something does not fit, change the number in [fit] of params.toml, run cad.sh and print.sh, and try again.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [black-pla/01-fit-test.3mf](black-pla/01-fit-test.3mf) | test_servo_horn_insert, test_display_pocket, test_display_window | Olivaw Fit 0.20mm | black PLA+, 12 g | 0h 44m |

## 2 mechanics

Everything that holds something. With this and the grip parts the robot already moves, without armour.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [black-pla/02-mechanics.3mf](black-pla/02-mechanics.3mf) | skull, arm_left, arm_right | Olivaw Fit 0.20mm | black PLA+, 31 g | 2h 01m |
| [black-pla/03-mechanics.3mf](black-pla/03-mechanics.3mf) | bottom_plate, iris, board_clamp | Olivaw Show 0.20mm | black PLA+, 28 g | 1h 01m |
| [black-pla/04-mechanics.3mf](black-pla/04-mechanics.3mf) | turntable | Olivaw Strong 0.20mm | black PLA+, 15 g | 0h 41m |

## 3 grip

TPU: dry the spool first, print slowly.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [black-tpu-95a/05-grip.3mf](black-tpu-95a/05-grip.3mf) | foot_ring, grommet | Olivaw Flex 0.20mm TPU | black TPU 95A, 6 g | 0h 39m |

## 4 white shell

What people see. The base, the head and the front of the face.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [white-pla/06-white-shell.3mf](white-pla/06-white-shell.3mf) | shell, slide_ring, eye_frame, mask, crown, jaw, 2 x ear_disc | Olivaw Show 0.20mm | white PLA+, 72 g | 3h 01m |

## 5 orange

The two half rings hold the turntable down, so print them before you try the yaw joint.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [orange-pla/07-orange.3mf](orange-pla/07-orange.3mf) | feather_2, 2 x ear_cap | Olivaw Fine 0.12mm | orange PLA+, 1 g | 0h 08m |
| [orange-pla/08-orange.3mf](orange-pla/08-orange.3mf) | 2 x retainer, brow_left, brow_right | Olivaw Show 0.20mm | orange PLA+, 14 g | 0h 34m |

## 6 orange with black tips

The printer stops once for black. Purge until no orange is left.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [orange-pla/09-orange-with-black-tips-pause-for-black.3mf](orange-pla/09-orange-with-black-tips-pause-for-black.3mf) | breast, name_plate **The printer pauses at 2.0 mm: change to black, then resume.** | Olivaw Show 0.20mm | orange PLA+, 2 g | 0h 05m |
| [orange-pla/10-orange-with-black-tips-pause-for-black.3mf](orange-pla/10-orange-with-black-tips-pause-for-black.3mf) | 5 x toe **The printer pauses at 8.0 mm: change to black, then resume.** | Olivaw Show 0.20mm | orange PLA+, 3 g | 0h 13m |

## 7 small black

Thin parts, thin layers.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [black-pla/11-small-black.3mf](black-pla/11-small-black.3mf) | tuft_left, tuft_right, feather_1, feather_3 | Olivaw Fine 0.12mm | black PLA+, 2 g | 0h 19m |

## 8 yellow

The beak. Any warm colour will do.

| File | Parts | Preset | Plastic | Time |
| --- | --- | --- | --- | --- |
| [yellow-matte-pla/12-yellow.3mf](yellow-matte-pla/12-yellow.3mf) | beak | Olivaw Fine 0.12mm | yellow Matte PLA, 1 g | 0h 11m |

## Notes

- `test_servo_horn_insert`: test piece: servo opening, horn pocket, bearing seat, insert holes lying and standing.
- `test_display_pocket`: test piece: one display must drop in, glass up.
- `test_display_window`: test piece: lay it on the glass, the whole picture must show.
- `skull`: prints on the face that looks forward.
- `arm_left`: the one with the long pocket for the servo horn.
- `arm_right`: the one with the round seat for the bearing.
- `shell`: prints with the roof on the bed. No supports.
- `slide_ring`: the turntable slides on it: print it flat and clean, no glue on its upper face.
- `crown`: prints upside down. No supports.
- `retainer`: prints upside down: the screw recesses lie on the bed.
- `name_plate`: the raised letters are the black layers above 2.0 mm.

Made by `olivaw_print/make.py` from [print.toml](print.toml): edit that, then run `./print.sh`. To have the presets in your own OrcaSlicer: close it, then `python3 olivaw_print/orca.py install` (Python 3.11 or newer).
