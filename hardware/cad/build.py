"""Builds everything from ../params.toml. Run ./cad.sh.

Writes: buho-assembly.step (every component named), step/ (each printed part where it sits in the robot),
stl/ (each printed part lying as it prints), ../../sim/assets/ (three meshes for the simulator), CAD_REPORT.md.
"""
import pathlib
import struct
import sys

import cadquery as cq
import trimesh

import assembly
import base
import layout as L
import refs
from fit_test import fit_tests

HERE = pathlib.Path(__file__).parent
SIM = HERE.parents[1] / "sim" / "assets"
SLUG = "buho"
BED_MM = 200.0
RGB = {"white": (0.95, 0.94, 0.92), "black": (0.12, 0.12, 0.13), "orange": (1.0, 0.36, 0.1), "yellow": (0.98, 0.78, 0.12), "tpu": (0.17, 0.17, 0.18), "steel": (0.66, 0.67, 0.69)}
_f = base._facet(L.BREAST_Z).zDir

# Which way each part points up on the bed (a direction in its own frame).
UP = {"shell": (0, 0, -1), "bottom_plate": (0, 0, 1), "foot_ring": (0, 0, -1), "breast": _f.toTuple(), "name_plate": base._name_plane().zDir.toTuple(),
      "board_clamp": (0, 0, -1), "slide_ring": (0, 0, 1), "retainer": (0, 0, -1), "toe": (1, 0, 0), "turntable": (0, 0, 1), "grommet": (0, 0, -1),
      "arm_left": (0, -1, 0), "arm_right": (0, 1, 0), "ear_disc": (0, 1, 0), "ear_cap": (0, -1, 0), "skull": (-1, 0, 0), "eye_frame": (1, 0, 0),
      "iris": (1, 0, 0), "mask": (1, 0, 0), "beak": (1, 0, 0), "crown": (0, 0, -1), "jaw": (0, 0, 1), "feather_1": (0, 0, 1), "feather_2": (0, 0, 1),
      "feather_3": (0, 0, 1), "brow_left": (1, 0, 0), "brow_right": (1, 0, 0), "tuft_left": (-1, 0, 0), "tuft_right": (-1, 0, 0)}
# What the simulator shows: the outside, no screws and no insides.
SIM_SKIP = ("board_clamp", "slide_ring", "skull", "grommet")
# Its colours, 0 to 31 for red, green and blue. Black is lighter than the plastic, or the arms vanish on the dark page; the iris stays dark behind the displays.
SIM_RGB = {"white": (29, 29, 28), "black": (7, 7, 7), "orange": (30, 12, 5), "yellow": (30, 24, 5), "tpu": (5, 5, 5)}
SIM_DARK = {"iris": (4, 4, 4)}
# Hollow shells and a point inside: what faces this point is the inside, and dark. The page has no shadows, so a white inside would shine through the vents.
SIM_HOLLOW = {"shell": (0, 0, 15), "crown": (-10, 0, 0), "jaw": (-10, 0, 0)}


def lay(shape, up):
    """Turn `up` to the sky and put the part on z = 0, centred."""
    up = cq.Vector(*up).normalized()
    ref = cq.Vector(1, 0, 0) if abs(up.x) < 0.9 else cq.Vector(0, 1, 0)
    pl = cq.Plane(origin=(0, 0, 0), xDir=(ref - up * ref.dot(up)).normalized(), normal=up)
    s = shape.transformShape(pl.fG)
    b = s.BoundingBox()
    return s.translate(cq.Vector(-(b.xmin + b.xmax) / 2, -(b.ymin + b.ymax) / 2, -b.zmin))


def stl(shape, path, tol=0.01, ang=0.1):
    cq.exporters.export(cq.Workplane(obj=shape), str(path), tolerance=tol, angularTolerance=ang)


def print_stl(shape, path):
    """An STL to print. Returns whether the mesh is closed."""
    stl(shape, path)
    return trimesh.load(path).is_watertight


def one_each(parts):
    """part name -> one solid: two colours of one print are joined, copies are left out."""
    out = {}
    for p in parts:
        if p["part"] == p["name"] or p["name"] in ("retainer_1", "toe_1", "ear_disc_left", "ear_cap_left"):
            out.setdefault(p["part"], []).append(p["shape"])
        elif p["name"] in ("breast_black", "toe_1_black", "name_plate_black"):
            out[p["part"]].append(p["shape"])
    return {k: v[0] if len(v) == 1 else v[0].fuse(v[1]).clean() for k, v in out.items()}


