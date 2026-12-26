"""Small pieces to print first: they answer the [measure] numbers of [fit] before the big parts are printed."""
import cadquery as cq

import geom as g
import layout as L
from common import SERVO_HOLES, horn_pocket, insert_hole, servo_body


def servo_gauge():
    """The servo's opening, both kinds of insert hole, the horn's pocket and the bearing's seat in one flat block."""
    s = g.box(-27, 24, -11, 25, 0, 5)
    dx = -1.5 - L.MG_XC
    s = s.cut(servo_body(-1, 9).translate(cq.Vector(dx, 0, 0)))
    for x in SERVO_HOLES:
        s = s.cut(g.cyl((x + dx, 0, -1), (0, 0, 1), L.FIT["servo_screw_hole_mm"], 9))
    s = s.cut(horn_pocket(5).translate(cq.Vector(-20.5, 17, 0.8)))
    s = g.union(s, g.cyl((4, 17, 0), (0, 0, 1), 14.5, 5))
    s = s.cut(g.cyl((4, 17, 1.0), (0, 0, 1), L.SEAT_D, 9)).cut(g.cyl((4, 17, -1), (0, 0, 1), L.EAR_HOLE, 9))
    s = g.union(s, g.box(12.2, 24, 11, 25, 0, 11.0))
    s = s.cut(insert_hole((18.1, 19.5, 11.0), (0, 0, -1))).cut(insert_hole((18.1, 11.0, 5.2), (0, 1, 0), side=True))
    return s.clean()


def display_gauge():
    """One eye: the pocket and the window of the real parts, back to back, 3 mm of frame round them."""
    import head
    cut = g.box(0, 40, -0.75, 31.0, -16.0, 16.0)
    f = head.eye_frame().intersect(cut)
    i = head.iris().intersect(cut)
    return max(f.Solids(), key=lambda q: q.Volume()), max(i.Solids(), key=lambda q: q.Volume())


def fit_tests():
    f, i = display_gauge()
    return {"test_servo_horn_insert": (servo_gauge(), (0, 0, 1)), "test_display_pocket": (f, (1, 0, 0)), "test_display_window": (i, (1, 0, 0))}
