"""Pictures: cover, map, printed parts, fit test, inserts, base (steps T, A, B)."""
import os

import pyvista as pv

from scene import shot as _shot

VIEW = (1, -1.2, 0.75)                                                 # from the front right, a little above
LEFT = (1, 1.3, 0.65)                                                  # from the front left
BACK = (-1, -0.9, 0.8)
FLIP = [[1, 0, 0, 0], [0, -1, 0, 0], [0, 0, -1, 0], [0, 0, 0, 1]]      # upside down, turned round x
FACE = [[0, 0, -1, 0], [0, 1, 0, 0], [1, 0, 0, 0], [0, 0, 0, 1]]       # the face looks at the ceiling

TOES = "toe_*"
BASE = "shell ins_ring_* ins_plate_* ins_breast_1"
YAW = "ref_servo_yaw/* m2_yaw_*"
RETAIN = "retainer_* scr10_ring_*"
BREAST = "breast breast_black scr8_breast_1"
TURN = "turntable ins_arm_*"
PLATE = "bottom_plate ins_clamp_*"
BOARD = "pcb_s2_mini/* board_clamp scr8_clamp_* ref_capacitor"
LOWER = f"{BASE} {YAW} slide_ring ref_horn_yaw {TURN} {RETAIN} grommet {BREAST} name_plate*"
SKULL = "skull ins_face_* ins_crown_1 ins_jaw_1 ins_pivot_1"
PITCH = "ref_servo_pitch/* m2_pitch_*"
DISPLAYS = "pcb_display_*"
FACE_STACK = f"eye_frame {DISPLAYS} ref_plug_* iris beak mask brow_* tuft_* scr16_face_*"
ARMS = "arm_* scr16_arm_* ear_*"

THUMBS = {  # picture name -> (patterns, view, turn)
    "shell": ("shell", VIEW, None), "bottom": ("bottom_plate", VIEW, None), "foot": ("foot_ring", VIEW, None), "slide": ("slide_ring", VIEW, None),
    "retainer": ("retainer_1", (1, 1.2, 0.9), None), "turntable": ("turntable", VIEW, None), "grommet": ("grommet", BACK, None),
    "clamp": ("board_clamp", VIEW, FLIP), "breast": ("breast breast_black", VIEW, None), "toe": ("toe_1 toe_1_black", VIEW, None), "nameplate": ("name_plate*", (-1, 0.35, 0.6), None),
    "armL": ("arm_left", (1, -1.3, 0.5), None), "armR": ("arm_right", (1, 1.3, 0.5), None), "ear": ("ear_disc_left ear_cap_left", LEFT, None),
    "skull": ("skull", (-1, 1.1, 0.7), None), "frame": ("eye_frame", VIEW, None), "iris": ("iris", VIEW, None), "mask": ("mask", VIEW, None),
    "beak": ("beak", VIEW, None), "brow": ("brow_left tuft_left", LEFT, None), "crown": ("crown", BACK, None), "jaw": ("jaw", VIEW, None),
    "feather": ("feather_*", VIEW, None), "servo": ("ref_servo_yaw/*", VIEW, None), "horn": ("ref_horn_yaw", VIEW, None), "display": ("pcb_display_left/*", VIEW, None),
    "board": ("pcb_s2_mini/*", VIEW, None), "bearing": ("brg_623zz", (1, -1.6, 0.6), None), "cap": ("ref_capacitor", VIEW, None), "m2": ("m2_yaw_1", VIEW, FLIP),
    "coin": ("coin_trim_1", (1, -0.8, 0.5), None),
}


def shot(*a, **k):
    """Labels larger than the kit's default: a step picture is printed at half its size."""
    k.setdefault("lsize", 46)
    return _shot(*a, **k)


def fit_parts(root):
    """The three test pieces side by side, read from the STL files."""
    out, x = {}, 0.0
    for n in ("test_servo_horn_insert", "test_display_pocket", "test_display_window"):
        m = pv.read(os.path.join(root, "hardware", "cad", "stl", n + ".stl"))
        m = m.rotate_z(90) if n != "test_servo_horn_insert" else m
        b = m.bounds
        out[("arm_" if n.endswith(("insert", "pocket")) else "iris_") + n] = m.translate((x - b[0], -(b[2] + b[3]) / 2, 0))
        x += b[1] - b[0] + 9
    return out


