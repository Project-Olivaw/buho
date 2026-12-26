"""Every part once, with its joint frame, colour, material and mass. build.py, check.py, the pictures and the simulator meshes use this list.

group: base stays, neck turns with yaw, head turns with yaw and pitch, horn is the pitch horn (it stays with the neck).
Shapes of base and neck are in the robot frame, those of head and horn in the head frame.
"""
import cadquery as cq

import armour
import base
import geom as g
import head
import layout as L
import neck
import refs

DENSITY = {"PLA+": 1.24, "TPU": 1.21}                 # g/cm3
WALLS_MM, INFILL = 1.25, 0.15                         # about three walls, as the print presets do it


def grams(shape, material="PLA+"):
    """Mass as printed, estimated: solid near every surface, INFILL inside. The slicer's number replaces it later."""
    v, a = shape.Volume(), shape.Area()
    solid = min(v, a * WALLS_MM)
    return (solid + (v - solid) * INFILL) / 1000 * DENSITY[material]


def printed():
    out = []

    def add(name, shape, group, colour, material="PLA+", part=None):
        out.append(dict(name=name, shape=shape, group=group, colour=colour, material=material, part=part or name, printed=True, grams=grams(shape, material)))
    add("shell", base.shell(), "base", "white")
    add("bottom_plate", base.bottom_plate(), "base", "black")
    add("foot_ring", base.foot_ring(), "base", "tpu", "TPU")
    a, b = base.breast()
    add("breast", a, "base", "orange")
    add("breast_black", b, "base", "black", part="breast")
    plate, letters = base.name_plate()
    add("name_plate", plate, "base", "orange")
    add("name_plate_black", letters, "base", "black", part="name_plate")
    add("board_clamp", base.board_clamp(), "base", "black")
    add("slide_ring", base.slide_ring(), "base", "white")
    r = base.retainers()
    add("retainer_1", r[0], "base", "orange", part="retainer")
    add("retainer_2", r[1], "base", "orange", part="retainer")
    a, b = base.toe()
    for i, t in enumerate(L.TOES):
        add(f"toe_{i + 1}", base.turn_z(a, t), "base", "orange", part="toe")
        add(f"toe_{i + 1}_black", base.turn_z(b, t), "base", "black", part="toe")
    add("turntable", neck.turntable(), "neck", "black")
    add("grommet", neck.grommet(), "neck", "tpu", "TPU")
    for side, n in ((1, "left"), (-1, "right")):
        add(f"arm_{n}", neck.arm(side), "neck", "black")
        d, c = neck.ears(side)
        add(f"ear_disc_{n}", d, "neck", "white", part="ear_disc")
        add(f"ear_cap_{n}", c, "neck", "orange", part="ear_cap")
    add("skull", head.skull(), "head", "black")
    add("eye_frame", head.eye_frame(), "head", "white")
    add("iris", head.iris(), "head", "black")
    add("mask", head.mask(), "head", "white")
    add("beak", head.beak(), "head", "yellow")
    add("crown", armour.crown(), "head", "white")
    add("jaw", armour.jaw(), "head", "white")
    for (n, s), c in zip(armour.feathers().items(), ("black", "orange", "black")):
        add(n, s, "head", c)
    for side, n in ((1, "left"), (-1, "right")):
        add(f"brow_{n}", armour.brow(side), "head", "orange")
        add(f"tuft_{n}", armour.tuft(side), "head", "black")
    return out


def bought(detail="simple"):
    return refs.base_parts(detail) + refs.neck_parts(detail) + refs.head_parts(detail)


def everything(detail="simple"):
    return printed() + bought(detail)


def placed(part, yaw=0.0, pitch=0.0):
    """The part's shape in the robot frame with the joints at yaw and pitch (degrees; up is positive)."""
    s, grp = part["shape"], part["group"]
    o = cq.Vector(0, 0, 0)
    if grp == "head":
        s = s.rotate(o, cq.Vector(0, 1, 0), -pitch)
    if grp in ("head", "horn"):
        s = s.translate(cq.Vector(0, 0, L.AXIS_Z))
    if grp != "base" and yaw:
        s = s.rotate(o, cq.Vector(0, 0, 1), yaw)
    return s


_ = g
