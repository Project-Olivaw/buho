# B.U.H.O.: design notes

**Designed and checked by calculation. Nothing here has been printed or built.** Numbers live in [`hardware/params.toml`](../hardware/params.toml), what each
half may change in [`spec.md`](spec.md).

![The owl](design/img/owl.jpg)

## Three concepts, one choice

![Three concepts](design/img/concepts.jpg)

| | Idea | For | Against |
| --- | --- | --- | --- |
| **A Visor** | a field helmet with one black visor, a brow blade, a fin | the easiest to print | the calmest face: with the displays dark it is a box with a cap |
| **B Owl** | two deep eye rings, a V of brow blades that ends in ears, toes on the base | reads as a character from across the room, also with the displays off | the most parts, and the ears are heavy |
| **C Frame** | a mask on an open cage, crest, side lens, three legs | shows its servo, boards and wires | dust, and wires that must look good |

**The owl.** An owl does what this robot does: it sits still, turns its head and looks at you. The brows carry the mood when the eyes are small or dark, and
the rings hide the plain rectangles of the displays. A and C stay in [`design/concepts/`](design/concepts) with the numbers they were drawn with: their mechanics are
the same idea, so the choice can still be changed. It is an original shape, not a copy of a known character.

The name, Bench-top USB Head by Olivaw, is the Spanish word for this owl. It stands on one small plate at the back, `name_text` under `[base]`, and nowhere else on the
body. Orange with black letters, because it then shares a bed and its colour change with the breast plate.

## Looks

White carries the body, orange is what moves or grips (half rings, brows, toes), black holds things together, and yellow is only the beak. Screws that people see are part
of the drawing: two in the brows, two in the cheeks, one in the breast, one on the crown, four on the ring, two on each arm.

![Views](design/img/owl-views.jpg)

## Mechanics

| Question | Answer | Why |
| --- | --- | --- |
| What carries the head when it turns? | A flange on a printed slide ring, 60 mm wide, held down by two half rings | The yaw servo only turns. Its shaft carries no weight, and pulling the head up does not pull the horn off |
| And when it tilts? | The servo's horn on the left, a 623ZZ bearing on the right | The shaft is supported on both sides |
| Does it fall when the servo is off? | It should not: the centre of mass is 1.4 mm from the axis by calculation | Servos are switched off when nothing moves. Two coins behind the head do the fine part |
| How do ten wires cross the yaw joint? | Off the middle, through a TPU grommet in a curved slot | On the axis they would twist. Here they bend in a loop that is open to see |
| What stops it at the end? | Firmware at 80 degrees, the grommet in its slot at 84 | The last stop is soft and is not the servo's gears |
| How is it repaired? | Four screws for a display, one for the crown, three for the board | The parts that fail first come out first |
| What keeps it on the desk? | A TPU ring and about 100 g of coins | about 375 g in all, centre of mass 42 mm above the desk |

The pitch servo lies in the head with its case to the back, so it balances the displays. After the first calculation the shell and the eyes moved 2 mm
down against the axis, because brows and ears are high and heavy.

## Limits

| Joint | Limits | What decides |
| --- | --- | --- |
| Yaw | -80 to +80 degrees | the wire slot, stop at 84 |
| Pitch | -20 to +30 degrees | the wire loop. The parts themselves stay clear from -60 to +70 |

## How it was checked

`hardware/cad/cad.sh` builds everything and then runs `check.py`. Results: [`CHECK_REPORT.md`](../hardware/cad/CHECK_REPORT.md).

- **Collisions:** 103 parts, printed and bought, over the whole range of both joints. On the way it found a horn that pointed the wrong way
  and display plugs without room, so it does see mistakes. It does not know the wires.
- **Mass and balance:** from volumes, walls and infill. The slicer says about 11 % less plastic than this estimate.
- **Standing:** tipping and sliding at the acceleration in `[motion]`, with an assumed friction of 0.35.
- **Walls:** measured with rays. Under 1.6 mm on purpose: the TPU grommet, the slide ring, the beak's hidden rim, the edge round each display window.
- **Print files:** every mesh is closed, every bed was sliced without a warning, nothing needs supports.

## What only the real robot can tell

1. The fits marked `[measure]` in `[fit]`: servo opening, horn pocket, inserts from the side. The fit test prints in 44 minutes.
2. Whether a flat plastic ring turns smoothly enough for slow, small movements.
3. How loud two MG90S are on a desk, and whether the shell makes it worse.
4. Whether ten wires in one loop are soft enough.
5. Whether the head stays where it is with the servo off, and how many coins it needs.
6. The size of the coins: written from memory, not measured.

![Four attitudes](design/img/owl-poses.jpg)

These show the head's angles only. The eyes are the same drawing in all four; the real ones come from the firmware.

Pictures: `docs/design/pictures.sh concepts` and `docs/design/pictures.sh owl`.
