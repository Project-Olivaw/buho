"""What the three concepts share: the real servos and displays in their real places, simple arms and a
turntable, the lit eyes. A concept adds armour, face and base to it. Outside shapes only: the chosen concept
is detailed in hardware/cad/. A part is name -> (solid, colour); names starting with h_ pitch with the head."""
import pathlib
import sys

import cadquery as cq

HERE = pathlib.Path(__file__).parent
sys.path.append(str(HERE.parents[2] / "hardware" / "cad"))            # only for olivaw_parts
import geom as g  # noqa: E402
import layout as L  # noqa: E402
import olivaw_parts as op  # noqa: E402

PT = g.plane_through
Z = L.AXIS_Z
FINISH = {"plastic_black": "black", "plastic_white": "#E9E6DF", "brass": "#C9A24B", "steel_dark": "steel", "wrap_blue": "#2F5FA8",
          "mask_blue": "#1F4E9C", "screen": "glass", "lens": "glass", "wire_brown": "#5B3A21", "wire_red": "red", "wire_orange": "orange"}


def up(s, dz=None):
    """Head frame to robot frame."""
    return s.translate(cq.Vector(0, 0, Z if dz is None else dz))


def eye(cx, cz, w, h, x):
    """A soft pill, as olivaw-eyes draws it, on the glass at x."""
    s = cq.Workplane("YZ").workplane(offset=x).center(cx, cz).rect(w, h).extrude(0.15).edges("|X").fillet(min(w, h) * 0.42).val()
    return s


def eyes(x, dz=0.0, toe=0.0, tilt=0.0, w=8.6, h=9.6, look=1.2):
    out = {}
    for sy, n in ((1, "L"), (-1, "R")):
        glass = g.box(x - 0.2, x, sy * L.EYE_Y - 13.0, sy * L.EYE_Y + 13.0, L.EYE_Z + dz - 7.5, L.EYE_Z + dz + 7.5)
        lit = eye(sy * L.EYE_Y + look, L.EYE_Z + dz, w, h, x + 0.05)
        out[f"h_glass_{n}"] = (glass, "glass")
        out[f"h_eye_{n}"] = (lit, "screen")
    return out


def servo_yaw():
    p = op.get("mg90s", detail="simple", horn="single", lead_mm=4.0)
    return p.compound(op.loc(0, 0, L.SERVO_YAW_Z, rz=180))


def pitch_servo_top():
    """The pitch servo as the arm side sees it: tabs on the skull plate, boss and horn under the arm."""
    y, m = L.SKULL_Y, L.MG
    case = g.box(-(m["len"] - m["shaft_from_end"]), m["shaft_from_end"], y - m["below"], y + m["above"], -m["wid"] / 2, m["wid"] / 2)
    tabs = g.box(-5.5 - m["tab_span"] / 2, -5.5 + m["tab_span"] / 2, y, y + m["tab_t"], -m["wid"] / 2, m["wid"] / 2)
    boss = g.cyl((0, y + m["above"], 0), (0, 1, 0), m["boss_d"], 2.2)
    horn = g.cyl((0, L.HORN_Y, 0), (0, 1, 0), m["horn_hub_d"], m["horn_h"])
    return g.union(case, tabs, boss), horn


def screw(p, axis, d=5.7):
    """A button-head M3 seen from outside, its head standing on p."""
    a = cq.Vector(*axis).normalized()
    h = cq.Solid.makeCylinder(d / 2, 1.0, cq.Vector(*p), a).fuse(cq.Solid.makeCone(d / 2, d / 3.2, 0.75, cq.Vector(*p) + a, a))
    ref = cq.Vector(0, 0, 1) if abs(a.z) < 0.9 else cq.Vector(1, 0, 0)
    pl = cq.Plane(origin=cq.Vector(*p) + a * 0.75, xDir=ref.cross(a), normal=a)
    return h.cut(cq.Workplane(pl).polygon(6, 2.3).extrude(3).val())


def write(parts, out):
    """One STL per part and index.json (file -> colour) for the renderer."""
    import json
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    for f in out.glob("*.stl"):
        f.unlink()
    index = {}
    for name, (solid, colour) in parts.items():
        cq.exporters.export(cq.Workplane(obj=solid), str(out / f"{name}.stl"), tolerance=0.03, angularTolerance=0.15)
        index[f"{name}.stl"] = colour
    (out / "index.json").write_text(json.dumps(index, indent=1))
    lo = [min(s.BoundingBox().xmin for s, _ in parts.values()), min(s.BoundingBox().ymin for s, _ in parts.values())]
    bb = cq.Compound.makeCompound([s for s, _ in parts.values()]).BoundingBox()
    print(f"{out.name}: {len(parts)} parts, {bb.xlen:.0f} x {bb.ylen:.0f} x {bb.zlen:.0f} mm, from {lo[0]:.0f}, {lo[1]:.0f}")
