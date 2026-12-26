"""The working part of the head, head frame: skull, eye frame, iris plate, mask with its rings, beak."""
import cadquery as cq

import geom as g
import layout as L
from common import SERVO_HOLES, eye_prism, front, grow2d, head_solid, insert_hole, servo_body, servo_to_head

OUTLINE = g.ccw([(L.HALF, L.HALF - L.C_LOW), (L.HALF, L.C_UP - L.HALF), (L.C_UP - L.Z_TOP, L.Z_TOP), (-L.C_UP + L.Z_TOP, L.Z_TOP),
                 (-L.HALF, L.C_UP - L.HALF), (-L.HALF, L.HALF - L.C_LOW), (-L.C_LOW - L.Z_BOT, L.Z_BOT), (L.C_LOW + L.Z_BOT, L.Z_BOT)])
BEAK = g.ccw([(-4.4, -10.6), (-0.9, -20.4), (0.9, -20.4), (4.4, -10.6), (0.6, -7.6), (-0.6, -7.6)])
BROW = [(0.6, 7.0), (3.6, 5.8), (9.5, 11.2), (14.5, 12.4), (24.0, 12.3), (31.0, 17.0), (36.0, 38.0), (28.5, 29.6), (14.0, 24.6), (4.5, 16.6), (0.6, 12.0)]
RIM_TOP = -10.4                                      # the beak's rim stays below the eye openings
FIT_IN = L.H_WALL + 0.25                             # the skull's plate and post sit this far inside the outside


def skull():
    """Black. Holds the pitch servo, the pivot and the four face screws. Prints on the face that looks forward."""
    x0, x1 = L.FLANGE_X
    s = head_solid(-FIT_IN, x0, x1)
    for sy in (1, -1):
        s = s.cut(g.box(0, 20, *sorted((sy * 7.6, sy * 21.4)), 8.6, 14.1)).cut(g.box(0, 20, *sorted((sy * 4.6, sy * 15.5)), -7.0, 6.4))
    room = head_solid(-FIT_IN)
    web = g.box(L.COLUMN_X[0], x0 + 0.5, -1.5, 1.5, -40, 40)
    post = g.prism([(L.COLUMN_X[0], -4.0), (L.COLUMN_X[1], -4.0), (L.COLUMN_X[1] + 2.5, -1.5), (L.COLUMN_X[1] + 2.5, 1.5), (L.COLUMN_X[1], 4.0), (L.COLUMN_X[0], 4.0)], cq.Plane(origin=(0, 0, -40)), 80)
    plate = g.box(-23.2, x0 + 0.5, L.PLATE_Y, L.SKULL_Y, -9.5, 9.5)
    floor = g.box(-12.0, x0 + 0.5, -18.0, L.PLATE_Y + 1, -9.5, -7.3)
    block = g.box(-L.PIVOT_D / 2, x0 + 0.5, -29.0, -17.0, -5.5, 5.5)
    pivot = g.cyl((0, -28.0, 0), (0, -1, 0), L.PIVOT_D, 3.0)
    tip = cq.Solid.makeCone(L.PIVOT_D / 2, 2.9, L.ARM_Y0 - 31.0, cq.Vector(0, -31.0, 0), cq.Vector(0, -1, 0))
    bosses = [g.cyl((x1 - L.FACE_BOSS, y, z), (1, 0, 0), 7.4, L.FACE_BOSS) for y, z in L.FACE_SCREWS]
    s = g.union(s, web.intersect(room), post.intersect(room), plate, floor, block, *[b.intersect(room) for b in bosses])
    s = g.union(s, pivot, tip)
    for sy in (1, -1):                                                                      # the display plugs pass under the upper bosses
        s = s.cut(g.box(-10, 20, *sorted((sy * 9.0, sy * 21.0)), 10.6, 14.1))
    s = s.cut(servo_to_head(servo_body(-40, 40)))                                          # the case goes through the plate
    s = s.cut(g.box(5, 20, L.SKULL_Y, 60, -6.5, 6.5))                                 # way in for the servo's front tab
    for x in SERVO_HOLES:
        s = s.cut(g.cyl((-x, L.SKULL_Y + 1, 0), (0, -1, 0), L.FIT["servo_screw_hole_mm"], 12))
    for y, z in L.FACE_SCREWS:
        s = s.cut(insert_hole((x1, y, z), (-1, 0, 0)))
    bb = room.BoundingBox()
    s = s.cut(insert_hole((L.HOOD_SCREW_X, 0, bb.zmax), (0, 0, -1), side=True)).cut(insert_hole((L.HOOD_SCREW_X, 0, bb.zmin), (0, 0, 1), side=True))
    s = s.cut(insert_hole((0, -L.ARM_Y0, 0), (0, 1, 0), side=True, depth=8.0))
    return s.clean()