def render(P, out, root):
    o = lambda n: os.path.join(out, n + ".png")
    shot(P, o("hero"), old="*", pale=False, view=(1, -0.55, 0.32), size=(1500, 1500))
    shot(P, o("back"), old="*", pale=False, view=(-1, 0.9, 0.55), size=(1200, 1200))
    shot(P, o("map"), pale=False, view=VIEW, size=(1500, 1900), new=[
        (f"foot_ring scr10_plate_*", (0, 0, -50), (0, 0, 0), "none"), (f"{PLATE} {BOARD} coin_ballast_* {TOES}", (0, 0, -28), (0, 0, 0), "none"),
        (f"{BASE} {YAW} slide_ring ref_horn_yaw {BREAST} name_plate*", (0, 0, 0)), (f"{TURN} grommet {RETAIN}", (0, 0, 30), (0, 0, 0), "none"),
        (f"arm_left scr16_arm_left_* ear_*_left", (0, 45, 55), (0, 0, 0), "none"), (f"arm_right scr16_arm_right_* ear_*_right brg_623zz scr10_pivot_1", (0, -45, 55), (0, 0, 0), "none"),
        (f"{SKULL} {PITCH} ref_horn_pitch jaw scr8_jaw_1", (0, 0, 62), (0, 0, 0), "none"), (FACE_STACK, (45, 0, 62), (0, 0, 0), "none"),
        ("crown feather_* scr10_crown_1 coin_trim_1", (0, 0, 98), (0, 0, 0), "none")])
    for n, (pats, view, turn) in THUMBS.items():
        shot(P, o("part-" + n), old=pats, pale=False, view=view, size=(640, 520), turn=turn)

    F = fit_parts(root)
    shot(F, o("t1"), old="*", pale=False, view=(0.35, -1, 1.3), size=(1500, 800))

    # A: inserts
    shot(P, o("a1"), old="shell", new=[("ins_plate_*", (0, 0, -22), (0, 0, 0), "none"), ("ins_breast_1", (24, 0, 0)), ("ins_ring_*", (0, 0, 24), (0, 0, 0), "each")], view=(1, -1.2, 0.8), size=(1500, 1150),
         labels=[("4 from above", (28.7, -20.1, 62), (240, -60)), ("3 from below", (31.8, 0, -18), (330, 0))],)
    shot(P, o("a2"), old="turntable", new=[("ins_arm_right_*", (0, -22, 0), (0, 0, 0), "each"), ("ins_arm_left_*", (0, 22, 0), (0, 0, 0), "each")], view=(1, -1.0, 0.8), size=(1500, 900))
    shot(P, o("a3"), old="skull", new=[("ins_face_*", (22, 0, 0), (0, 0, 0), "each"), ("ins_crown_1", (0, 0, 20), (0, 0, 0), "each"), ("ins_jaw_1", (0, 0, -20), (0, 0, 0), "each"), ("ins_pivot_1", (0, -22, 0), (0, 0, 0), "each")],
         view=(1, -1.0, 0.55), size=(1500, 1250), labels=[("pivot: 1 mm deeper", (0, -57, 84.5), (-60, 230))])
    shot(P, o("a4"), old="bottom_plate", new=[("ins_clamp_*", (0, 0, 22), (0, 0, 0), "each")], view=(1, -1.0, 1.1), size=(1500, 950))

    # B: base
    shot(P, o("b1"), old=BASE, new=[("ref_servo_yaw/*", (0, 0, 46)), ("m2_yaw_*", (0, 0, 66), (0, 0, 0), "none")], view=(1, 1.0, 1.0), turn=FLIP, size=(1500, 1300),
         labels=[("shell upside down", (20, 39, 14), (330, 120))])
    shot(P, o("b2"), old=f"{BASE} {YAW}", new=[("slide_ring", (0, 0, 24)), ("ref_horn_yaw", (0, 0, 50))], view=VIEW, size=(1500, 1150),
         labels=[("horn points to the front", (15, 0, 90), (330, -70)), ("front", (46, 0, 20), (150, 90))])
    shot(P, o("b3"), old=f"{BASE} {YAW} slide_ring ref_horn_yaw", new=[(TURN, (0, 0, 40))], view=VIEW, size=(1500, 1200))
    shot(P, o("b4"), old=f"{BASE} {YAW} slide_ring ref_horn_yaw {TURN}", new=[("retainer_1", (0, 46, 0)), ("retainer_2", (0, -46, 0)), ("scr10_ring_*", (0, 0, 40), (0, 0, 0), "each")],
         view=(1, -1.1, 1.0), size=(1500, 1150))
    shot(P, o("b5"), old=f"{BASE} {YAW} slide_ring ref_horn_yaw {TURN} {RETAIN}", new=[("grommet", (0, 0, 34))], view=(-1, -0.8, 1.0), size=(1500, 1150))
    shot(P, o("b6"), old=f"{BASE} {YAW} slide_ring ref_horn_yaw {TURN} {RETAIN} grommet", new=[("breast breast_black", (22, 0, 0)), ("scr8_breast_1", (52, 0, 0), (0, 0, 0), "none")], view=VIEW, size=(1500, 1150))
