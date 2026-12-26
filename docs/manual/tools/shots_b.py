"""Pictures: head, neck, wiring and closing (steps C, D, E)."""
import os

from shots_a import ARMS, BACK, BASE, BOARD, BREAST, FACE_STACK, FLIP, LEFT, LOWER, PITCH, PLATE, SKULL, TOES, VIEW, YAW, shot


def render(P, out, root):
    o = lambda n: os.path.join(out, n + ".png")
    C1 = f"{SKULL} {PITCH}"
    # C: head
    shot(P, o("c1"), old=SKULL, new=[("ref_servo_pitch/*", (0, 40, 0)), ("m2_pitch_*", (0, 72, 0), (0, 0, 0), "none")], view=(-0.75, 1.3, 0.7), size=(1500, 1100))
    shot(P, o("c2"), old=C1, new=[("ref_horn_pitch", (0, 26, 0))], view=(0.9, 1.3, 0.5), size=(1300, 1150), labels=[("horn points down", (0, 58, 72), (260, 160))])
    shot(P, o("c3"), old="eye_frame", new=[("pcb_display_left/* pcb_display_right/*", (30, 0, 0), (0, 0, 0), "each"), ("ref_plug_*", (-28, 0, 0), (0, 0, 0), "each")], view=(1, -0.9, 0.7), size=(1500, 1050),
         labels=[("pins at the top", (41, -15, 97), (-120, -330))])
    shot(P, o("c4"), old=f"{C1} ref_horn_pitch eye_frame pcb_display_*", new=[("iris", (22, 0, 0)), ("beak", (44, 0, 0), (0, 0, 0), "none"), ("mask", (64, 0, 0), (0, 0, 0), "none")], view=(1, -1.1, 0.6), size=(1600, 1100),
         labels=[("beak: its rim goes behind the mask", (72, 0, 68), (60, 250))])
    shot(P, o("c5"), new=[("brow_*", (0, 0, 0)), ("tuft_*", (-26, 0, 0), (0, 0, 0), "each")], old="", view=(-1, 1.0, 0.5), size=(1400, 900), labels=[("two pins of filament", (20, 30.8, 110.9), (-150, 330))])
    shot(P, o("c6"), old=f"{C1} ref_horn_pitch eye_frame pcb_display_* iris beak mask", new=[("brow_* tuft_*", (24, 0, 0)), ("scr16_face_*", (62, 0, 0), (0, 0, 0), "none")], view=(1, -0.9, 0.5), size=(1500, 1150))

    shot(P, o("c7"), old=f"{C1} ref_horn_pitch {FACE_STACK}", new=[("jaw", (0, 0, -30)), ("scr8_jaw_1", (0, 0, -52), (0, 0, 0), "none")], view=(-1, -1.0, 0.35), size=(1400, 1250),
         labels=[("the wires come out here", (-23.5, 0, 36), (-330, 120))])

    # D: neck
    HEAD = f"{C1} ref_horn_pitch {FACE_STACK} jaw scr8_jaw_1"
    shot(P, o("d1"), old="arm_right", new=[("brg_623zz", (0, 26, 0))], view=(1, 1.3, 0.5), size=(1100, 1100), labels=[("flush with the arm", (0, -8, 84.5), (300, -120))])
    shot(P, o("d2"), old=LOWER, new=[("arm_left", (0, 34, 0)), ("scr16_arm_left_*", (0, 66, 0), (0, 0, 0), "none")], view=LEFT, size=(1500, 1250))
    shot(P, o("d3"), old=f"{LOWER} arm_left scr16_arm_left_*", new=[(HEAD, (0, -40, 0))], view=(1, -0.8, 0.45), size=(1500, 1300))
    shot(P, o("d4"), old=f"{LOWER} arm_left scr16_arm_left_* {HEAD}", new=[("arm_right brg_623zz", (0, -34, 0)), ("scr16_arm_right_* scr10_pivot_1", (0, -66, 0), (0, 0, 0), "none")], view=(1, -1.4, 0.55), size=(1500, 1300))
    shot(P, o("d5"), old=f"{LOWER} arm_* scr16_arm_* brg_623zz scr10_pivot_1 {HEAD}", new=[("ear_disc_left", (0, 22, 0), (0, 0, 0), "none"), ("ear_cap_left", (0, 44, 0))], view=LEFT, size=(1500, 1250))

    # E: wires and closing
    UPPER = f"{LOWER} {ARMS} brg_623zz scr10_pivot_1 {HEAD}"
    shot(P, o("e1"), old=UPPER, new=[("ref_loom", (0, 0, 0))], view=(-1, -0.75, 0.3), size=(1500, 1250),
         labels=[("a loose loop, 60 mm of wire", (-35, 0, 58.5), (-420, 40))])
    shot(P, o("e2"), old=PLATE, new=[("pcb_s2_mini/*", (0, 0, 26)), ("board_clamp", (0, 0, 48)), ("scr8_clamp_*", (0, 0, 66), (0, 0, 0), "none"), ("ref_capacitor", (0, 0, 40))], view=(1, -1.0, 1.0), size=(1500, 1200),
         labels=[("USB-C at the back", (-37, 0, 38), (-230, -150))])
    shot(P, o("e3"), old=f"{PLATE} {BOARD}", new=[("coin_ballast_*", (0, 0, 42), (0, 0, 0), "each")], view=(1, -1.0, 1.0), size=(1500, 1150))
    shot(P, o("e4"), old=BASE, new=[(TOES, (0, 0, 24), (0, 0, 0), "each")], view=(1, 1.0, 0.9), turn=FLIP, size=(1500, 1100))
    shot(P, o("e5"), old=f"{BASE} {YAW} {BREAST} {TOES}", new=[(f"{PLATE} {BOARD} coin_ballast_*", (0, 0, 50)), ("foot_ring", (0, 0, 74), (0, 0, 0), "none"), ("scr10_plate_*", (0, 0, 98), (0, 0, 0), "none")],
         view=(1, 1.0, 0.55), turn=FLIP, size=(1300, 1400), labels=[("lay the robot on its face, on a cloth", (30, 28, 30), (330, 160))])
    DONE = f"{UPPER} ref_loom {TOES} {PLATE} {BOARD} foot_ring scr10_plate_*"
    shot(P, o("c8"), old="crown", new=[("coin_trim_1", (0, 0, -30))], view=(1, -0.9, -0.55), size=(1300, 1000), labels=[("pocket behind the rear wall", (-24, 9, 74), (-290, 130))])
    shot(P, o("e6"), old=DONE, new=[("crown coin_trim_1", (0, 0, 44)), ("feather_*", (0, 0, 62), (0, 0, 0), "none"), ("scr10_crown_1", (0, 0, 80), (0, 0, 0), "none")], view=(-0.8, -1.1, 0.75), size=(1400, 1500))
    _ = BACK, BASE, BREAST, FLIP, VIEW
