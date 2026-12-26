"""What this manual is about. Everything project-specific that the shared tools need lives here."""
NAME = "B.U.H.O."
SUBTITLE = "Bench-top USB Head by Olivaw: an owl that shows what your software is doing"
SUMMARY = ("Two small servos, two 0.96 inch displays and an ESP32-S2 board in a printed owl of 123 mm. One USB-C cable, no battery. "
           "36 printed pieces, 21 M3 screws, 21 heat-set inserts, one ball bearing. The robot in these pictures has not been built yet: the "
           "manual is drawn from the CAD, so the first build finds its mistakes on paper.")
AUTHOR = "Juan Manuel Young Hoyos"
HANDLE = "@Youngermaster"
VERSION = "0.1"
PLACE_DATE = "Medellín, December 2026"
REPO = "https://github.com/Project-Olivaw/buho"
KEYWORDS = "BUHO, 3D printing, desk robot, ESP32-S2, SSD1306, MG90S, USB"
PDF = "buho-assembly-manual.pdf"
STEP = "hardware/cad/buho-assembly.step"          # the whole robot as one STEP file, from the repository root

# (label, link, what is there): cover, About page, top of the Markdown manual
LINKS = [
    ("This robot", REPO, "This robot: CAD, print files, bill of materials, firmware, SDK, this manual"),
    ("Project Olivaw", "https://github.com/Project-Olivaw", "Everything else in Project Olivaw"),
]
FACTS = [("Pieces", "36 printed, 2 servos, 2 displays, 1 board, 1 bearing"), ("Status", "Designed and checked by calculation. Not built yet.")]

CONTENT_MODULES = ["content_a", "content_b"]      # text, in reading order
SHOT_MODULES = ["shots_a", "shots_b"]             # pictures

# part-name prefix -> colour, first match wins. Names are the component names in the STEP file (hardware/cad/assembly.py).
# Screws (scr8_, scr10_, scr16_), inserts (ins_) and the bearing (brg_) are coloured by the kit.
COLORS = [
    ("breast_black", "print_black"), ("breast", "print_orange"),
    ("toe_1_black", "print_black"), ("toe_2_black", "print_black"), ("toe_3_black", "print_black"), ("toe_4_black", "print_black"), ("toe_5_black", "print_black"),
    ("toe_", "print_orange"), ("retainer", "print_orange"), ("brow_", "print_orange"), ("feather_2", "print_orange"), ("ear_cap", "print_orange"),
    ("shell", "print_white"), ("slide_ring", "print_white"), ("crown", "print_white"), ("jaw", "print_white"), ("mask", "print_white"),
    ("eye_frame", "print_white"), ("ear_disc", "print_white"), ("beak", "print_yellow"),
    ("foot_ring", "tpu_black"), ("grommet", "tpu_black"),
    ("bottom_plate", "#4a4d52"), ("board_clamp", "#4a4d52"), ("name_plate_black", "print_black"), ("name_plate", "print_orange"), ("turntable", "#4a4d52"), ("arm_", "#4a4d52"),
    ("skull", "#4a4d52"), ("iris", "print_black"), ("feather_", "print_black"), ("tuft_", "print_black"),
    ("ref_horn", "#ebe8df"), ("ref_capacitor", "#3b4f8f"), ("ref_plug", "#5a5f66"), ("ref_loom", "#33383e"), ("coin_", "#c9b27a"), ("m2_", "#2e9e4f"),
]
