"""Shapes that several part files use: hulls, screw and insert holes, the horn pocket, servo openings, pins."""
import math

import cadquery as cq

import geom as g
import layout as L

PT = g.plane_through
V = cq.Vector
Z = L.AXIS_Z


def up(s):
    """Head frame to robot frame."""
    return s.translate(V(0, 0, Z))


def front(x, y=0.0, z=0.0, n=(1, 0, 0)):
    """A plane that looks forward: local x is the robot's left, local y is up."""
    return cq.Plane(origin=(x, y, z), xDir=(0, 1, 0), normal=n)


def turn_z(s, a):
    return s.rotate(V(0, 0, 0), V(0, 0, 1), a)


def both(s):
    """A piece and its mirror image on the other side."""
    return g.union(s, g.mirror_y(s))


# ---------------------------------------------------------------- holes (solids to cut)
def insert_hole(p, axis, side=False, depth=None):
    """Pocket for an M3 heat-set insert, from the face at p along axis (into the part), with a small lead-in."""
    d = L.FIT["insert_hole_side_mm" if side else "insert_hole_mm"]
    a = V(*axis).normalized()
    hole = g.cyl(V(*p) - a * 0.01, a, d, (depth or L.FIT["insert_depth_mm"]) + 0.8)
    lead = cq.Solid.makeCone(d / 2 + 0.4, d / 2, 0.4, V(*p) - a * 0.001, a)
    return g.union(hole, lead)


def screw_hole(p, axis, length, head_from=None, head_d=6.6):
    """Through hole for M3 from p along axis; head_from: a wider hole starts that far along and goes on (for the head)."""
    a = V(*axis).normalized()
    s = g.cyl(V(*p) - a * 0.01, a, L.FIT["screw_hole_mm"], length + 0.02)
    if head_from is not None:
        s = s.fuse(g.cyl(V(*p) + a * head_from, a, head_d, 60.0))
    return s


def pin_hole(p, axis, depth):
    """Hole for a piece of 1.75 mm filament."""
    return g.cyl(p, V(*axis).normalized(), L.FIT["filament_pin_mm"], depth)


def horn_outline(extra):
    """The single-arm horn of the MG90S seen along the shaft, arm towards +x, grown by extra / 2 all round."""
    m, e = L.MG, extra / 2
    r, tip = m["horn_hub_d"] / 2 + e, m["tip_w"] / 2 + e
    hub = cq.Workplane("XY").circle(r)
    arm = cq.Workplane("XY").polyline([(0, -m["root_w"] / 2 - e), (m["arm_len"] - m["tip_w"] / 2, -tip), (m["arm_len"] - m["tip_w"] / 2, tip), (0, m["root_w"] / 2 + e)]).close()
    end = cq.Workplane("XY").center(m["arm_len"] - m["tip_w"] / 2, 0).circle(tip)
    return hub, arm, end


def horn_pocket(depth):
    """Solid of the pocket, standing on z = 0, arm towards +x."""
    return g.union(*(w.extrude(depth).val() for w in horn_outline(L.FIT["horn_pocket_mm"])))


def servo_body(z0, z1, extra=None):
    """The MG90S's case as a cutter, in the servo's own frame."""
    e = (L.FIT["servo_pocket_mm"] if extra is None else extra) / 2
    return g.box(L.MG_X0 - e, L.MG_X1 + e, -L.MG["wid"] / 2 - e, L.MG["wid"] / 2 + e, z0, z1)


PITCH_SERVO = cq.Location(cq.Plane(origin=(0, L.SKULL_Y, 0), xDir=(-1, 0, 0), normal=(0, 1, 0)))
SERVO_HOLES = tuple(L.MG_XC + s * L.MG["tab_pitch"] / 2 for s in (-1, 1))      # x of the tab holes


# ---------------------------------------------------------------- hulls
def octagon(profile):
    """A solid with eight flat sides: profile is [(half width across the flats, z)] from the bottom up."""
    out = []
    for (r0, z0), (r1, z1) in zip(profile, profile[1:]):
        w = cq.Workplane("XY").workplane(offset=z0).polyline(ring8(r0)).close().workplane(offset=z1 - z0).polyline(ring8(r1)).close()
        out.append(w.loft(ruled=True).val())
    return g.union(*out)


def ring8(r):
    c = r / math.cos(math.pi / 8)
    return [(c * math.cos(math.pi * (2 * i + 1) / 8), c * math.sin(math.pi * (2 * i + 1) / 8)) for i in range(8)]


def head_planes():
    """The head's outside, open to the front."""
    P = [PT((-1, 0, 0), (L.X_REAR, 0, 0)), PT((0, 0, 1), (0, 0, L.Z_TOP)), PT((0, 0, -1), (0, 0, L.Z_BOT)),
         PT((-1, 0, 1), (L.X_REAR, 0, 13.0)), PT((-1, 0, -1), (L.X_REAR, 0, L.SPLIT_LOW))]
    for s in (1, -1):
        P += [PT((0, s, 0), (0, s * L.HALF, 0)), PT((0, s, 1), (0, 0, L.C_UP)), PT((0, s, -1), (0, 0, -L.C_LOW)),
              PT((-1, s, 0), (L.X_REAR, s * 20.0, 0)), PT((-0.8, s, 0.9), (0, s * 50.8, 0))]
    return P


def head_solid(grow=0.0, x0=-100.0, x1=100.0):
    return g.hull(g.hull_grow(head_planes(), grow)).intersect(g.box(x0, x1, -80, 80, -80, 80))


def eye_hex(r):
    return g.hexagon(r, 0, 0, 30)


def eye_prism(r, x0, x1, sy, ch=0.0):
    return g.prism(eye_hex(r), front(x0, sy * L.EYE_Y, L.EYE_Z), x1 - x0, ch_top=ch)


def sector(r0, r1, half, z0, z1, mid=180.0):
    """Part of a ring, +-half degrees round the direction mid."""
    s = cq.Workplane("XZ").polyline([(r0, z0), (r1, z0), (r1, z1), (r0, z1)]).close().revolve(2 * half, (0, 0, 0), (0, 1, 0)).val()
    b = s.Center()
    return turn_z(s, mid - math.degrees(math.atan2(b.y, b.x)))


def grow2d(pts, d):
    """Any simple polygon grown by d with sharp corners (g.offset_poly is for convex ones)."""
    from shapely.geometry import Polygon
    q = Polygon(pts).buffer(d, join_style="mitre")
    return g.ccw([(float(x), float(y)) for x, y in list(q.exterior.coords)[:-1]])


def servo_to_head(s):
    """From the MG90S's own frame to the pitch servo's place in the head: shaft to the left, case to the back."""
    return s.moved(PITCH_SERVO)
