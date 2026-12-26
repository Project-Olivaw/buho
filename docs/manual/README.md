# B.U.H.O.: assembly manual

**Juan Manuel Young Hoyos** · [@Youngermaster](https://github.com/Youngermaster) · Project Olivaw

[This robot](https://github.com/Project-Olivaw/buho) · [Project Olivaw](https://github.com/Project-Olivaw)

PDF version: [buho-assembly-manual.pdf](buho-assembly-manual.pdf)

<p align="center"><img src="img/hero.png" width="640"></p>

Two small servos, two 0.96 inch displays and an ESP32-S2 board in a printed owl of 123 mm. One USB-C cable, no battery. 36 printed pieces, 21 M3 screws, 21 heat-set inserts, one ball bearing. The robot in these pictures has not been built yet: the manual is drawn from the CAD, so the first build finds its mistakes on paper.

> **Warning.** **This robot has not been built.** Every picture is drawn from the CAD and every step is the plan, not a record. Print the fit test first, and expect to correct this manual.

## How this manual works

A fit test, then five small builds. Do them in this order.

<p align="center"><img src="img/map.png" width="62%"></p>

|  | Build | What you make |
| --- | --- | --- |
| **T** | Fit test | one 44 minute print that proves the servo, horn, bearing, insert and display fit |
| **A** | Inserts | 21 heat-set inserts in four printed parts |
| **B** | Base | the yaw servo and a turntable that carries the head |
| **C** | Head | the pitch servo, two displays and the face |
| **D** | Neck | two arms that hold the head |
| **E** | Wires and closing | board, ballast, toes, crown, first movement |

In every picture the **coloured** parts are the ones you add in that step. **Pale** parts are already there. A blue arrow shows the way a part goes on. **Left and right are the robot's own**: its left eye is on your right when it looks at you.

Screws are colour-coded by length in the pictures (real ones are all the same colour):

| Screw | Colour in the pictures |
| --- | --- |
| M3 x 8 | blue |
| M3 x 10 | purple |
| M3 x 16 | yellow |

Yellow cylinders are heat-set inserts, light grey discs are washers.

## Parts

Printed parts, with the number you need. White, orange and black PLA+, one small yellow piece, black TPU for the foot ring and the grommet. Files, order and times: [`hardware/print/PRINT.md`](../../hardware/print/PRINT.md). Nothing needs supports.

| <img src="img/part-shell.png" width="150"> | <img src="img/part-bottom.png" width="150"> | <img src="img/part-foot.png" width="150"> | <img src="img/part-slide.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **1 x** shell | **1 x** bottom plate | **1 x** foot ring | **1 x** slide ring |

| <img src="img/part-retainer.png" width="150"> | <img src="img/part-turntable.png" width="150"> | <img src="img/part-grommet.png" width="150"> | <img src="img/part-clamp.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **2 x** half ring | **1 x** turntable | **1 x** wire grommet | **1 x** board clamp |

| <img src="img/part-breast.png" width="150"> | <img src="img/part-toe.png" width="150"> | <img src="img/part-nameplate.png" width="150"> | <img src="img/part-armL.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **1 x** breast plate | **5 x** toe | **1 x** name plate | **1 x** left arm |

| <img src="img/part-armR.png" width="150"> | <img src="img/part-ear.png" width="150"> | <img src="img/part-skull.png" width="150"> | <img src="img/part-frame.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **1 x** right arm | **2 x** ear, disc and cap | **1 x** skull | **1 x** eye frame |

| <img src="img/part-iris.png" width="150"> | <img src="img/part-mask.png" width="150"> | <img src="img/part-beak.png" width="150"> | <img src="img/part-brow.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **1 x** iris plate | **1 x** mask | **1 x** beak | **2 x** brow and tuft |

| <img src="img/part-crown.png" width="150"> | <img src="img/part-jaw.png" width="150"> | <img src="img/part-feather.png" width="150"> |
| :---: | :---: | :---: |
| **1 x** crown | **1 x** jaw | **3 x** feather plates |


Bought parts. What must be bought and what else would work: [`hardware/bom.md`](../../hardware/bom.md).

| <img src="img/part-servo.png" width="150"> | <img src="img/part-horn.png" width="150"> | <img src="img/part-display.png" width="150"> | <img src="img/part-board.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **2 x** MG90S servo | **2 x** single-arm horn | **2 x** 0.96 inch display | **1 x** Lolin S2 Mini |

| <img src="img/part-bearing.png" width="150"> | <img src="img/part-cap.png" width="150"> | <img src="img/part-m2.png" width="150"> | <img src="img/part-coin.png" width="150"> |
| :---: | :---: | :---: | :---: |
| **1 x** 623ZZ bearing | **1 x** 1000 uF capacitor | **4 x** servo screw | **1 x** coins |


| Hardware | Qty | Where |
| --- | --- | --- |
| M3 x 8 button head | 4 | 2 board clamp, 1 breast plate, 1 jaw |
| M3 x 10 button head | 9 | 4 half rings, 3 bottom plate, 1 pivot, 1 crown |
| M3 x 16 button head | 8 | 4 arms, 4 face |
| M3 heat-set insert, 4.6 x 5.7 mm | 21 | see A |
| Servo screws, from the servo's bag | 6 | 2 for the tabs and 1 for the horn of each servo |
| 1.75 mm filament | 12 pieces | pins: tufts, feather plates, breast plate, name plate |
| Coins or spare M3 nuts | about 115 g | ballast in the base, two coins in the head |
| Tools |  | 2 mm hex key, soldering iron, small cross-head screwdriver, flush cutter, a drop of super glue |

## T  Fit test

### T1  Three small pieces  (`01-fit-test`, black PLA+)

**You need:** 1 x MG90S servo, 1 x single-arm horn, 1 x 623ZZ bearing, 2 x M3 insert, 1 x 0.96 inch display

<p align="center"><img src="img/t1.png" width="640"></p>

Try the real parts: the servo in the rectangle, a servo screw in the small hole beside it, the horn in its long pocket, the bearing in the round seat, one insert from above and one from the side, a display in the frame, and the black window on its glass.

> **Good:** the servo drops in without force and does not rattle. The horn goes in by hand and does not turn. The bearing goes in with a firm thumb and stays. The whole picture shows in the window.

| If | Change in `hardware/params.toml`, `[fit]` |
| --- | --- |
| the servo does not go in, or rattles | `servo_pocket_mm`: 0.1 more, or 0.1 less |
| the horn does not go in, or turns in the pocket | `horn_pocket_mm`: 0.1 more, or 0.1 less |
| the bearing does not go in, or falls out | `bearing_623_seat_mm`: 0.05 more, or 0.05 less |
| the insert from the side splits the block or falls out | `insert_hole_side_mm`: 0.1 more, or 0.1 less |
| the display does not go in | `display_pocket_mm`: measure the board, then its size over 28 mm, plus 0.5 |

> After a change run `hardware/cad/cad.sh`, then `hardware/print/print.sh`, and print the test piece again.

## A  Inserts

Iron at about 200 °C for PLA+. Set the insert on the hole and let the heat do the work. Stop when it is flush, then press the hot part flat on the table for a second. An insert that stands proud keeps two parts from closing.

### A1  Shell

**You need:** 8 x M3 insert, 1 x shell

<p align="center"><img src="img/a1.png" width="640"></p>

Four in the roof, three in the columns from below, one in the front.

### A2  Turntable

**You need:** 4 x M3 insert, 1 x turntable

<p align="center"><img src="img/a2.png" width="640"></p>

Two in each cheek, from the side.

### A3  Skull

**You need:** 7 x M3 insert, 1 x skull

<p align="center"><img src="img/a3.png" width="640"></p>

Four in the plate that looks forward, one on top, one below, one in the round pivot. Push the pivot's insert **1 mm deeper** than flush: the plastic round it must touch the bearing, not the brass.

### A4  Bottom plate

**You need:** 2 x M3 insert, 1 x bottom plate

<p align="center"><img src="img/a4.png" width="640"></p>

One in each of the two low posts beside the board's place.

> **Good:** a screw turns into every insert by hand, straight, without wobble.

## B  Base

> **Warning.** **Centre a servo before its horn goes on.** A horn that sits a quarter turn off drives the head into its stop. Flash the board first ([`docs/software/flash.md`](../software/flash.md)), connect the servo, run `buho bench centre`, and leave the servo in that position.

### B1  Yaw servo  (shell upside down)

**You need:** 1 x MG90S servo, 2 x servo screw

<p align="center"><img src="img/b1.png" width="640"></p>

The shaft goes through the round hole in the middle. The tabs lie on the two posts, the lead points to the front. Two of its own screws hold it.

### B2  Slide ring and horn

**You need:** 1 x slide ring, 1 x single-arm horn

<p align="center"><img src="img/b2.png" width="640"></p>

The ring lies loose in its groove. Centre the servo **now**. Then press the horn on so that its arm points to the front, and fix it with the small screw. The teeth allow about 17 degrees from one to the next: take the nearest, the firmware's trim does the rest.

### B3  Turntable

**You need:** 1 x turntable

<p align="center"><img src="img/b3.png" width="640"></p>

Set it on the horn: the pocket underneath has the horn's shape. The opening for the wires is at the back. A little dry PTFE or a wax candle on the ring makes it quieter.

### B4  Half rings

**You need:** 2 x half ring, 4 x M3 x 10 (purple)

<p align="center"><img src="img/b4.png" width="640"></p>

Slide them in from both sides, over the edge of the turntable. Tighten the screws crosswise.

> **Good:** the turntable turns with the servo's own soft resistance, has almost no play upwards, and nothing scrapes. The rings carry the head from now on, not the servo's shaft. If it is stiff, sand the slide ring a little.

### B5  Wire grommet  (TPU)

**You need:** 1 x wire grommet

<p align="center"><img src="img/b5.png" width="640"></p>

Press it in from above, through the turntable and into the curved slot, until its collar lies flat. It protects the wires, and it is the last stop at 84 degrees to each side.

### B6  Breast plate

**You need:** 1 x breast plate, 1 x M3 x 8 (blue), 1 x filament pin

<p align="center"><img src="img/b6.png" width="640"></p>

A short piece of filament in the small hole keeps it straight, the screw holds it.

## C  Head

### C1  Pitch servo

**You need:** 1 x MG90S servo, 2 x servo screw, 1 x skull

<p align="center"><img src="img/c1.png" width="640"></p>

From the robot's left, lead first. The shaft is at the end near the face. Two of the servo's own screws.

### C2  Its horn

**You need:** 1 x single-arm horn

<p align="center"><img src="img/c2.png" width="640"></p>

Centre the servo with `buho bench centre`. Then press the horn on so that its arm points **straight down** while the skull's flat plate stands upright, and fix it with the small screw.

### C3  Displays

**You need:** 2 x 0.96 inch display, 1 x eye frame

<p align="center"><img src="img/c3.png" width="640"></p>

Glass to the front, pins at the top, their plugs through the slots at the back. Mark the plugs left and right, seen from the robot. If a display is loose, put a strip of paper tape behind its corners.

> **Warning.** Read the four names printed on your displays before you plug anything in. `GND VCC SCL SDA` is common, `VCC GND SCL SDA` exists. Swapped power destroys the display.

### C4  Iris plate, beak, mask

**You need:** 1 x iris plate, 1 x beak, 1 x mask

<p align="center"><img src="img/c4.png" width="640"></p>

Push the beak through the mask from behind. Then stack: eye frame, iris plate, mask. The beak's rim is caught between the two.

### C5  Ear tufts  (x 2)

**You need:** 2 x brow and tuft, 4 x filament pin

<p align="center"><img src="img/c5.png" width="640"></p>

Two pieces of filament, 5 mm long, and a drop of glue join each black tuft to the back of its brow.

### C6  Close the face

**You need:** 2 x brow and tuft, 4 x M3 x 16 (yellow)

<p align="center"><img src="img/c6.png" width="640"></p>

The two upper screws go through the brows, the two lower ones through the mask. Tighten them a little at a time, crosswise, and stop when the gap is closed: they press on glass.

> **Good:** both displays show their whole picture and none rattles. To change a display later, take out these four screws and nothing else.

### C7  Jaw

**You need:** 1 x jaw, 1 x M3 x 8 (blue)

<p align="center"><img src="img/c7.png" width="640"></p>

First pull all wires of the head through the opening at the back: two display cables, the servo lead and the touch wire. Then the jaw goes on from below with one screw.

### C8  Balance

**You need:** 1 x crown, 1 x coins

<p align="center"><img src="img/c8.png" width="640"></p>

Slide two coins into the pocket behind the crown's rear wall and lay the crown on the head. Now hold the head between two fingers, one on the horn's hub, one on the pivot, and let the wires hang loose.

> **Good:** it hangs level or tips slowly. Nose down: one coin more. Nose up: one less. By calculation two coins of 7 g leave the centre of mass 1.4 mm from the axis, so the servo has almost nothing to carry. Take the crown off again and keep the coins in it with a strip of tape.

## D  Neck

### D1  Bearing

**You need:** 1 x 623ZZ bearing, 1 x right arm

<p align="center"><img src="img/d1.png" width="640"></p>

Press it into the round seat of the right arm with your thumb, flush. Push on the outer ring only.

### D2  Left arm

**You need:** 1 x left arm, 2 x M3 x 16 (yellow)

<p align="center"><img src="img/d2.png" width="640"></p>

The arm with the long pocket goes on the robot's left. Two screws, not tight yet.

### D3  Head

<p align="center"><img src="img/d3.png" width="640"></p>

Push the head sideways onto the left arm: the horn goes into the pocket.

### D4  Right arm

**You need:** 1 x right arm, 2 x M3 x 16 (yellow), 1 x M3 x 10 (purple)

<p align="center"><img src="img/d4.png" width="640"></p>

The bearing goes over the pivot. Tighten the four arm screws, then the short pivot screw through the hole in the arm.

> **Good:** the head tilts by hand, slowly, against the servo's gears, and nothing touches. There is a gap of about 1 mm between head and arms.

### D5  Ears  (x 2)

**You need:** 2 x ear, disc and cap

<p align="center"><img src="img/d5.png" width="640"></p>

The cap's stem goes through the disc into the arm. Press; a drop of glue only if it is loose, because the pivot screw is behind it.

## E  Wires and closing

### E1  The loop

<p align="center"><img src="img/e1.png" width="640"></p>

Bring the ten wires down through the grommet, the plugs one after the other. Leave a **loose loop** behind the neck. Turn the head by hand to both ends and tilt it up and down: the wires must bend, never pull. Hold them together with a soft sleeve or two loose turns of tape.

The connections, by the names printed on the back of the board. Everything about them, and why: [`docs/software/wiring.md`](../software/wiring.md).

| S2 Mini pin | Goes to |
| --- | --- |
| `VBUS` | both servos' red lead, capacitor + |
| `GND` | both servos' brown lead, capacitor - (the stripe), `GND` of both displays |
| `3V3` | `VCC` of both displays |
| `16` | yaw servo, orange lead |
| `18` | pitch servo, orange lead |
| `33` and `35` | left display: `SDA` and `SCL` |
| `37` and `39` | right display: `SDA` and `SCL` |
| `4` | touch: a piece of foil or copper tape inside the crown, or a button to `GND` |

### E2  Board and capacitor

**You need:** 1 x Lolin S2 Mini, 1 x board clamp, 2 x M3 x 8 (blue), 1 x 1000 uF capacitor

<p align="center"><img src="img/e2.png" width="640"></p>

The board lies in its tray with the USB-C socket to the back, labels down. The bar touches only its edges. The capacitor stands in the slotted cup.

### E3  Ballast

**You need:** 1 x coins

<p align="center"><img src="img/e3.png" width="640"></p>

Fill both wells with coins up to about 24.5 mm wide, or spare M3 nuts, the same weight on both sides: about 50 g each. Close them with a ball of paper so that nothing rattles, and with tape so that no metal can reach the board.

### E4  Toes  (base upside down)

**You need:** 5 x toe

<p align="center"><img src="img/e4.png" width="640"></p>

Each one slides into its notch, the flat flange inside. The bottom plate will hold them.

### E5  Close the base

**You need:** 1 x bottom plate, 1 x foot ring, 3 x M3 x 10 (purple)

<p align="center"><img src="img/e5.png" width="640"></p>

Lay the wires so that none is under an edge or a column. Bottom plate, then the soft ring, then three screws. Their heads sink into the ring.

> **Good:** the robot stands without rocking, no screw scratches the desk, and the USB-C plug goes in all the way.

### E6  Crown

**You need:** 1 x crown, 3 x feather plates, 1 x M3 x 10 (purple), 5 x filament pin

<p align="center"><img src="img/e6.png" width="640"></p>

Stick the touch foil inside the top. Pin and glue the two black feather plates. The orange one goes under the screw, with one pin and no glue: this screw holds the whole crown and opens the head again.

Last, the name plate. It goes on the back, above the USB-C socket: two pins of filament and a drop of glue.

<p align="center"><img src="img/back.png" width="45%"></p>

## First movement

Hands off, nothing within 10 cm. Then, in this order:

| Do | It should |
| --- | --- |
| plug in the USB-C cable | blink its blue LED, then open its eyes. It must not jump |
| `buho bench eye_left`, then `eye_right` | name its own side on the right display |
| `buho bench yaw` | turn slowly from end to end, 80 degrees to each side, and never reach the hard stop |
| `buho bench pitch` | look down 20 degrees and up 30 degrees |
| `buho bench touch`, a hand on its head | show a clear step in the number |

| If | Then |
| --- | --- |
| it turns the wrong way | change `yaw_sign` or `pitch_sign` in `hardware/params.toml`, `[motion]`, and flash again |
| it looks a little to one side at rest | `buho trim yaw 2.5` and try numbers, then once more with `--save` |
| it restarts when it moves | shorter cable, a port on the computer itself, check the capacitor's stripe |
| it hums and does not move | something is stiff: loosen the half rings by a quarter turn, look for a wire under the turntable |
| it walks over the desk | wipe the foot ring with alcohol, add ballast |

## About this manual

The pictures are drawn from `hardware/cad/buho-assembly.step` by the scripts in [`tools/`](tools/); the text lives in `tools/content_a.py` and `tools/content_b.py`. To rebuild everything after a CAD change, run `./build.sh` in this folder.
