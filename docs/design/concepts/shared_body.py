"""Turntable, half rings, arms and base shapes that the concepts vary."""
import math

import cadquery as cq

from common import PT, L, g, op, pitch_servo_top, screw


def poly_base(sides, r_bot, r_top, h, z0=0.0, rot=0.0, squash=1.0):
    """A tapered polygon block standing on z0 (r: across the flats / 2)."""
    c = 1 / math.cos(math.pi / sides)
    def ring(r):
        return [(r * c * math.cos(rot + 2 * math.pi * (i + 0.5) / sides) * squash, r * c * math.sin(rot + 2 * math.pi * (i + 0.5) / sides)) for i in range(sides)]
    a, b = ring(r_bot), ring(r_top)
    w = cq.Workplane("XY").workplane(offset=z0).polyline(a).close().workplane(offset=h).polyline(b).close()
    return w.loft(ruled=True).val()


def turntable(colour_ring="orange"):
    z = L.DISC_Z
    disc = g.cyl((0, 0, z), (0, 0, 1), 2 * L.FLANGE_R, L.FLANGE_T)
    hub = g.cyl((0, 0, z), (0, 0, 1), 2 * L.HUB_R, L.HUB_TOP - z)
    out = {"hub_disc": (g.union(disc, hub), "black")}
    prof = [(28.2, 38.0), (31.6, 38.0), (31.6, 34.0), (39.0, 34.0), (39.0, 37.0), (36.0, 40.0), (28.2, 40.0)]
    ring = cq.Workplane("XZ").polyline(prof).close().revolve(360, (0, 0, 0), (0, 1, 0)).val()
    gap = g.box(-60, 60, -0.6, 0.6, 30, 50)
    ring = ring.cut(gap)
    halves = ring.Solids()
    for i, s in enumerate(halves):
        out[f"ring_{i + 1}"] = (s, colour_ring)
    for i in range(6):
        a = math.radians(30 + 60 * i)
        out[f"scr_ring_{i}"] = (screw((34.3 * math.cos(a), 34.3 * math.sin(a), 39.4), (0, 0, 1), 5.0), "steel")
    return out


def arm(profile, sy, colour="black", t=L.ARM_T, ch=1.6):
    """A yoke arm: a polygon in (x, z) of the robot frame, its inner face at ARM_Y0."""
    s = g.xz_prism(profile, L.ARM_Y0, L.ARM_Y0 + t, ch)
    return (s if sy > 0 else g.mirror_y(s)), colour


def disc_y(z, d, y0, t, ch=0.8, sy=1, x=0.0):
    pl = cq.Plane(origin=(x, y0, z), xDir=(1, 0, 0), normal=(0, 1, 0))
    s = g.disc(pl, d, t, ch=ch)
    return s if sy > 0 else g.mirror_y(s)


def ngon_xz(x, z, r, n, rot=0.0):
    return [(x + r * math.cos(rot + 2 * math.pi * i / n), z + r * math.sin(rot + 2 * math.pi * i / n)) for i in range(n)]


def pitch_servo(up):
    s, h = pitch_servo_top()
    return {"h_servo": (up(s), "black"), "h_horn": (up(h), "#E9E6DF")}


def groove(planes, d, cutter):
    """Panel lines: the outermost d of a hull where the thin cutter passes."""
    return g.hull(planes).cut(g.hull(g.hull_grow(planes, -d))).intersect(cutter)


__all__ = [n for n in dir() if not n.startswith("_")]
_ = (PT, op)
