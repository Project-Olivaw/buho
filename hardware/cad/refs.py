"""Bought parts in their places, from the makerkit's library (olivaw_parts), for pictures, collision check and mass.
Names follow the kit: ref_ servos and wires, pcb_ boards, brg_ bearings, ins_ inserts, scrNN_ M3 screws NN mm long, coin_ ballast."""
import cadquery as cq

import geom as g
import layout as L
import olivaw_parts as op
from common import PITCH_SERVO, SERVO_HOLES, V

M3 = dict(head_d=L.HEAD_D, head_h=L.HEAD_H, d=3.0)


def screw(p, axis, length):
    """M3 button head: p is under the head, axis points from the tip to the head."""
    a = V(*axis).normalized()
    p = V(*p)
    head = cq.Solid.makeCylinder(M3["head_d"] / 2, 0.7, p, a).fuse(cq.Solid.makeCone(M3["head_d"] / 2, M3["head_d"] / 3.1, M3["head_h"] - 0.7, p + a * 0.7, a))
    ref = V(0, 0, 1) if abs(a.z) < 0.9 else V(1, 0, 0)
    socket = cq.Workplane(cq.Plane(origin=p + a * 0.6, xDir=ref.cross(a), normal=a)).polygon(6, 2.3).extrude(3).val()
    return head.cut(socket).fuse(cq.Solid.makeCylinder(M3["d"] / 2, length, p - a * length, a)).clean()


def insert(p, axis):
    """p: centre of its outer face, axis: out of the part."""
    pl = cq.Plane(origin=p, xDir=(V(0, 0, 1) if abs(V(*axis).z) < 0.9 else V(1, 0, 0)).cross(V(*axis)), normal=axis)
    return op.get("m3_insert", detail="simple").compound(cq.Location(pl))


def _add(out, name, shape, group, colour, grams, subs=None):
    """subs: [(finish, shape)] for parts from the library: the manual and the renders colour each piece."""
    out.append(dict(name=name, shape=shape, group=group, colour=colour, grams=grams, printed=False, subs=subs))


def _add_part(out, name, part, loc, group, grams, keep=lambda leaf, s: True):
    subs = [(leaf, s.moved(loc)) for leaf, s in part.subs if keep(leaf, s)]
    _add(out, name, cq.Compound.makeCompound([q for _, s in subs for q in s.Solids()]), group, None, grams, subs)


def _servo_keep(leaf, s):
    """Without lead and plug: they bend away, and the wiring page draws them."""
    return "wire" not in leaf and "plug" not in leaf


def tap(p, axis):
    """The servo's own small screw, 2 x 8 mm."""
    a = V(*axis).normalized()
    return cq.Solid.makeCylinder(2.0, 1.4, V(*p), a).fuse(cq.Solid.makeCylinder(0.95, 8.0, V(*p) - a * 8.0, a)).clean()


def base_parts(detail):
    out = []
    servo = op.get("mg90s", detail=detail, horn=None, lead_mm=8.0)
    _add_part(out, "ref_servo_yaw", servo, op.loc(z=L.SERVO_YAW_Z), "base", 13.4, _servo_keep)
    for i, x in enumerate(SERVO_HOLES):
        _add(out, f"m2_yaw_{i + 1}", tap((x, 0, L.SERVO_YAW_Z), (0, 0, -1)), "base", "steel", 0.2)
    _add_part(out, "pcb_s2_mini", op.get("esp32_s2_mini", detail=detail), op.loc(L.BOARD_X, 0, L.BOARD_Z), "base", 3.0)
    x, y, d, h = L.CAP
    _add(out, "ref_capacitor", g.cyl((x, y, L.PLATE_TOP), (0, 0, 1), d, h), "base", "#26305A", 2.0)
    for i, (x, y) in enumerate(L.WELLS):
        _add(out, f"coin_ballast_{i + 1}", g.cyl((x, y, L.PLATE_TOP), (0, 0, 1), 23.7, 15.0), "base", "steel", L.BASE["ballast_g"] / 2)
    for i, (x, y) in enumerate(L.COLUMNS):
        _add(out, f"scr10_plate_{i + 1}", screw((x, y, L.FOOT - 1.0), (0, 0, -1), 10), "base", "steel", 0.7)
        _add(out, f"ins_plate_{i + 1}", insert((x, y, L.PLATE_TOP), (0, 0, -1)), "base", None, 0.3)
    for i, (x, y) in enumerate(L.RING_SCREWS):
        _add(out, f"scr10_ring_{i + 1}", screw((x, y, L.RET_TOP - 1.75), (0, 0, 1), 10), "base", "steel", 0.7)
        _add(out, f"ins_ring_{i + 1}", insert((x, y, L.ROOF_Z), (0, 0, 1)), "base", None, 0.3)
    for i, sy in enumerate((1, -1)):
        _add(out, f"scr8_clamp_{i + 1}", screw((L.CLAMP_X, sy * L.CLAMP_Y, L.CLAMP_Z + 2.2), (0, 0, 1), 8), "base", "steel", 0.6)
        _add(out, f"ins_clamp_{i + 1}", insert((L.CLAMP_X, sy * L.CLAMP_Y, L.CLAMP_Z), (0, 0, 1)), "base", None, 0.3)
    from base import _facet
    f = _facet(L.BREAST_Z)
    n = f.zDir
    _add(out, "scr8_breast_1", screw((f.origin + n * 3.25).toTuple(), n.toTuple(), 8), "base", "steel", 0.6)
    _add(out, "ins_breast_1", insert(f.origin.toTuple(), n.toTuple()), "base", None, 0.3)
    return out


