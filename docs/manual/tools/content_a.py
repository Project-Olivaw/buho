"""Manual content, first half: overview, parts, fit test, inserts, base. See build_docs.py for the block types."""

# key -> (label, picture name or screw length in mm)
CATALOG = {
    "M3x8": ("M3 x 8", 8), "M3x10": ("M3 x 10", 10), "M3x16": ("M3 x 16", 16), "insert": ("M3 insert", "insert"), "pin": ("filament pin", "pin"),
    "shell": ("shell", "part-shell"), "bottom": ("bottom plate", "part-bottom"), "foot": ("foot ring", "part-foot"), "slide": ("slide ring", "part-slide"),
    "retainer": ("half ring", "part-retainer"), "turntable": ("turntable", "part-turntable"), "grommet": ("wire grommet", "part-grommet"),
    "clamp": ("board clamp", "part-clamp"), "breast": ("breast plate", "part-breast"), "toe": ("toe", "part-toe"), "nameplate": ("name plate", "part-nameplate"),
    "armL": ("left arm", "part-armL"), "armR": ("right arm", "part-armR"), "ear": ("ear, disc and cap", "part-ear"), "skull": ("skull", "part-skull"),
    "frame": ("eye frame", "part-frame"), "iris": ("iris plate", "part-iris"), "mask": ("mask", "part-mask"), "beak": ("beak", "part-beak"),
    "brow": ("brow and tuft", "part-brow"), "crown": ("crown", "part-crown"), "jaw": ("jaw", "part-jaw"), "feather": ("feather plates", "part-feather"),
    "servo": ("MG90S servo", "part-servo"), "horn": ("single-arm horn", "part-horn"), "display": ("0.96 inch display", "part-display"),
    "board": ("Lolin S2 Mini", "part-board"), "bearing": ("623ZZ bearing", "part-bearing"), "cap": ("1000 uF capacitor", "part-cap"),
    "m2": ("servo screw", "part-m2"), "coin": ("coins", "part-coin"),
}

