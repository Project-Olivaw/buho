"""Manual content, second half: head, neck, wires, closing, first movement."""

CATALOG = {}

BLOCKS = [
    ("h", "C  Head"),
    ("step", "C1", "Pitch servo", "", [(1, "servo"), (2, "m2"), (1, "skull")], "c1",
     "From the robot's left, lead first. The shaft is at the end near the face. Two of the servo's own screws.", 6.0),
    ("step", "C2", "Its horn", "", [(1, "horn")], "c2",
     "Centre the servo with `buho bench centre`. Then press the horn on so that its arm points **straight down** while the skull's flat plate stands "
     "upright, and fix it with the small screw.", 6.0),
    ("step", "C3", "Displays", "", [(2, "display"), (1, "frame")], "c3",
     "Glass to the front, pins at the top, their plugs through the slots at the back. Mark the plugs left and right, seen from the robot. If a display "
     "is loose, put a strip of paper tape behind its corners.", 6.0),
    ("warn", "Read the four names printed on your displays before you plug anything in. `GND VCC SCL SDA` is common, `VCC GND SCL SDA` exists. "
             "Swapped power destroys the display."),
    ("step", "C4", "Iris plate, beak, mask", "", [(1, "iris"), (1, "beak"), (1, "mask")], "c4",
     "Push the beak through the mask from behind. Then stack: eye frame, iris plate, mask. The beak's rim is caught between the two.", 6.5),
    ("step", "C5", "Ear tufts", "x 2", [(2, "brow"), (4, "pin")], "c5",
     "Two pieces of filament, 5 mm long, and a drop of glue join each black tuft to the back of its brow.", 5.0),
    ("step", "C6", "Close the face", "", [(2, "brow"), (4, "M3x16")], "c6",
     "The two upper screws go through the brows, the two lower ones through the mask. Tighten them a little at a time, crosswise, and stop when the gap "
     "is closed: they press on glass.", 7.0),
    ("good", "**Good:** both displays show their whole picture and none rattles. To change a display later, take out these four screws and nothing else."),
    ("step", "C7", "Jaw", "", [(1, "jaw"), (1, "M3x8")], "c7",
     "First pull all wires of the head through the opening at the back: two display cables, the servo lead and the touch wire. Then the jaw goes on "
     "from below with one screw.", 6.5),

    ("step", "C8", "Balance", "", [(1, "crown"), (1, "coin")], "c8",
     "Slide two coins into the pocket behind the crown's rear wall and lay the crown on the head. Now hold the head between two fingers, one on the "
     "horn's hub, one on the pivot, and let the wires hang loose.", 5.5),
    ("good", "**Good:** it hangs level or tips slowly. Nose down: one coin more. Nose up: one less. By calculation two coins of 7 g leave the centre "
             "of mass 1.4 mm from the axis, so the servo has almost nothing to carry. Take the crown off again and keep the coins in it with a strip of tape."),

    ("h", "D  Neck"),
    ("step", "D1", "Bearing", "", [(1, "bearing"), (1, "armR")], "d1",
     "Press it into the round seat of the right arm with your thumb, flush. Push on the outer ring only.", 6.0),
    ("step", "D2", "Left arm", "", [(1, "armL"), (2, "M3x16")], "d2",
     "The arm with the long pocket goes on the robot's left. Two screws, not tight yet.", 6.5),
    ("step", "D3", "Head", "", [], "d3",
     "Push the head sideways onto the left arm: the horn goes into the pocket.", 7.0),
    ("step", "D4", "Right arm", "", [(1, "armR"), (2, "M3x16"), (1, "M3x10")], "d4",
     "The bearing goes over the pivot. Tighten the four arm screws, then the short pivot screw through the hole in the arm.", 7.0),
    ("good", "**Good:** the head tilts by hand, slowly, against the servo's gears, and nothing touches. There is a gap of about 1 mm between head and arms."),
    ("step", "D5", "Ears", "x 2", [(2, "ear")], "d5",
     "The cap's stem goes through the disc into the arm. Press; a drop of glue only if it is loose, because the pivot screw is behind it.", 6.5),

    ("h", "E  Wires and closing"),
    ("step", "E1", "The loop", "", [], "e1",
     "Bring the ten wires down through the grommet, the plugs one after the other. Leave a **loose loop** behind the neck. Turn the head by hand to "
     "both ends and tilt it up and down: the wires must bend, never pull. Hold them together with a soft sleeve or two loose turns of tape.", 6.5),
    ("p", "The connections, by the names printed on the back of the board. Everything about them, and why: "
          "[`docs/software/wiring.md`](../software/wiring.md)."),
    ("table", ["S2 Mini pin", "Goes to"], [
        ["`VBUS`", "both servos' red lead, capacitor +"],
        ["`GND`", "both servos' brown lead, capacitor - (the stripe), `GND` of both displays"],
        ["`3V3`", "`VCC` of both displays"],
        ["`16`", "yaw servo, orange lead"], ["`18`", "pitch servo, orange lead"],
        ["`33` and `35`", "left display: `SDA` and `SCL`"], ["`37` and `39`", "right display: `SDA` and `SCL`"],
        ["`4`", "touch: a piece of foil or copper tape inside the crown, or a button to `GND`"]]),
    ("step", "E2", "Board and capacitor", "", [(1, "board"), (1, "clamp"), (2, "M3x8"), (1, "cap")], "e2",
     "The board lies in its tray with the USB-C socket to the back, labels down. The bar touches only its edges. The capacitor stands in the slotted cup.", 7.0),
    ("step", "E3", "Ballast", "", [(1, "coin")], "e3",
     "Fill both wells with coins up to about 24.5 mm wide, or spare M3 nuts, the same weight on both sides: about 50 g each. Close them with "
     "a ball of paper so that nothing rattles, and with tape so that no metal can reach the board.", 6.0),
    ("step", "E4", "Toes", "base upside down", [(5, "toe")], "e4",
     "Each one slides into its notch, the flat flange inside. The bottom plate will hold them.", 6.0),
    ("step", "E5", "Close the base", "", [(1, "bottom"), (1, "foot"), (3, "M3x10")], "e5",
     "Lay the wires so that none is under an edge or a column. Bottom plate, then the soft ring, then three screws. Their heads sink into the ring.", 8.0),
    ("good", "**Good:** the robot stands without rocking, no screw scratches the desk, and the USB-C plug goes in all the way."),
    ("step", "E6", "Crown", "", [(1, "crown"), (3, "feather"), (1, "M3x10"), (5, "pin")], "e6",
     "Stick the touch foil inside the top. Pin and glue the two black feather plates. The orange one goes under the screw, with one pin and no glue: "
     "this screw holds the whole crown and opens the head again.", 8.0),
    ("p", "Last, the name plate. It goes on the back, above the USB-C socket: two pins of filament and a drop of glue."),
    ("img", "back", 0.45),

    ("h", "First movement"),
    ("p", "Hands off, nothing within 10 cm. Then, in this order:"),
    ("table", ["Do", "It should"], [
        ["plug in the USB-C cable", "blink its blue LED, then open its eyes. It must not jump"],
        ["`buho bench eye_left`, then `eye_right`", "name its own side on the right display"],
        ["`buho bench yaw`", "turn slowly from end to end, 80 degrees to each side, and never reach the hard stop"],
        ["`buho bench pitch`", "look down 20 degrees and up 30 degrees"],
        ["`buho bench touch`, a hand on its head", "show a clear step in the number"]]),
    ("table", ["If", "Then"], [
        ["it turns the wrong way", "change `yaw_sign` or `pitch_sign` in `hardware/params.toml`, `[motion]`, and flash again"],
        ["it looks a little to one side at rest", "`buho trim yaw 2.5` and try numbers, then once more with `--save`"],
        ["it restarts when it moves", "shorter cable, a port on the computer itself, check the capacitor's stripe"],
        ["it hums and does not move", "something is stiff: loosen the half rings by a quarter turn, look for a wire under the turntable"],
        ["it walks over the desk", "wipe the foot ring with alcohol, add ballast"]]),
]
