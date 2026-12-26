"""The base, robot frame: shell, bottom plate, foot ring, toes, breast plate, name plate, board clamp."""
import math

import cadquery as cq

import geom as g
import layout as L
from common import PT, V, front, insert_hole, octagon, pin_hole, sector, servo_body, turn_z, SERVO_HOLES  # noqa: F401

T_TOP = L.SERVO_YAW_Z + L.MG["tab_t"]                   # the servo's tabs are screwed up against posts that end here


def _facet(z):
    """Plane on the front of the lower facet at height z: local x to the robot's left, y up along the facet."""
    dr, dz = L.R_MID - L.R_LOW, L.Z_WIDE - L.Z_KNEE
    return front(L.R_LOW + dr * (z - L.Z_KNEE) / dz, 0, z, (dz, 0, -dr))


def shell():
    out = octagon([(L.R_LOW, L.PLATE_TOP), (L.R_LOW, L.Z_KNEE), (L.R_MID, L.Z_WIDE), (L.R_TOP, L.ROOF_Z - 1.0), (L.R_TOP - 0.8, L.ROOF_Z)])
    w = L.WALL
    room = octagon([(L.R_LOW - w, L.PLATE_TOP - 1), (L.R_LOW - w, L.Z_KNEE), (L.R_MID - w, L.Z_WIDE), (L.R_TOP - w, L.ROOF_Z - L.ROOF_T)])
    s = out.cut(room)
    roof = L.ROOF_Z - 0.5
    add = [g.cyl((x, y, L.PLATE_TOP), (0, 0, 1), 2 * L.COLUMN_R, roof - L.PLATE_TOP) for x, y in L.COLUMNS]
    add += [g.cyl((x, y, L.ROOF_Z - 8.2), (0, 0, 1), 7.6, 7.7) for x, y in L.RING_SCREWS]
    a, b = SERVO_HOLES
    add += [g.box(a - 3.0, L.MG_X0 - 0.3, -4, 4, T_TOP, roof), g.box(b - 2.3, b + 3.2, -4, 4, T_TOP, roof)]
    add += [g.box(L.COLUMNS[0][0], L.R_MID - 1.0, -4.0, 4.0, L.BREAST_Z - 5.0, L.BREAST_Z + 6.5)]
    s = g.union(s, *add).intersect(out)
    cut = [insert_hole((x, y, L.PLATE_TOP), (0, 0, 1)) for x, y in L.COLUMNS]
    cut += [insert_hole((x, y, L.ROOF_Z), (0, 0, -1)) for x, y in L.RING_SCREWS]
    cut += [g.cyl((x, 0, T_TOP - 1), (0, 0, 1), L.FIT["servo_screw_hole_mm"], 7.4) for x in SERVO_HOLES]
    cut += [g.cyl((0, 0, 20), (0, 0, 1), L.MG["boss_d"] + 0.8, 30), g.cyl((10.0, 0, 30), (0, 0, 1), 8.0, 4.9)]
    cut += [sector(L.GROM_R[0] - 0.3, L.GROM_R[1] + 0.3, L.STOP + L.WIRE_HALF, 30, 50)]
    r0, r1 = L.RING_R
    cut += [g.ring(cq.Plane(origin=(0, 0, L.ROOF_Z - (L.RING_T - L.RING_H))), 2 * r1 + 0.4, 2 * r0 - 0.4, 5)]
    h = L.USB_HOLE
    cut += [g.box(-60, -34, -h[0] / 2, h[0] / 2, 0, L.USB_Z + h[1] / 2)]
    for toe in L.TOES:
        cut += [turn_z(g.box(36, 60, -L.TOE_W / 2 - 0.2, L.TOE_W / 2 + 0.2, 0, L.TOE_TOP + 0.2), toe)]
    f = _facet(L.BREAST_Z)
    cut += [insert_hole(f.origin.toTuple(), (-f.zDir).toTuple(), side=True), pin_hole(f.toWorldCoords((0, 5.0, 0.1)).toTuple(), (-f.zDir).toTuple(), 3.0)]
    for side in (1, -1):                                 # air, and it looks like gills
        pl = cq.Plane(origin=(9.0, side * 46.0, 19.5), xDir=(1, 0, 0), normal=(0, -side, 0))
        cut += [g.slot_field(pl, 0, 0, 3, 3.8, 17.0, 1.8, 9)]
        n = _name_plane()
        cut += [pin_hole(n.toWorldCoords((side * 13.0, 0, 0.1)).toTuple(), (-n.zDir).toTuple(), 6.0)]
    for c in cut:
        s = s.cut(c)
    return s.clean()


def _name_plane():
    f = _facet(L.PLATE_Z)
    return cq.Plane(origin=(-f.origin.x, 0, f.origin.z), xDir=(0, -1, 0), normal=(-f.zDir.x, 0, f.zDir.z))