def coloured_stl(coloured, path, tol, ang):
    """Binary STL with a colour in the two spare bytes of each triangle: bit 15 set, then 5 bits each for red, green, blue (see sim/README.md)."""
    def bits(rgb):
        return 0x8000 | rgb[0] << 10 | rgb[1] << 5 | rgb[2]

    rows = []
    for shape, rgb, middle in coloured:
        points, triangles = shape.tessellate(tol, ang)
        for i, j, k in triangles:
            a, b, c = points[i], points[j], points[k]
            inside = middle and (b - a).cross(c - a).dot((a + b + c) / 3 - cq.Vector(*middle)) < 0
            rows.append(struct.pack("<12fH", 0, 0, 0, *a.toTuple(), *b.toTuple(), *c.toTuple(), bits(SIM_RGB["tpu"] if inside else rgb)))      # the page works out the normals
    path.write_bytes(b"millimetres, coloured, from hardware/cad/build.py".ljust(80) + struct.pack("<I", len(rows)) + b"".join(rows))


def sim_meshes(parts):
    SIM.mkdir(parents=True, exist_ok=True)
    down = cq.Vector(0, 0, -L.AXIS_Z)
    sizes = []
    for grp in ("base", "neck", "head"):
        shown = [p for p in parts if p["group"] == grp and p["name"] not in SIM_SKIP]
        path = SIM / f"{grp}.stl"
        coloured = [(p["shape"].translate(down) if grp == "neck" else p["shape"], SIM_DARK.get(p["name"], SIM_RGB[p["colour"]]), SIM_HOLLOW.get(p["name"])) for p in shown]
        if grp == "head":                              # the displays' dark glass round the lit area, which the page draws just in front of it
            glass = cq.Workplane("XY").box(0.5, 26.0, 15.0).val()
            coloured += [(glass.translate(cq.Vector(L.FRAME_X[1] - 0.27, s * L.HEAD["eye_spacing_mm"] / 2, L.EYE_Z)), (1, 1, 1), None) for s in (1, -1)]
        coloured_stl(coloured, path, 0.12, 0.35)
        sizes.append(f"{grp}.stl {path.stat().st_size / 1e6:.2f} MB")
        if path.stat().st_size > 1_000_000:
            sys.exit(f"{path.name} is over 1 MB")
    return sizes


def main():
    parts = assembly.printed()
    for d in ("step", "stl"):
        (HERE / d).mkdir(exist_ok=True)
        for f in (HERE / d).iterdir():
            f.unlink()
    rows, problems = [], []
    for name, s in one_each(parts).items():
        flat = lay(s, UP[name])
        bb = flat.BoundingBox()
        if max(bb.xlen, bb.ylen) > BED_MM:
            problems.append(f"{name} does not fit the bed")
        if not s.isValid():
            problems.append(f"{name} is not a valid solid")
        cq.exporters.export(cq.Workplane(obj=s), str(HERE / "step" / f"{name}.step"))
        if not print_stl(flat, HERE / "stl" / f"{name}.stl"):
            problems.append(f"{name}: the mesh is open")
        p = next(q for q in parts if q["part"] == name)
        n = len({q["name"] for q in parts if q["part"] == name and not q["name"].endswith("_black")})
        rows.append(f"| {name} | {n} | {bb.xlen:.1f} x {bb.ylen:.1f} x {bb.zlen:.1f} | {s.Volume() / 1000:.1f} | {assembly.grams(s, p['material']):.1f} | {p['material']} |")
    for name, (s, up) in fit_tests().items():
        if not print_stl(lay(s, up), HERE / "stl" / f"{name}.stl"):
            problems.append(f"{name}: the mesh is open")
    asm = cq.Assembly(name=SLUG)
    for p in parts + assembly.bought("full"):
        if p.get("subs"):                              # a library part keeps its pieces: the manual colours each
            sub = cq.Assembly(name=p["name"])
            for leaf, s in p["subs"]:
                sub.add(cq.Workplane(obj=assembly.placed({**p, "shape": s})), name=leaf)
            asm.add(sub)
            continue
        r = RGB.get(p["colour"], (0.3, 0.42, 0.6) if p["name"].startswith("pcb_") else (0.78, 0.63, 0.3) if p["name"].startswith("ins_") else (0.6, 0.6, 0.6))
        asm.add(cq.Workplane(obj=assembly.placed(p)), name=p["name"], color=cq.Color(*r))
    asm.add(cq.Workplane(obj=refs.wires()), name="ref_loom", color=cq.Color(0.17, 0.17, 0.18))
    asm.save(str(HERE / f"{SLUG}-assembly.step"))
    sizes = sim_meshes(parts)
    (HERE / "CAD_REPORT.md").write_text("\n".join(
        ["# CAD report", "", "Written by `build.py`. Do not edit. Collisions, balance and walls: `CHECK_REPORT.md`.", "",
         "| Part | Qty | Size as printed (mm) | Volume (cm3) | Estimated mass, one (g) | Material |", "| --- | --- | --- | --- | --- | --- |", *rows, "",
         "Simulator meshes: " + ", ".join(sizes) + ".", ""] + [f"- PROBLEM: {p}" for p in problems]) + "\n")
    print(f"{len(rows)} printed parts; " + ", ".join(sizes))
    if problems:
        sys.exit("\n".join(problems))


if __name__ == "__main__":
    main()