def neck_parts(detail):
    out = []
    _add(out, "ref_horn_yaw", _horn(L.SERVO_YAW_Z), "neck", "#E9E6DF", 0.5)
    b = op.get("bearing_623zz", detail="simple")
    z0, z1 = b.envelope[4:]
    pl = cq.Plane(origin=(0, -(L.ARM_Y0 + L.SEAT_H / 2 - (z0 + z1) / 2), L.AXIS_Z), xDir=(1, 0, 0), normal=(0, -1, 0))
    _add(out, "brg_623zz", b.compound(cq.Location(pl)), "neck", None, 1.6)
    for side, n in ((1, "left"), (-1, "right")):
        for i, (x, z) in enumerate(L.ARM_SCREWS):
            _add(out, f"scr16_arm_{n}_{i + 1}", screw((x, side * (L.TOWER_Y + 10.3), z), (0, side, 0), 16), "neck", "steel", 1.0)
            _add(out, f"ins_arm_{n}_{i + 1}", insert((x, side * L.TOWER_Y, z), (0, side, 0)), "neck", None, 0.3)
    return out


def _horn(z_tabs):
    m = L.MG
    hub = g.cyl((0, 0, z_tabs + m["seat"]), (0, 0, 1), m["horn_hub_d"], m["horn_h"])
    arm = g.prism([(0, -m["root_w"] / 2), (14.4, -m["tip_w"] / 2), (15.6, -1.0), (15.6, 1.0), (14.4, m["tip_w"] / 2), (0, m["root_w"] / 2)], cq.Plane(origin=(0, 0, z_tabs + m["seat"])), 1.6)
    return g.union(hub, arm)


def head_parts(detail):
    out = []
    servo = op.get("mg90s", detail=detail, horn=None, lead_mm=8.0)
    _add_part(out, "ref_servo_pitch", servo, PITCH_SERVO, "head", 13.4, _servo_keep)
    for i, x in enumerate(SERVO_HOLES):
        _add(out, f"m2_pitch_{i + 1}", tap((-x, L.SKULL_Y + L.MG["tab_t"], 0), (0, 1, 0)), "head", "steel", 0.2)
    _add(out, "ref_horn_pitch", _horn(0.0).rotate(V(0, 0, 0), V(0, 0, 1), -90).moved(PITCH_SERVO), "horn", "#E9E6DF", 0.5)
    for sy, n in ((1, "left"), (-1, "right")):
        d = op.get("ssd1306_096", detail=detail)
        pl = cq.Plane(origin=(L.BACK_X, sy * L.EYE_Y, L.EYE_BOARD_Z), xDir=(0, 1, 0), normal=(1, 0, 0))
        _add_part(out, f"pcb_display_{n}", d, cq.Location(pl), "head", 3.0)
        plug = g.box(L.BACK_X - 2.6 - 14.0, L.BACK_X - 2.6, sy * L.EYE_Y - 5.1, sy * L.EYE_Y + 5.1, L.EYE_BOARD_Z + 12.4 - 1.3, L.EYE_BOARD_Z + 12.4 + 1.3)
        _add(out, f"ref_plug_{n}", plug, "head", "black", 0.6)                 # the 4-pin plug on its pins, 14 mm long
    for i, (y, z) in enumerate(L.FACE_SCREWS):
        x = L.MASK_X[1] + (1.85 if z > 0 else 0.0)
        _add(out, f"scr16_face_{i + 1}", screw((x, y, z), (1, 0, 0), 16), "head", "steel", 1.0)
        _add(out, f"ins_face_{i + 1}", insert((L.FLANGE_X[1], y, z), (1, 0, 0)), "head", None, 0.3)
    zt, zb = L.Z_TOP - L.H_WALL - 0.25, L.Z_BOT + L.H_WALL + 0.25
    _add(out, "scr10_crown_1", screw((L.HOOD_SCREW_X, 0, L.Z_TOP + 2.25), (0, 0, 1), 10), "head", "steel", 0.7)
    _add(out, "scr8_jaw_1", screw((L.HOOD_SCREW_X, 0, L.Z_BOT), (0, 0, -1), 8), "head", "steel", 0.6)
    _add(out, "ins_crown_1", insert((L.HOOD_SCREW_X, 0, zt), (0, 0, 1)), "head", None, 0.3)
    _add(out, "ins_jaw_1", insert((L.HOOD_SCREW_X, 0, zb), (0, 0, -1)), "head", None, 0.3)
    _add(out, "ins_pivot_1", insert((0, -(L.ARM_Y0 - 1.0), 0), (0, -1, 0)), "head", None, 0.3)
    _add(out, "scr10_pivot_1", screw((0, -(L.ARM_Y0 + L.SEAT_H), 0), (0, -1, 0), 10), "head", "steel", 0.7)
    x = L.X_REAR + L.H_WALL
    _add(out, "coin_trim_1", g.cyl((x + 0.2, 0, L.SPLIT_LOW + 0.2 + 12.0), (1, 0, 0), 23.7, 4.0), "head", "steel", L.HEAD["trim_g"])
    return out


def wires():
    """The loop between base and head at rest: ten thin wires in a loose sleeve. Robot frame, only for pictures."""
    return g.sleeve([(-17.2, 0, 42.0), (-18.5, 0, 47.5), (-29.0, 0, 51.5), (-34.5, 0, 58.5), (-29.0, 0, 62.8), (-22.0, 0, 67.0)], 5.0, pitch=2.2, wall=0.6)
