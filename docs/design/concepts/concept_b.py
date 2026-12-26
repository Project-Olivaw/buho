"""Concept B, OWL: a watcher. Two tall hexagonal eye shrouds, a V of brow blades that ends in ear tufts, a small beak,
crown plates that overlap like feathers. The base is a perch: an octagon with a plated breast and five toes."""
import math

import cadquery as cq

from common import PT, L, Z, eyes, g, screw, up
from shared_body import arm, disc_y, pitch_servo, poly_base, turntable


def front(x, y=0.0, z=0.0, n=(1, 0, 0)):
    return cq.Plane(origin=(x, y, z), xDir=(0, 1, 0), normal=n)


def hood_planes():
    P = [PT((1, 0, 0), (19.5, 0, 0)), PT((-1, 0, 0), (-27, 0, 0)), PT((0, 0, 1), (0, 0, 23.5)), PT((0, 0, -1), (0, 0, -20.0)),
         PT((-1, 0, 1), (-27, 0, 7)), PT((-1, 0, -1.2), (-27, 0, -6)), PT((-0.4, 0, 1), (-6, 0, 23.0))]
    for s in (1, -1):
        P += [PT((0, s, 0), (0, s * 31.5, 0)), PT((0, s, 0.8), (0, s * 31.5, 11)), PT((0, s, -0.9), (0, s * 31.5, -9)), PT((-1, s, 0), (-27, s * 14, 0)),
              PT((-0.45, s, 0), (-14, s * 31.0, 0)), PT((-0.8, s, 0.9), (-22, s * 18, 13))]
    return P


def shroud(sy):
    y, z = sy * L.EYE_Y, L.EYE_Z
    r_out, r_in = 16.7, 13.6
    hexa = g.hexagon(r_out, 0, 0, 30)
    ring = g.prism(hexa, front(17.0, y, z), 10.0, ch_top=1.6).cut(g.prism(g.hexagon(r_in, 0, 0, 30), front(10.0, y, z), 30.0))
    disc = g.prism(g.hexagon(r_in + 0.1, 0, 0, 30), front(17.0, y, z), 6.0)
    # the dished black iris, down to the window
    w, h = 23.0, 12.4
    dish = cq.Workplane(front(18.6, y, z)).polyline(g.chamfered_rect(w / 2, h / 2, 2.2)).close().extrude(20).val()
    big = cq.Workplane(front(20.4, y, z)).polyline(g.offset_poly(g.hexagon(r_in, 0, 0, 30), -1.3)).close().extrude(20).val()
    return ring, disc.cut(dish).cut(big)


def brow(sy):
    pts = [(1.0, 7.0), (4.0, 5.6), (9.5, 14.0), (18.5, 20.2), (30.5, 22.0), (36.0, 40.0), (28.5, 31.5), (14.0, 26.6), (4.5, 18.5), (1.0, 13.5)]
    s = g.prism(g.ccw(pts), front(20.5, n=(1, 0, 0.12)), 8.0, ch_top=0.9)
    tuft = g.prism(g.ccw([(19.0, 21.0), (31.2, 20.0), (35.2, 37.0), (28.0, 30.5)]), front(5.0, n=(1, 0, 0.12)), 15.0, ch_top=1.0, ch_bot=1.0)
    return (s, tuft) if sy > 0 else (g.mirror_y(s), g.mirror_y(tuft))


