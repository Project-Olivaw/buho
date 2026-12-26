"""The head's armour, head frame: crown, jaw, feather plates, brow blades and ear tufts."""
import cadquery as cq

import geom as g
import layout as L
from common import front, head_planes, head_solid, pin_hole
from head import BROW

PINS_TUFT = ((27.0, 23.8), (30.8, 26.4))             # y, z


def _hood():
    return head_solid(0, x1=L.HOOD_FRONT).cut(head_solid(-L.H_WALL))


def _upper(gap):
    """The space that belongs to the crown: above z = 0, and at the back down to the lower edge of the rear face."""
    d = gap / 2
    return g.union(g.box(-60, 60, -60, 60, d, 60), g.box(-60, L.SPLIT_X - d, -60, 60, L.SPLIT_LOW + d, 1))


def _sides():
    """Openings for the pitch servo's shaft on the left and for the pivot on the right."""
    return g.union(g.cyl((0, 25, 0), (0, 1, 0), L.MG["boss_d"] + 1.6, 20), g.cyl((0, -25, 0), (0, -1, 0), L.PIVOT_D + 0.8, 20))


def feathers():
    """Three chevrons on the crown: name -> solid. The middle one is under the crown's screw."""
    out = {}
    z = L.Z_TOP + 0.03
    for i, (x0, w, notch) in enumerate(((-4.95, 17.0, 4.5), (-13.25, 15.5, 4.5), (-18.4, 13.5, 0.0))):
        y0 = 5.5 if i < 2 else 2.4
        pts = [(x0, w), (x0 + notch, 0), (x0, -w), (x0 + y0, -w), (x0 + y0 + 5.5, 0), (x0 + y0, w)]
        if notch == 0:
            pts.pop(1)
        s = g.prism(g.ccw(pts), cq.Plane(origin=(0, 0, z)), 2.2, ch_top=0.7)
        for y in (10.0, -10.0):
            s = s.cut(pin_hole((feather_pin(i), y, z - 0.01), (0, 0, 1), 1.4))
        if i == 1:
            s = s.cut(g.cyl((L.HOOD_SCREW_X, 0, z - 1), (0, 0, 1), L.FIT["screw_hole_mm"], 9))
        out[f"feather_{i + 1}"] = s
    return out


def feather_pin(i):
    return (0.2, -8.2, -15.4)[i]


def crown():
    """White. Lifts off with one screw, also when the head sits in its arms. Prints on its top, no supports."""
    s = _hood().intersect(_upper(0.4))
    x0 = L.X_REAR + L.H_WALL                         # trim pocket: coins slide in from below, the jaw closes it
    w, d = L.COIN
    z0 = L.SPLIT_LOW + 0.2
    block = g.box(x0 - 0.5, x0 + d + 1.6, -w / 2 - 1.4, w / 2 + 1.4, z0, 40).intersect(head_solid(-L.H_WALL + 0.5))
    s = g.union(s, block).cut(g.box(x0, x0 + d, -w / 2, w / 2, -40, z0 + w + 0.3).intersect(head_solid(-L.H_WALL)))
    rear = cq.Plane(origin=(L.X_REAR - 1, 0, 0.0), xDir=(0, 1, 0), normal=(1, 0, 0))
    s = s.cut(g.slot_field(rear, 0, 0, 3, 4.4, 15.0, 2.0, 3.5))
    s = s.cut(_sides())
    s = s.cut(g.cyl((L.HOOD_SCREW_X, 0, 0), (0, 0, 1), L.FIT["screw_hole_mm"], 60))
    for i in range(3):
        for y in (10.0, -10.0):
            s = s.cut(pin_hole((feather_pin(i), y, 15), (0, 0, 1), 20))
    hp = head_planes()                               # a panel line down each side
    line = g.hull(hp).cut(g.hull(g.hull_grow(hp, -0.7))).intersect(g.box(-15.2, -14.4, -60, 60, 0, 60))
    return s.cut(line).clean()


def jaw():
    """White. One screw from below. The wires leave through the opening at the back. Prints on its chin."""
    s = _hood().cut(_upper(-0.4))
    mid = cq.Plane(origin=(-23.5, 0, -18.5), xDir=(0, 1, 0), normal=(-1, 0, -1))
    s = s.cut(g.prism(g.chamfered_rect(6.5, 4.4, 1.6), cq.Plane(origin=mid.origin - mid.zDir * 6, xDir=mid.xDir, normal=mid.zDir), 12))
    s = s.cut(_sides())
    s = s.cut(g.cyl((L.HOOD_SCREW_X, 0, -60), (0, 0, 1), L.FIT["screw_hole_mm"], 60))
    for sy in (1, -1):                               # gills on the cheeks
        n = cq.Vector(0, sy, -1).normalized()
        pl = cq.Plane(origin=(-3.0, sy * 28.6, 28.6 - L.C_LOW), xDir=(1, 0, 0), normal=-n)
        s = s.cut(g.slot_field(cq.Plane(origin=pl.origin - pl.zDir * 1, xDir=pl.xDir, normal=pl.zDir), 0, 0, 2, 3.6, 13.0, 1.8, 5))
    return s.clean()


def brow(side):
    """Orange. One of the four face screws goes through it."""
    s = g.prism(g.ccw([(side * y, z) for y, z in BROW]), front(L.MASK_X[1] + 0.05), 6.4, ch_top=0.9)
    y, z = next((y, z) for y, z in L.FACE_SCREWS if y * side > 0 and z > 0)
    s = s.cut(g.cyl((0, y, z), (1, 0, 0), L.FIT["screw_hole_mm"], 60)).cut(g.cyl((L.MASK_X[1] + 1.8, y, z), (1, 0, 0), 6.2, 60))
    for py, pz in PINS_TUFT:
        s = s.cut(pin_hole((L.MASK_X[1], side * py, pz), (1, 0, 0), 3.0))
    return s


def tuft(side):
    """Black, behind the brow blade: two pieces of filament and a drop of glue."""
    x0, x1 = L.FRAME_X[0] + 0.1, L.MASK_X[1] - 0.02
    s = g.prism(g.ccw([(side * y, z) for y, z in ((21.0, 21.0), (27.0, 17.0), (31.2, 17.5), (34.8, 34.0), (28.2, 28.2), (21.0, 25.6))]), front(x0), x1 - x0, ch_bot=1.2)
    s = s.cut(head_solid(0.35))
    for py, pz in PINS_TUFT:
        s = s.cut(pin_hole((x1 + 0.01, side * py, pz), (-1, 0, 0), 3.0))
    return max(s.Solids(), key=lambda q: q.Volume())
