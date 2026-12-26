"""Concept A, VISOR: a field helmet. A low faceted shell with a black visor band, an orange brow blade and crown
stripe, slotted cheek plates and a swept fin. The base is a stretched hexagon like a landing pad."""
import cadquery as cq

from common import PT, L, Z, eyes, g, screw, up
from shared_body import arm, disc_y, ngon_xz, pitch_servo, poly_base, turntable


def helmet_planes():
    P = [PT((1, 0, 0.30), (25.5, 0, 10)), PT((1, 0, -0.55), (25.0, 0, -8)), PT((-1, 0, 0), (-29, 0, 0)), PT((-0.10, 0, 1), (0, 0, 24.5)),
         PT((0, 0, -1), (0, 0, -20.5)), PT((0, 1, 0), (0, 31.5, 0)), PT((0, -1, 0), (0, -31.5, 0))]
    P += [PT((-1, 0, 0.8), (-29, 0, 8)), PT((-1, 0, -1), (-29, 0, -9)), PT((1, 0, 1.5), (18, 0, 23))]
    for s in (1, -1):
        P += [PT((0, s, 0.95), (0, s * 31.5, 13)), PT((0.9, s, 0), (25, s * 23, 0)), PT((-0.8, s, 0), (-29, s * 21, 0)), PT((0, s, -1.1), (0, s * 31.5, -13))]
    return P


def parts():
    out = {}
    hp = helmet_planes()
    shell = g.hull(hp)
    visor = g.box(17.5, 60, -29, 29, -9.5, 13.0)
    shell = shell.cut(visor)
    for cutter in (g.box(-13.2, -12.4, -60, 60, -60, 60), g.box(-60, 60, -60, 60, 14.4, 15.2)):
        shell = shell.cut(g.hull(hp).cut(g.hull(g.hull_grow(hp, -0.9))).intersect(cutter))
    left = cq.Plane(origin=(0, 40, 0), xDir=(1, 0, 0), normal=(0, -1, 0))
    slots = g.slot_field(left, -21.0, 2.0, 4, 4.2, 9.0, 1.8, 20)
    shell = shell.cut(slots).cut(g.mirror_y(slots))
    out["h_helmet"] = (up(shell), "white")
    face = g.box(15.5, 18.0, -28.6, 28.6, -9.1, 12.6)
    out["h_visor"] = (up(face), "black")
    out |= {k: (up(s), c) for k, (s, c) in eyes(18.4).items()}
    stripe = g.hull_skin(hp, 1.0, g.box(-60, 60, -21.0, -9.0, 15.4, 60))
    out["h_stripe"] = (up(stripe), "orange")
    brow = g.prism([(-30.5, 0), (-24, 5.2), (24, 5.2), (30.5, 0), (24.0, -1.6), (8.0, -1.6), (5.0, 1.0), (-5.0, 1.0), (-8.0, -1.6), (-24, -1.6)],
                   cq.Plane(origin=(19.0, 0, 13.8), xDir=(0, 1, 0), normal=(1, 0, 0.25)), 8.5, 0.7)
    out["h_brow"] = (up(brow), "orange")
    chin = g.prism([(-16, 0), (-12, -6.0), (12, -6.0), (16, 0)], cq.Plane(origin=(19.0, 0, -10.5), xDir=(0, 1, 0), normal=(1, 0, -0.45)), 5.2, 1.0)
    chin = chin.cut(g.slot_field(cq.Plane(origin=(16.0, 0, -13.4), xDir=(0, 1, 0), normal=(1, 0, 0)), 0, 0, 5, 3.4, 3.2, 1.4, 20, along_x=False))
    out["h_chin"] = (up(chin), "black")
    fin = g.xz_prism([(-24, 12), (-10, 20), (-17, 42), (-21.5, 43), (-27.5, 24)], 19.5, 22.7, 0.9)
    out["h_fin"] = (up(fin), "black")
    out["h_fin_tip"] = (up(g.xz_prism([(-17.35, 36.5), (-16.2, 42.8), (-22.0, 43.8), (-24.6, 36.5)], 19.0, 23.2, 0.6)), "yellow")
    for i, (y, z) in enumerate(((22.5, 16.4), (-22.5, 16.4))):
        out[f"h_scr_{i}"] = (up(screw((24.6, y, z), (1, 0, 0.25), 4.6)), "steel")
    out |= pitch_servo(up)
    # yoke
    prof = [(-13, L.HUB_TOP - 1), (11, L.HUB_TOP - 1), (13, 50), (9.5, 63), (12.5, 73), (12.5, 83), (6, 90.5), (-6, 90.5), (-12.5, 83), (-12.5, 73), (-15.5, 63), (-17, 50)]
    for sy, n in ((1, "L"), (-1, "R")):
        out[f"arm_{n}"] = arm(prof, sy)
        out[f"ear_{n}"] = (g.union(disc_y(Z, 19, L.ARM_Y1, 2.2, 0.9, sy)), "orange")
        out[f"earcap_{n}"] = (disc_y(Z, 8.5, L.ARM_Y1 + 2.2, 1.2, 0.5, sy), "yellow" if sy > 0 else "red")
        for i, (x, z) in enumerate(((-9, 47), (5, 47))):
            out[f"scr_arm_{n}{i}"] = (screw((x, sy * (L.ARM_Y1 - 0.2), z), (0, sy, 0), 5.7), "steel")
    out["yoke"] = (g.box(-13, 11, -L.ARM_Y0, L.ARM_Y0, L.HUB_TOP - 1.2, L.HUB_TOP + 4), "black")
    out |= turntable("orange")
    # base: a stretched hexagon
    body = poly_base(6, 39.0, 41.0, 15.0, 19.0).fuse(poly_base(6, 41.0, 39.0, 16.0, 3.0)).clean()
    low = poly_base(6, 39.5, 39.5, 3.0, 0.0, rot=0.0)
    for i in range(6):                                                # armour on every side, a gap at each corner
        a = 60 * i
        pl = cq.Plane(origin=(40.0, 0, 6.0), xDir=(0, 1, 0), normal=(1, 0, 0.12))
        plate = g.prism(g.ccw([(-17, 0), (17, 0), (17, 7), (10, 13), (-10, 13), (-17, 7)]), pl, 2.6, ch_top=0.9)
        if i == 0:
            bars = [g.prism(g.ccw([(x, -2), (x + 3, -2), (x + 9, 16), (x + 6, 16)]), cq.Plane(origin=pl.origin + pl.zDir * 1.9, xDir=pl.xDir, normal=pl.zDir), 3) for x in (-13.5, -6.5, 0.5, 7.5)]
            out["base_bars"] = (plate.intersect(g.compound(bars)), "black")
            plate = plate.cut(g.compound(bars))
        elif i in (1, 5):
            plate = plate.cut(g.slot_field(pl, 0, 6, 3, 3.4, 16, 1.7, 8))
        out[f"base_plate_{i}"] = (plate.rotate(cq.Vector(0, 0, 0), cq.Vector(0, 0, 1), a), "orange" if i == 0 else "white")
    out["base"] = (body, "white")
    out["base_low"] = (low, "black")
    pl = cq.Plane(origin=(0, 0, 0), xDir=(1, 0, 0), normal=(0, 1, 0))
    _ = pl, ngon_xz
    return out