def eye_frame():
    """White. Two pockets for the displays, open to the front. Prints on its back."""
    x0, x1 = L.FRAME_X
    s = head_solid(0, x0, x1)
    h = (28.0 + L.FIT["display_pocket_mm"]) / 2
    floor, back = x0 + 1.6, L.BACK_X - 0.2
    for sy in (1, -1):
        cy, cz = sy * L.EYE_Y, L.EYE_BOARD_Z
        pocket = g.box(floor, x1 + 1, cy - h, cy + h, cz - h, cz + h)
        pads = [g.prism(g.ccw([(cy + a * h, cz + b * h), (cy + a * (h - 5), cz + b * h), (cy + a * h, cz + b * (h - 5))]), front(floor - 0.2), back - floor + 0.2)
                for a in (1, -1) for b in (1, -1)]
        s = s.cut(pocket.cut(g.compound(pads)))
        s = s.cut(g.box(0, 20, cy - 6.6, cy + 6.6, 8.6, cz + h)).cut(g.box(0, 20, cy - 8.0, cy + 8.0, -7.0, 6.4))
    s = s.cut(g.box(0, x0 + 0.6, L.SKULL_Y - 0.2, 60, -6.5, 6.5))
    for y, z in L.FACE_SCREWS:
        s = s.cut(g.cyl((0, y, z), (1, 0, 0), L.FIT["screw_hole_mm"], 40))
    return s.clean()


def iris():
    """Black. Lies against the glass of both displays, with a dish round each window. Prints on its back."""
    x0, x1 = L.IRIS_X
    r = L.SHROUD_R[0] - 0.2
    s = g.prism(OUTLINE, front(x0), x1 - x0)
    s = g.union(s, *[eye_prism(r, x1 - 0.1, L.MASK_X[1], sy) for sy in (1, -1)])
    w, h = L.WINDOW
    for sy in (1, -1):
        c = front(x0 - 1, sy * L.EYE_Y, L.EYE_Z)
        s = s.cut(cq.Workplane(c).rect(w, h).extrude(9).val())
        d = front(x0 + 1.0, sy * L.EYE_Y, L.EYE_Z)
        s = s.cut(cq.Workplane(d).rect(w, h).workplane(offset=1.6).rect(w, h + 3.2).loft(ruled=True).val())
        s = s.cut(eye_prism(r - 1.6, x0 + 2.6, 30, sy))
    for y, z in L.FACE_SCREWS:
        s = s.cut(g.cyl((0, y, z), (1, 0, 0), L.FIT["screw_hole_mm"], 40))
    return s.clean()


def beak():
    """Yellow. Its rim is caught between mask and iris plate, nothing is glued. Prints on that rim."""
    x0 = L.MASK_X[0] + 0.05
    s = g.prism(BEAK, front(x0), 29.5 - x0, ch_top=0.7)
    s = s.intersect(g.hull([g.plane_through((1, 0, 0.42), (29.5, 0, -8.5)), g.plane_through((-1, 0, 0), (0, 0, 0))]))
    rim = g.prism(grow2d(BEAK, 1.4), front(x0), 1.0).intersect(g.box(0, 40, -20, 20, -40, RIM_TOP - 0.2))
    return g.union(s, rim).clean()


def mask():
    """White. The front of the face, a ring round each eye, open where brows and beak sit. Prints on its back."""
    x0, x1 = L.MASK_X
    s = g.prism(OUTLINE, front(x0), x1 - x0, ch_top=0.8)
    s = g.union(s, *[eye_prism(L.SHROUD_R[1], x1 - 0.1, L.SHROUD_X, sy, ch=0.9) for sy in (1, -1)])
    for sy in (1, -1):
        s = s.cut(eye_prism(L.SHROUD_R[0], 0, 40, sy))
        b = g.prism(grow2d(BROW, 0.25), front(x1), 20)
        s = s.cut(b if sy > 0 else g.mirror_y(b))
    s = s.cut(g.prism(grow2d(BEAK, 0.15), front(0), 60)).cut(g.prism(grow2d(BEAK, 1.6), front(x0 - 1), 2.15).intersect(g.box(0, 40, -20, 20, -40, RIM_TOP)))
    for y, z in L.FACE_SCREWS:
        s = s.cut(g.cyl((0, y, z), (1, 0, 0), L.FIT["screw_hole_mm"], 40))
    s = max(s.Solids(), key=lambda q: q.Volume())        # the brows cut small tips off the rings
    return s.clean()
