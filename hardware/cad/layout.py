"""Where everything sits, worked out from ../params.toml. No shapes here, only numbers.

Robot frame at zero: x forward (where the face looks), y left, z up from the desk, the yaw axis on z.
Head frame: the same directions, its origin where the pitch axis crosses the yaw axis (robot z = AXIS_Z).
"""
import math
import pathlib
import tomllib

HERE = pathlib.Path(__file__).parent
P = tomllib.loads((HERE.parent / "params.toml").read_text())
SIZE, JOINTS, FIT, BASE, HEAD = P["size"], P["joints"], P["fit"], P["base"], P["head"]
AXIS_Z = JOINTS["pitch_axis_z_mm"]

# MG90S, as in olivaw_parts: z = 0 on the underside of the tabs, the shaft on z, the case along +x.
MG = dict(len=22.8, wid=12.2, below=15.9, above=6.6, tab_t=2.5, tab_span=32.5, tab_pitch=27.8, shaft_from_end=5.9,
          boss_d=11.8, seat=10.6, horn_h=4.5, horn_hub_d=7.6, arm_len=16.0, root_w=5.6, tip_w=4.0)
MG_X0, MG_X1 = -MG["shaft_from_end"], MG["len"] - MG["shaft_from_end"]      # the case along x
MG_XC = (MG_X0 + MG_X1) / 2                                                 # middle between the tab holes
INSERT_L = 5.7
HEAD_D, HEAD_H = 5.7, 1.65                       # M3 button head

# ================================================================ base, from the desk up (robot frame)
FOOT = BASE["foot_mm"]
PLATE_T = BASE["floor_mm"]
PLATE_TOP = FOOT + PLATE_T                       # the shell stands here
ROOF_Z, ROOF_T, WALL = BASE["roof_z_mm"], 3.0, 2.2
R_LOW, R_MID, R_TOP = 40.6, BASE["half_width_mm"], 40.0       # octagon, across the flats / 2
Z_KNEE, Z_WIDE = 12.5, 26.0                      # vertical up to the knee, out to the widest, back in to the roof
COLUMNS = ((31.8, 0.0), (-15.0, 31.4), (-15.0, -31.4))        # screws from below
COLUMN_R = 4.0
RING_SCREWS = [(35.0 * math.cos(math.radians(a)), 35.0 * math.sin(math.radians(a))) for a in (35, 145, 215, 325)]
HORN_YAW_Z = ROOF_Z + 0.2                        # inner end of the yaw horn
SERVO_YAW_Z = HORN_YAW_Z - MG["seat"]            # underside of the yaw servo's tabs
# bottom plate
BOARD = (34.3, 25.4, 1.6)                        # S2 Mini
BOARD_X = -20.1                                  # its centre
BOARD_LEDGE = 2.0                                # room for the solder joints under it
BOARD_Z = PLATE_TOP + BOARD_LEDGE
USB_Z = BOARD_Z + BOARD[2] + 1.6
USB_HOLE = (13.0, 8.0)                           # the plug's rubber body goes in, not only its metal part
CLAMP_X, CLAMP_Y, CLAMP_Z = -10.0, 17.5, 11.0    # the bar over the board, its two screws, top of their posts
WELL_D = BASE["coin_max_mm"] + 1.0
WELL_WALL, WELL_TOP = 1.6, 27.5
WELLS = ((9.6, 21.0), (9.6, -21.0))
CAP = (30.0, 14.0, 10.0, 20.0)                   # 1000 uF capacitor: x, y, diameter, height
BUZZER = (29.0, -13.0, 12.0, 8.2)                # optional
TOES = (0, 45, -45, 135, -135)
TOE_W, TOE_TOP, TOE_SWAP = 10.0, 11.5, 44.5      # width, height, and from here outwards they are black
BREAST_Z = 19.0                                  # its one screw
PLATE_Z = 20.0                                   # middle of the name plate, at the back
# turntable
RING_H, RING_T, RING_R = 0.6, 1.2, (24.0, 30.0)  # the slide ring stands RING_H proud of the roof
DISC_Z = ROOF_Z + RING_H
FLANGE_R, FLANGE_T, HUB_R = 31.0, 3.0, 27.5
FLANGE_TOP = DISC_Z + FLANGE_T
HUB_TOP = FLANGE_TOP + 3.0
CLAMP_GAP = FIT["sliding_mm"]                    # retainer over flange
RET_TOP, RET_R = HUB_TOP - 0.6, (28.2, 39.0)     # the two half rings that hold the flange down
WIRE_R, WIRE_HALF, WIRE_IN = 17.25, 23.5, (5.0, 11.0)         # grommet: middle radius, half its angle, the hole (radial, along)
GROM_R = (13.15, 21.35)
STOP = BASE["yaw_stop_deg"]
# neck: a tower on the turntable, an arm on each side
TOWER_Y, TOWER_X = 26.0, (-11.5, 12.5)
TOWER_TOP, BAR_TOP = 52.6, 46.4
ARM_SCREWS = ((-6.5, 48.3), (7.5, 48.3))         # x, z
ARM_Y0, ARM_T = 32.6, 7.0                        # inner face and thickness beside the head
ARM_Y1 = ARM_Y0 + ARM_T
ARM_FOOT = (44.0, 53.2)                          # z of the foot, which reaches in to the tower
SEAT_D, SEAT_H = FIT["bearing_623_seat_mm"], 4.0
EAR_HOLE = 7.0

