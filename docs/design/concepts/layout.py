"""The numbers the three concepts were drawn with, frozen on 25 December 2026. The robot itself: hardware/params.toml."""
import math

AXIS_Z = 78.0

# MG90S, from olivaw_parts (docs/cad-parts.md): z = 0 on the underside of the tabs, the shaft on z, the case along +x.
MG = dict(len=22.8, wid=12.2, below=15.9, above=6.6, tab_t=2.5, tab_span=32.5, tab_pitch=27.8, shaft_from_end=5.9,
          boss_d=11.8, seat=10.6, horn_h=4.5, horn_hub_d=7.6, arm_len=16.0, root_w=5.6, tip_w=4.0)

# ---------------------------------------------------------------- base, from the desk up
FLOOR = 2.4                                     # bottom plate
ROOF_Z = 34.0                                   # top of the base
ROOF_T = 3.0
HORN_YAW_Z = ROOF_Z + 0.2                       # the yaw horn lies just above the roof
SERVO_YAW_Z = HORN_YAW_Z - MG["seat"]           # underside of the yaw servo's tabs
BASE_R = 46.0                                   # half the footprint, across the flats
# turntable: a flange that slides on a raised ring, held down by two half rings
RING_H, RING_R = 0.6, (24.0, 30.0)
DISC_Z = ROOF_Z + RING_H
FLANGE_R, FLANGE_T, HUB_R = 31.0, 3.0, 27.5
HUB_TOP = 42.0
WIRE_R, WIRE_W, WIRE_L = 17.25, 7.0, 13.0       # the wire port in the turntable: its radius, width, length along the arc
# ---------------------------------------------------------------- head, in the head frame
SKULL_Y = 21.5                                  # outer face of the skull's side plates: the pitch servo's tabs lie on it
HORN_Y = SKULL_Y + MG["seat"]                   # inner end of the pitch horn (32.1)
ARM_Y0, ARM_T = 32.6, 7.0                       # inner face and thickness of the yoke arms
ARM_Y1 = ARM_Y0 + ARM_T
FACE_X = 22.0                                   # front of the face plate
FACE_T = 2.0
EYE_Y = 15.0                                    # half the distance between the eyes
BOARD_Z = 2.0                                   # centre of the display boards
BOARD_T, GLASS_T = 1.2, 1.6                     # board; glass and its tape
BOARD_X = FACE_X - FACE_T - GLASS_T - BOARD_T   # underside (the back) of the boards
EYE_Z = BOARD_Z + 0.4                           # centre of the lit area
WINDOW = (23.4, 12.6)                           # window over the 21.74 x 10.86 lit area


def deg(a):
    return math.radians(a)
