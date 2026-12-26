"""What turns with yaw, robot frame: the turntable with its tower, the wire grommet, two arms, the ear discs."""
import cadquery as cq

import geom as g
import layout as L
from common import Z, both, horn_pocket, insert_hole, screw_hole, sector


def turntable():
    s = g.union(g.cyl((0, 0, L.DISC_Z), (0, 0, 1), 2 * L.FLANGE_R, L.FLANGE_T), g.cyl((0, 0, L.DISC_Z), (0, 0, 1), 2 * L.HUB_R, L.HUB_TOP - L.DISC_Z))
    x0, x1 = L.TOWER_X
    ty = L.TOWER_Y
    inner = 19.2                                       # the two cheeks take the inserts, low in between: room for the chin
    prof = [(-ty, L.HUB_TOP - 1), (ty, L.HUB_TOP - 1), (ty, L.TOWER_TOP), (inner, L.TOWER_TOP), (inner - 4.5, L.BAR_TOP), (-inner + 4.5, L.BAR_TOP), (-inner, L.TOWER_TOP), (-ty, L.TOWER_TOP)]
    tower = g.yz_prism(prof, x0, x1).intersect(g.prism(g.chamfered_rect((x1 - x0) / 2, ty, 1.6, (x0 + x1) / 2, 0), cq.Plane(origin=(0, 0, 30)), 60))
    s = g.union(s, tower)
    pocket = horn_pocket(L.HORN_YAW_Z + L.MG["horn_h"] + 0.4 - L.DISC_Z + 1).translate(cq.Vector(0, 0, L.DISC_Z - 1))
    s = s.cut(pocket)                                  # the horn points forward when the robot looks forward
    s = s.cut(sector(L.GROM_R[0] - 0.05, L.GROM_R[1] + 0.05, L.WIRE_HALF + 0.2, 30, 60).intersect(g.box(-40, x0 - 0.5, -40, 40, 0, 90)))
    for x, z in L.ARM_SCREWS:
        s = s.cut(both(insert_hole((x, ty, z), (0, -1, 0), side=True)))
    return s.clean()


def grommet():
    """TPU: keeps ten wires off the edges, and is the last stop at the end of its slot in the roof."""
    z0, z1 = L.ROOF_Z - L.ROOF_T - 0.6, L.HUB_TOP
    body = sector(*L.GROM_R, L.WIRE_HALF, z0, z1)
    collar = sector(L.GROM_R[0] - 0.6, L.GROM_R[1] + 1.4, L.WIRE_HALF + 4.0, z1, z1 + 1.2)
    r, a = L.WIRE_IN
    hole = sector(L.WIRE_R - r / 2, L.WIRE_R + r / 2, 19.0, z0 - 1, z1 + 5)
    s = g.union(body, collar).cut(hole).intersect(g.box(-60, L.TOWER_X[0] - 0.3, -40, 40, 0, 90))
    return s.clean()


def _arm_profile():
    f0, f1 = L.ARM_FOOT
    x0, x1 = L.TOWER_X
    foot = [(x0 - 1.5, f0), (x1 + 1.5, f0), (x1 + 1.5, f1 - 2), (x1 - 0.5, f1), (x0 + 0.5, f1), (x0 - 1.5, f1 - 2)]
    blade = [(x0 - 1.5, f0), (x1 + 1.5, f0), (x1 + 2.5, 54.0), (10.0, 63.5), (12.2, Z - 5.5), (12.2, Z + 5.5), (5.6, Z + 12.4), (-6.0, Z + 11.0), (-11.8, Z + 4.5), (-11.8, Z - 5.5), (x0 - 4.0, 62.0), (x0 - 4.0, 50.0)]
    return foot, blade


def arm(side):
    """side 1: left, with the horn's pocket. side -1: right, with the bearing's seat. Prints on its outer face."""
    foot, blade = _arm_profile()
    s = g.xz_prism(blade, L.ARM_Y0, L.ARM_Y1, 1.6)
    s = g.union(s, g.xz_prism(foot, L.TOWER_Y + 0.05, L.ARM_Y0 + 0.5))
    s = s.cut(g.xz_prism([(-3.5, 59.5), (4.5, 59.5), (3.2, 62.4), (-2.6, 62.4)], L.ARM_Y1 - 1.0, L.ARM_Y1 + 1))   # two marks outside, only for the look
    s = s.cut(g.xz_prism([(-4.6, 55.4), (5.6, 55.4), (4.9, 57.6), (-4.1, 57.6)], L.ARM_Y1 - 1.0, L.ARM_Y1 + 1))
    for x, z in L.ARM_SCREWS:                          # M3x16: 10.3 mm of arm under the head
        s = s.cut(screw_hole((x, L.TOWER_Y, z), (0, 1, 0), 30, head_from=10.3))
    s = s.cut(g.cyl((0, L.ARM_Y0 - 1, Z), (0, 1, 0), L.EAR_HOLE, 20))
    if side > 0:
        depth = L.HORN_Y + L.MG["horn_h"] + 0.4 - L.ARM_Y0
        p = horn_pocket(depth + 1).rotate(cq.Vector(0, 0, 0), cq.Vector(1, 0, 0), -90).rotate(cq.Vector(0, 0, 0), cq.Vector(0, 1, 0), 90)
        return s.cut(p.translate(cq.Vector(0, L.ARM_Y0 - 1, Z))).clean()                   # the arm of the horn points down
    s = s.cut(g.cyl((0, L.ARM_Y0 - 1, Z), (0, 1, 0), L.SEAT_D, L.SEAT_H + 1))
    s = s.cut(cq.Solid.makeCone(L.SEAT_D / 2 + 0.4, L.SEAT_D / 2, 0.4, cq.Vector(0, L.ARM_Y0 - 0.001, Z), cq.Vector(0, 1, 0)))
    return g.mirror_y(s).clean()


def ears(side):
    """A white disc and an orange cap whose stem goes through it into the arm: press, or a drop of glue."""
    pl = cq.Plane(origin=(0, L.ARM_Y1 + 0.02, Z), xDir=(1, 0, 0), normal=(0, 1, 0))
    disc = g.ring(pl, 18.0, L.EAR_HOLE + 0.1, 2.0, ch=0.9)
    cap = g.prism(g.hexagon(5.4, 0, 0, 0), cq.Plane(origin=(0, L.ARM_Y1 + 2.05, Z), xDir=(1, 0, 0), normal=(0, 1, 0)), 1.6, ch_top=0.6)
    cap = g.union(cap, g.cyl((0, L.ARM_Y1 - 0.9, Z), (0, 1, 0), L.EAR_HOLE - 0.1, 3.2))
    return (disc, cap) if side > 0 else (g.mirror_y(disc), g.mirror_y(cap))