# ================================================================ head (head frame)
SKULL_Y = 21.5                                   # the pitch servo's tabs lie on this plane
PLATE_Y = 16.5                                   # inner face of that plate
HORN_Y = SKULL_Y + MG["seat"]                    # 32.1
FLANGE_X = (7.5, 10.5)                           # skull: the plate behind the eyes
FRAME_X = (10.5, 16.0)                           # eye frame: holds the two displays, open to the front
IRIS_X = (16.0, 17.6)                            # black plate against the glass
MASK_X = (17.6, 20.0)                            # white front
SHROUD_X = 25.0                                  # front of the white rings round the eyes
GLASS_X = FRAME_X[1]                             # the glass touches the iris plate
DISPLAY_T = 2.8                                  # glass, tape and board
BACK_X = GLASS_X - DISPLAY_T                     # back of the boards (13.2)
EYE_Y = HEAD["eye_spacing_mm"] / 2
EYE_BOARD_Z = 0.0                                # centre of the boards
EYE_Z = EYE_BOARD_Z + 0.4                        # centre of the lit area
WINDOW = (22.4, 11.8)                            # over the 21.74 x 10.86 lit area
SHROUD_R = (14.7, 16.7)                          # hexagons, across the corners / 2
FACE_SCREWS = ((19.5, -17.6), (-19.5, -17.6), (19.0, 17.3), (-19.0, 17.3))     # y, z
FACE_BOSS = 6.5                                  # depth of their insert bosses in the skull
HALF, H_WALL = HEAD["half_width_mm"], HEAD["wall_mm"]
HOOD_FRONT = FLANGE_X[1] - 0.3                   # crown and jaw stop just behind the eye frame
Z_TOP, Z_BOT, X_REAR = 23.2, -24.0, -29.0         # lower than the servo is: the ears are heavy
C_UP, C_LOW = 45.8, 45.8                         # upper and lower side facets: y + z = C_UP, y - z = C_LOW
COLUMN_X = (-10.0, -1.0)                         # the post that holds crown and jaw, one screw each
HOOD_SCREW_X = -5.5
SPLIT_X, SPLIT_LOW = -14.5, -13.0                # crown and jaw meet at z = 0, behind this x at SPLIT_LOW
PIVOT_D = 9.4                                    # boss on the right, its insert takes the pivot screw
COIN = (BASE["coin_max_mm"] + 0.5, 4.6)          # trim pocket inside the crown's rear wall: width, depth


def deg(a):
    return math.radians(a)