def name_plate():
    """(plate, letters). The letters stand on the plate, so the colour changes at its thickness: the same height as on the breast plate, one bed for both."""
    n = _name_plane()
    s = g.prism(g.chamfered_rect(16.6, 4.4, 2.0), n, 2.0, ch_top=0.6)
    for side in (1, -1):
        s = s.cut(pin_hole(n.toWorldCoords((side * 13.0, 0, -0.01)).toTuple(), n.zDir.toTuple(), 1.3))
    font = L.HERE.parents[1] / "docs" / "manual" / "latex" / "fonts" / "SairaExpanded-ExtraBold.ttf"
    letters, w, h = g.text_on(L.BASE["name_text"], L.BASE["name_size_mm"], str(font), cq.Plane(origin=n.origin + n.zDir * 2.0, xDir=n.xDir, normal=n.zDir), 0.6)
    if w > 30.0 or h > 6.4:
        raise ValueError(f"name_text is {w:.1f} x {h:.1f} mm, the plate has room for 30 x 6.4")
    return s, letters


def breast():
    """Two chevrons in one piece, orange and then black: the printer pauses for the colour. Returns (orange, black)."""
    f = _facet(L.BREAST_Z)
    f = cq.Plane(origin=f.origin + f.zDir * 0.05, xDir=f.xDir, normal=f.zDir)
    a = g.prism(g.ccw([(-15.0, 6.2), (15.0, 6.2), (15.0, 1.2), (0, -6.6), (-15.0, 1.2)]), f, 2.0, ch_top=0.5)
    top = cq.Plane(origin=f.origin + f.zDir * 2.0, xDir=f.xDir, normal=f.zDir)
    b = g.prism(g.ccw([(-9.5, 5.2), (9.5, 5.2), (9.5, 2.0), (0, -3.9), (-9.5, 2.0)]), top, 1.2, ch_top=0.4)
    o, n = f.origin.toTuple(), f.zDir.toTuple()
    hole = g.cyl(o, n, L.FIT["screw_hole_mm"], 10)
    pin = pin_hole(f.toWorldCoords((0, 5.0, -0.01)).toTuple(), n, 1.6)
    return a.cut(hole).cut(pin), b.cut(hole)


def toe():
    """One toe, pointing forward: a flange inside the shell holds it, nothing is glued. Returns (orange, black)."""
    w, x0 = L.TOE_W / 2, L.R_LOW - L.WALL
    z0 = L.PLATE_TOP + 0.1
    flange = g.box(x0 - 1.9, x0 - 0.1, -w - 2.0, w + 2.0, z0, L.TOE_TOP - 0.3)
    neck = g.box(x0 - 0.2, L.R_LOW + 0.3, -w, w, z0, L.TOE_TOP)
    r = L.R_LOW + 0.2
    side = [(r, z0), (r + 5.2, 0.7), (r + 6.4, 0.7), (r + 6.6, 2.8), (r + 3.6, 8.4), (r, L.TOE_TOP)]
    talon = g.prism([(x, -z) for x, z in side], cq.Plane(origin=(0, -w, 0), xDir=(1, 0, 0), normal=(0, 1, 0)), 2 * w, ch_top=0.8, ch_bot=0.8)
    s = g.union(flange, neck, talon).clean()
    return s.intersect(g.box(0, L.TOE_SWAP, -20, 20, -5, 40)), s.intersect(g.box(L.TOE_SWAP, 90, -20, 20, -5, 40))