def parts():
    out = {}
    hp = hood_planes()
    hood = g.hull(hp)
    for cutter in (g.box(-10.4, -9.6, -60, 60, -60, 60),):
        hood = hood.cut(g.hull(hp).cut(g.hull(g.hull_grow(hp, -0.9))).intersect(cutter))
    for sy in (1, -1):
        hood = hood.cut(g.prism(g.hexagon(16.7, 0, 0, 30), front(16.9, sy * L.EYE_Y, L.EYE_Z), 20.0))
    out["h_hood"] = (up(hood), "white")
    for sy, n in ((1, "L"), (-1, "R")):
        ring, iris = shroud(sy)
        out[f"h_shroud_{n}"] = (up(ring), "white")
        out[f"h_iris_{n}"] = (up(iris), "black")
        b, t = brow(sy)
        out[f"h_brow_{n}"] = (up(b), "orange")
        out[f"h_tuft_{n}"] = (up(t), "black")
    out |= {k: (up(s), c) for k, (s, c) in eyes(18.9, w=9.4, h=9.8, look=0.0).items()}
    beak = g.prism([(-4.6, 0), (-0.9, -13.0), (0.9, -13.0), (4.6, 0), (2.0, 2.6), (-2.0, 2.6)], front(20.0, 0, -4.5, (1, 0, 0.30)), 9.5, ch_top=0.8)
    out["h_beak"] = (up(beak), "yellow")
    for i, (x, w, c) in enumerate(((7.0, 21.0, "black"), (-3.0, 18.5, "orange"), (-13.0, 15.0, "black"))):
        pl = cq.Plane(origin=(x, 0, 23.0 - 1.0 * i - (2.6 if i == 2 else 0)), xDir=(0, 1, 0), normal=(-0.12 - 0.17 * i, 0, 1))
        plate = g.prism(g.ccw([(-w, 6), (w, 6), (w, -1), (w - 5, -5), (0, -11 + i), (-w + 5, -5), (-w, -1)]), pl, 2.2, ch_top=0.9)
        out[f"h_feather_{i}"] = (up(plate), c)
    out |= pitch_servo(up)
    prof = [(-15, L.HUB_TOP - 1), (9, L.HUB_TOP - 1), (12, 47), (6.5, 60), (11.5, 71), (11.5, 85), (4, 91), (-7, 89), (-11.5, 82), (-11.5, 72), (-19, 60), (-19, 47)]
    for sy, n in ((1, "L"), (-1, "R")):
        out[f"arm_{n}"] = arm(prof, sy, "black")
        out[f"ear_{n}"] = (disc_y(Z, 17, L.ARM_Y1, 2.0, 0.9, sy), "white")
        out[f"earcap_{n}"] = (disc_y(Z, 8.0, L.ARM_Y1 + 2.0, 1.2, 0.5, sy), "orange")
        for i, (x, z) in enumerate(((-11, 48), (4, 48))):
            out[f"scr_arm_{n}{i}"] = (screw((x, sy * (L.ARM_Y1 - 0.2), z), (0, sy, 0), 5.7), "steel")
    out["yoke"] = (g.box(-15, 9, -L.ARM_Y0, L.ARM_Y0, L.HUB_TOP - 1.2, L.HUB_TOP + 4), "black")
    out |= turntable("orange")
    # perch
    body = poly_base(8, 43.5, 39.5, 13.0, L.ROOF_Z - 13.0).fuse(poly_base(8, 38.0, 43.5, 16.0, 5.0)).clean()
    body = body.cut(poly_base(8, 60, 60, 1.0, 20.6).cut(poly_base(8, 41.6, 41.6, 1.0, 20.6)))
    out["base"] = (body, "white")
    out["base_low"] = (poly_base(8, 39.5, 38.0, 5.0, 0.0), "black")
    n = (1, 0, -0.34)
    for i, c in enumerate(("orange", "white", "black")):
        w = 15.5 - 2.6 * i
        pl = cq.Plane(origin=(44.2 - 1.8 * i, 0, 22.5 - 5.4 * i), xDir=(0, 1, 0), normal=n)
        out[f"base_breast_{i}"] = (g.prism(g.ccw([(-w, 4), (w, 4), (w, -1.5), (0, -8.5), (-w, -1.5)]), pl.rotated((0, 0, 0)), 2.6 - 0.5 * i, ch_top=0.7), c)
    for i, a in enumerate((-38, 0, 38, 142, 218)):
        toe = g.xz_prism([(34, 0), (47.0, 0), (47.4, 2.2), (43.5, 8.0), (34, 11.5)], -5.0, 5.0, 0.8)
        claw = g.xz_prism([(41.5, -0.01), (49.0, -0.01), (49.0, 1.6), (45.6, 6.4), (41.5, 9.8)], -3.2, 3.2, 0.8)
        rot = lambda s: s.rotate(cq.Vector(0, 0, 0), cq.Vector(0, 0, 1), a)  # noqa: B023, E731
        out[f"base_toe_{i}"] = (rot(toe.cut(claw)), "orange")
        out[f"base_claw_{i}"] = (rot(claw), "black")
    _ = math
    return out
