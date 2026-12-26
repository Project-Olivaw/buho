"""Concept C, FRAME: nothing hidden. A kite-shaped mask with a cross-shaped visor on an open cage; servo, boards and wires
show behind it. An orange crest, a side lens, pierced arms, and a base on three legs."""
import math

import cadquery as cq

from common import L, Z, eyes, g, op, screw, up
from shared_body import arm, disc_y, ngon_xz, pitch_servo, poly_base, turntable


def front(x, y=0.0, z=0.0, n=(1, 0, 0)):
    return cq.Plane(origin=(x, y, z), xDir=(0, 1, 0), normal=n)


def parts():
    out = {}
    mask_pts = g.ccw([(31.5, 11), (26, 23.5), (9, 28.5), (-9, 28.5), (-26, 23.5), (-31.5, 11), (-28, -7), (-15, -20), (-7, -24.0), (7, -24.0), (15, -20), (28, -7)])
    mask = g.prism(mask_pts, front(18.5), 6.0, ch_top=2.4)
    slot = [(29, 11.2), (-29, 11.2), (-26.5, -5.2), (-5.5, -7.6), (-3.2, -19), (3.2, -19), (5.5, -7.6), (26.5, -5.2)]
    mask = mask.cut(g.prism(g.ccw(slot), front(10), 30))
    out["h_mask"] = (up(mask), "white")
    back = g.prism(g.ccw([(30, 14), (-30, 14), (-27, -10.0), (-6, -21), (6, -21), (27, -10.0)]), front(16.4), 2.6)
    out["h_back"] = (up(back), "black")
    out |= {k: (up(s), c) for k, (s, c) in eyes(19.4, w=7.0, h=10.4, look=0.0).items()}
    for s, n in ((1, "L"), (-1, "R")):                                # orange lids over the eyes
        lid = g.prism(g.ccw([(s * 5, 11.0), (s * 28.8, 11.0), (s * 28.2, 6.2), (s * 20, 8.6), (s * 7, 6.9)]), front(20.6), 3.4, ch_top=0.8)
        out[f"h_lid_{n}"] = (up(lid), "orange")
        rail = g.xz_prism([(17, 21.5), (-12, 21.5), (-24, 12), (-24, -10), (-13, -18.5), (17, -18.5)], 24.4, 28.4, 0.8)
        rail = rail.cut(g.xz_prism([(13.4, 17.6), (-10.4, 17.6), (-20, 10), (-20, -8), (-11.4, -14.6), (13.4, -14.6)], 20, 32))
        out[f"h_rail_{n}"] = (up(rail if s > 0 else g.mirror_y(rail)), "black")
    for i, (x, z) in enumerate(((-13, 19.5), (-22, 0.0), (-13.5, -16.5), (8, 19.5))):
        out[f"h_bar_{i}"] = (up(g.cyl((x, -28, z), (0, 1, 0), 4.4, 56)), "black")
    skull = g.union(g.box(-20, 16.5, 18.5, L.SKULL_Y, -8.5, 8.5), g.box(-20, 16.5, -L.SKULL_Y, -18.5, -8.5, 8.5))
    out["h_skull"] = (up(skull), "black")
    for s, n in ((1, "L"), (-1, "R")):                                # the real boards, seen from behind
        b = op.get("ssd1306_096", detail="simple")
        loc = cq.Location(cq.Plane(origin=(12.8, s * L.EYE_Y, L.BOARD_Z), xDir=(0, 1, 0), normal=(1, 0, 0)))
        out[f"h_board_{n}"] = (up(b.compound(loc)), "#1F4E9C")
    crest = g.xz_prism([(24.0, 27.6), (17, 35.0), (-10, 33.5), (-27, 22), (-29, 8), (-24.5, 8), (-22, 17), (-9, 25.5), (14, 26.0)], -3.2, 3.2, 0.6)
    out["h_crest"] = (up(crest), "orange")
    pod = g.cyl((2, 27.0, 25.0), (1, 0, 0), 11, 17)
    out["h_pod"] = (up(g.union(pod, g.box(4, 14, 22, 28.4, 18, 24))), "black")
    out["h_pod_ring"] = (up(g.ring(front(19, 27.0, 25.0), 12.4, 8.0, 2.6, ch=0.6)), "ice")
    out["h_pod_lens"] = (up(g.disc(front(18.6, 27.0, 25.0), 8.2, 1.2, ch=0.4)), "glass")
    out["h_block"] = (up(g.prism(g.chamfered_rect(15, 6.5, 2.5), cq.Plane(origin=(-22, 0, 0), xDir=(0, 1, 0), normal=(-1, 0, 0)), 7, ch_top=1.4)), "white")
    out |= pitch_servo(up)
    prof = [(-17, L.HUB_TOP - 1), (13, L.HUB_TOP - 1), (15, 47), (10.5, 72), (11.5, 83), (5, 90), (-5, 90), (-11.5, 83), (-10.5, 72), (-19, 47)]
    hole = [(-11.5, 50.5), (8.5, 50.5), (5.0, 65.5), (-6.5, 65.5)]
    for sy, n in ((1, "L"), (-1, "R")):
        a, c = arm(prof, sy, "white")
        cut = g.xz_prism(hole, 20, 50)
        out[f"arm_{n}"] = (a.cut(cut if sy > 0 else g.mirror_y(cut)), c)
        out[f"ear_{n}"] = (disc_y(Z, 18, L.ARM_Y1, 2.0, 0.9, sy), "black")
        out[f"earcap_{n}"] = (disc_y(Z, 9.0, L.ARM_Y1 + 2.0, 1.4, 0.5, sy), "orange")
        for i, (x, z) in enumerate(((-13, 46.0), (9, 46.0))):
            out[f"scr_arm_{n}{i}"] = (screw((x, sy * (L.ARM_Y1 - 0.2), z), (0, sy, 0), 5.7), "steel")
    out["yoke"] = (g.box(-15, 11, -L.ARM_Y0, L.ARM_Y0, L.HUB_TOP - 1.2, L.HUB_TOP + 3), "black")
    out |= turntable("black")
    core = poly_base(12, 41.0, 40.0, 8.0, 26.0).fuse(poly_base(12, 30.0, 41.0, 8.0, 18.0), poly_base(12, 30.0, 30.0, 13.0, 5.0)).clean()
    out["base_core"] = (core, "white")
    out["base_low"] = (poly_base(12, 34.0, 31.0, 5.0, 0.0), "black")
    out["base_band"] = (poly_base(12, 41.6, 41.4, 2.4, 28.0).cut(poly_base(12, 39, 39, 10, 25)), "orange")
    for i, a in enumerate((60, 180, 300)):
        leg = g.xz_prism([(28, 24.0), (40.5, 24.0), (47.5, 8.0), (47.5, 0), (34, 0), (33.0, 7.0), (28, 12)], -8.0, 8.0, 1.8)
        leg = leg.cut(g.xz_prism([(33.5, 20.5), (38.6, 20.5), (42.6, 10.5), (36.5, 10.5)], -20, 20))
        pad = g.box(33.5, 48.5, -9, 9, 0, 3.0)
        rot = lambda s: s.rotate(cq.Vector(0, 0, 0), cq.Vector(0, 0, 1), a)  # noqa: B023, E731
        out[f"base_leg_{i}"] = (rot(leg.cut(pad)), "white")
        out[f"base_pad_{i}"] = (rot(pad), "tpu")
        out[f"base_scr_{i}"] = (rot(screw((44.0, 0, 16.0), (0.92, 0, 0.4), 5.7)), "steel")
    _ = math, ngon_xz
    return out