def bottom_plate():
    z0, z1 = L.FOOT, L.PLATE_TOP
    s = octagon([(L.R_LOW - 1.0, z0), (L.R_LOW - 0.2, z0 + 0.8), (L.R_LOW - 0.2, z1)])
    e = z1 - 0.5                                        # everything on the plate starts a little inside it
    bl, bw, bt = L.BOARD
    x0, x1, yb = L.BOARD_X - bl / 2, L.BOARD_X + bl / 2, bw / 2 + 0.2
    zb, zt = L.BOARD_Z, L.BOARD_Z + bt
    add = [g.box(x1 - 3.0, x1 + 0.2, -10.0, 10.0, e, zb), g.box(x0 + 7.5, x1 - 7.0, -5.0, 5.0, e, zb)]
    add += [g.box(x1 + 0.2, x1 + 1.8, -10.0, 10.0, e, zt)]
    for s_ in (1, -1):
        lo, hi = sorted((s_ * yb, s_ * (yb + 1.6)))
        add += [g.box(x0 - 0.2, x1 - 1.2, lo, hi, e, zt)]                                       # rails along the board
        lo, hi = sorted((s_ * 7.5, s_ * (yb + 1.6)))
        add += [g.box(x0 - 1.1, x0 - 0.2, lo, hi, e, zt), g.box(x0 - 1.1, x0 + 2.4, lo, hi, e, zb)]
        add += [g.cyl((L.CLAMP_X, s_ * L.CLAMP_Y, e), (0, 0, 1), 7.6, L.CLAMP_Z - e)]
    r = L.WELL_D / 2
    add += [g.cyl((x, y, e), (0, 0, 1), 2 * (r + L.WELL_WALL), L.WELL_TOP - e).cut(g.cyl((x, y, z1), (0, 0, 1), 2 * r, 60)) for x, y in L.WELLS]
    cx, cy, cd, ch = L.CAP
    add += [g.cyl((cx, cy, e), (0, 0, 1), cd + 3.6, 9.0).cut(g.cyl((cx, cy, z1), (0, 0, 1), cd + 0.4, 60)).cut(g.box(cx - 1.2, cx + 1.2, cy, cy + 20, z1 + 2, 60))]
    bx, by, bd, bh = L.BUZZER
    add += [g.cyl((bx, by, e), (0, 0, 1), bd + 2.8, 4.5).cut(g.cyl((bx, by, z1), (0, 0, 1), bd + 0.3, 60))]
    s = g.union(s, *add)
    for x, y in L.WELLS:                                # the wells touch neighbours: keep every one open
        s = s.cut(g.cyl((x, y, z1), (0, 0, 1), 2 * r, 60))
    s = s.cut(g.cyl((bx, by, z1), (0, 0, 1), bd + 0.3, 60))
    for i in range(6):
        s = s.cut(g.cyl((bx + 3.2 * math.cos(i * math.pi / 3), by + 3.2 * math.sin(i * math.pi / 3), 0), (0, 0, 1), 1.8, 20))
    for x, y in L.COLUMNS:
        s = s.cut(g.cyl((x, y, 0), (0, 0, 1), L.FIT["screw_hole_mm"], 20)).cut(g.cyl((x, y, z1), (0, 0, 1), 2 * L.COLUMN_R + 0.8, 40))
    for s_ in (1, -1):
        s = s.cut(insert_hole((L.CLAMP_X, s_ * L.CLAMP_Y, L.CLAMP_Z), (0, 0, -1), depth=5.6))
    return s.clean()


def foot_ring():
    """TPU: the robot's grip on the desk. The three screws of the bottom plate hold it, their heads sink in."""
    s = octagon([(L.R_LOW - 1.8, 0.0), (L.R_LOW - 1.4, 0.4), (L.R_LOW - 1.4, L.FOOT)]).cut(octagon([(L.R_LOW - 7.4, -1), (L.R_LOW - 7.4, 9)]))
    body = octagon([(L.R_LOW - 1.8, 0.0), (L.R_LOW - 1.4, 0.4), (L.R_LOW - 1.4, L.FOOT)])
    s = g.union(s, *[g.cyl((x, y, 0), (0, 0, 1), 13.0, L.FOOT) for x, y in L.COLUMNS]).intersect(body)
    for x, y in L.COLUMNS:
        s = s.cut(g.cyl((x, y, -1), (0, 0, 1), L.FIT["screw_hole_mm"], 20)).cut(g.cyl((x, y, -1), (0, 0, 1), 7.0, L.FOOT))
    return s.clean()                                    # 1 mm stays under each head


def board_clamp():
    """A bar over the board: it touches the edges only."""
    y, w = L.CLAMP_Y, 3.0
    bar = g.prism(g.chamfered_rect(w, y + 3.6, 1.4), cq.Plane(origin=(L.CLAMP_X, 0, L.CLAMP_Z)), 2.2, ch_top=0.5)
    zt = L.BOARD_Z + L.BOARD[2]
    for s_ in (1, -1):
        lo, hi = sorted((s_ * 10.2, s_ * 12.6))
        bar = g.union(bar, g.box(L.CLAMP_X - w, L.CLAMP_X + w, lo, hi, zt, L.CLAMP_Z + 0.5))
        bar = bar.cut(g.cyl((L.CLAMP_X, s_ * y, 0), (0, 0, 1), L.FIT["screw_hole_mm"], 40))
    return bar.clean()


def slide_ring():
    r0, r1 = L.RING_R
    return g.ring(cq.Plane(origin=(0, 0, L.ROOF_Z + L.RING_H - L.RING_T)), 2 * r1, 2 * r0, L.RING_T)


def retainers():
    """Two half rings, screwed to the roof: the turntable can turn under them and cannot lift."""
    r0, r1 = L.RET_R
    zf, zt = L.FLANGE_TOP + L.CLAMP_GAP, L.RET_TOP
    prof = [(r0, zf), (L.FLANGE_R + 0.4, zf), (L.FLANGE_R + 0.4, L.ROOF_Z + 0.02), (r1, L.ROOF_Z + 0.02), (r1, zt - 2.2), (r1 - 2.2, zt), (r0, zt)]
    ring = cq.Workplane("XZ").polyline(prof).close().revolve(360, (0, 0, 0), (0, 1, 0)).val().cut(g.box(-60, 60, -0.25, 0.25, 30, 60))
    for x, y in L.RING_SCREWS:
        ring = ring.cut(g.cyl((x, y, 30), (0, 0, 1), L.FIT["screw_hole_mm"], 30)).cut(g.cyl((x, y, zt - 1.75), (0, 0, 1), 6.4, 10))
    left, right = sorted(ring.Solids(), key=lambda s: -s.Center().y)
    return left, right