BLOCKS = [
    ("warn", "**This robot has not been built.** Every picture is drawn from the CAD and every step is the plan, not a record. Print the fit test "
             "first, and expect to correct this manual."),
    ("h", "How this manual works"),
    ("p", "A fit test, then five small builds. Do them in this order."),
    ("img", "map", 0.62),
    ("table", ["", "Build", "What you make"], [
        ["**T**", "Fit test", "one 44 minute print that proves the servo, horn, bearing, insert and display fit"],
        ["**A**", "Inserts", "21 heat-set inserts in four printed parts"],
        ["**B**", "Base", "the yaw servo and a turntable that carries the head"],
        ["**C**", "Head", "the pitch servo, two displays and the face"],
        ["**D**", "Neck", "two arms that hold the head"],
        ["**E**", "Wires and closing", "board, ballast, toes, crown, first movement"]]),
    ("p", "In every picture the **coloured** parts are the ones you add in that step. **Pale** parts are already there. A blue arrow shows the way "
          "a part goes on. **Left and right are the robot's own**: its left eye is on your right when it looks at you."),
    ("screws",),
    ("h", "Parts"),
    ("p", "Printed parts, with the number you need. White, orange and black PLA+, one small yellow piece, black TPU for the foot ring and the "
          "grommet. Files, order and times: [`hardware/print/PRINT.md`](../../hardware/print/PRINT.md). Nothing needs supports."),
    ("parts", [(1, "shell"), (1, "bottom"), (1, "foot"), (1, "slide"), (2, "retainer"), (1, "turntable"), (1, "grommet"), (1, "clamp"),
               (1, "breast"), (5, "toe"), (1, "nameplate"), (1, "armL"), (1, "armR"), (2, "ear"), (1, "skull"), (1, "frame"),
               (1, "iris"), (1, "mask"), (1, "beak"), (2, "brow"), (1, "crown"), (1, "jaw"), (3, "feather")]),
    ("p", "Bought parts. What must be bought and what else would work: [`hardware/bom.md`](../../hardware/bom.md)."),
    ("parts", [(2, "servo"), (2, "horn"), (2, "display"), (1, "board"), (1, "bearing"), (1, "cap"), (4, "m2"), (1, "coin")]),
    ("table", ["Hardware", "Qty", "Where"], [
        ["M3 x 8 button head", "4", "2 board clamp, 1 breast plate, 1 jaw"],
        ["M3 x 10 button head", "9", "4 half rings, 3 bottom plate, 1 pivot, 1 crown"],
        ["M3 x 16 button head", "8", "4 arms, 4 face"],
        ["M3 heat-set insert, 4.6 x 5.7 mm", "21", "see A"],
        ["Servo screws, from the servo's bag", "6", "2 for the tabs and 1 for the horn of each servo"],
        ["1.75 mm filament", "12 pieces", "pins: tufts, feather plates, breast plate, name plate"],
        ["Coins or spare M3 nuts", "about 115 g", "ballast in the base, two coins in the head"],
        ["Tools", "", "2 mm hex key, soldering iron, small cross-head screwdriver, flush cutter, a drop of super glue"]]),

    ("h", "T  Fit test"),
    ("step", "T1", "Three small pieces", "`01-fit-test`, black PLA+", [(1, "servo"), (1, "horn"), (1, "bearing"), (2, "insert"), (1, "display")], "t1",
     "Try the real parts: the servo in the rectangle, a servo screw in the small hole beside it, the horn in its long pocket, the bearing in the round "
     "seat, one insert from above and one from the side, a display in the frame, and the black window on its glass.", 5.5),
    ("good", "**Good:** the servo drops in without force and does not rattle. The horn goes in by hand and does not turn. The bearing goes in with a "
             "firm thumb and stays. The whole picture shows in the window."),
    ("table", ["If", "Change in `hardware/params.toml`, `[fit]`"], [
        ["the servo does not go in, or rattles", "`servo_pocket_mm`: 0.1 more, or 0.1 less"],
        ["the horn does not go in, or turns in the pocket", "`horn_pocket_mm`: 0.1 more, or 0.1 less"],
        ["the bearing does not go in, or falls out", "`bearing_623_seat_mm`: 0.05 more, or 0.05 less"],
        ["the insert from the side splits the block or falls out", "`insert_hole_side_mm`: 0.1 more, or 0.1 less"],
        ["the display does not go in", "`display_pocket_mm`: measure the board, then its size over 28 mm, plus 0.5"]]),
    ("note", "After a change run `hardware/cad/cad.sh`, then `hardware/print/print.sh`, and print the test piece again."),

    ("h", "A  Inserts"),
    ("p", "Iron at about 200 °C for PLA+. Set the insert on the hole and let the heat do the work. Stop when it is flush, then press the hot part flat "
          "on the table for a second. An insert that stands proud keeps two parts from closing."),
    ("step", "A1", "Shell", "", [(8, "insert"), (1, "shell")], "a1",
     "Four in the roof, three in the columns from below, one in the front.", 6.5),
    ("step", "A2", "Turntable", "", [(4, "insert"), (1, "turntable")], "a2",
     "Two in each cheek, from the side.", 5.0),
    ("step", "A3", "Skull", "", [(7, "insert"), (1, "skull")], "a3",
     "Four in the plate that looks forward, one on top, one below, one in the round pivot. Push the pivot's insert **1 mm deeper** than flush: "
     "the plastic round it must touch the bearing, not the brass.", 6.5),
    ("step", "A4", "Bottom plate", "", [(2, "insert"), (1, "bottom")], "a4",
     "One in each of the two low posts beside the board's place.", 5.5),
    ("good", "**Good:** a screw turns into every insert by hand, straight, without wobble."),

    ("h", "B  Base"),
    ("warn", "**Centre a servo before its horn goes on.** A horn that sits a quarter turn off drives the head into its stop. Flash the board first "
             "([`docs/software/flash.md`](../software/flash.md)), connect the servo, run `buho bench centre`, and leave the servo in that position."),
    ("step", "B1", "Yaw servo", "shell upside down", [(1, "servo"), (2, "m2")], "b1",
     "The shaft goes through the round hole in the middle. The tabs lie on the two posts, the lead points to the front. Two of its own screws hold it.", 7.0),
    ("step", "B2", "Slide ring and horn", "", [(1, "slide"), (1, "horn")], "b2",
     "The ring lies loose in its groove. Centre the servo **now**. Then press the horn on so that its arm points to the front, and fix it with the small "
     "screw. The teeth allow about 17 degrees from one to the next: take the nearest, the firmware's trim does the rest.", 7.0),
    ("step", "B3", "Turntable", "", [(1, "turntable")], "b3",
     "Set it on the horn: the pocket underneath has the horn's shape. The opening for the wires is at the back. A little dry PTFE or a wax candle "
     "on the ring makes it quieter.", 6.5),
    ("step", "B4", "Half rings", "", [(2, "retainer"), (4, "M3x10")], "b4",
     "Slide them in from both sides, over the edge of the turntable. Tighten the screws crosswise.", 6.5),
    ("good", "**Good:** the turntable turns with the servo's own soft resistance, has almost no play upwards, and nothing scrapes. The rings carry the "
             "head from now on, not the servo's shaft. If it is stiff, sand the slide ring a little."),
    ("step", "B5", "Wire grommet", "TPU", [(1, "grommet")], "b5",
     "Press it in from above, through the turntable and into the curved slot, until its collar lies flat. It protects the wires, and it is the last stop "
     "at 84 degrees to each side.", 6.5),
    ("step", "B6", "Breast plate", "", [(1, "breast"), (1, "M3x8"), (1, "pin")], "b6",
     "A short piece of filament in the small hole keeps it straight, the screw holds it.", 6.0),
]
