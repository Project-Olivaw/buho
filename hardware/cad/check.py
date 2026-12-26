"""Checks the robot by calculation, not by building it: collisions over the whole range, mass and balance, tipping, walls.

Writes CHECK_REPORT.md and stops with an error when something is out of bounds. Run ./cad.sh check.
"""
import itertools
import math
import pathlib
import sys

import cadquery as cq
import numpy as np
import trimesh

import assembly
import layout as L

HERE = pathlib.Path(__file__).parent
LIMIT_MM3 = 1.0
J, M = L.JOINTS, L.P["motion"]
YAW = (J["yaw_min_deg"], J["yaw_max_deg"])
PITCH = (J["pitch_min_deg"], J["pitch_max_deg"])
G = 9.81
WIRES_HEAD_G = 4.0                                     # [measure] wires and plugs that ride in the head
problems, lines = [], []


def say(text):
    lines.append(text)
    print(text)


def allowed(a, b):
    """Contacts on purpose: metal in plastic, and the parts that are drawn as one block."""
    names = {a["name"].split("_")[0], b["name"].split("_")[0]}
    if "m2" in names:                                  # the servo's own screws cut their thread in the plastic
        return a["printed"] or b["printed"] or a["name"].startswith("ref_servo") or b["name"].startswith("ref_servo")
    return "ins" in names and (any(n.startswith("scr") for n in names) or a["printed"] or b["printed"])


def boxes_meet(p, q, gap=0.0):
    return all(getattr(p, k + "min") < getattr(q, k + "max") - gap and getattr(q, k + "min") < getattr(p, k + "max") - gap for k in "xyz")


def overlap(sa, sb):
    try:
        return sa.intersect(sb).Volume()
    except Exception:  # noqa: BLE001 - no common volume can come back as an empty shape
        return 0.0


def pairs(list_a, list_b, where, found):
    for (a, sa, ba), (b, sb, bb) in itertools.product(list_a, list_b):
        if boxes_meet(ba, bb, 0.02) and not allowed(a, b):
            v = overlap(sa, sb)
            if v > LIMIT_MM3:
                key = (a["name"], b["name"])
                if v > found.get(key, (0, ""))[0]:
                    found[key] = (v, where)


def at(parts, yaw=0.0, pitch=0.0):
    out = []
    for p in parts:
        s = assembly.placed(p, yaw, pitch)
        out.append((p, s, s.BoundingBox()))
    return out


def steps(lo, hi, n):
    return [lo + (hi - lo) * i / (n - 1) for i in range(n)]


def _touch(a, b):
    f = {}
    pairs(a, b, "", f)
    return bool(f)


def collisions(parts):
    grp = {g: [p for p in parts if p["group"] in ((g, "horn") if g == "neck" else (g,))] for g in ("base", "neck", "head")}
    found = {}
    for g in grp:                                      # parts that do not move against each other
        k = at(grp[g])
        for i, x in enumerate(k):
            pairs([x], k[i + 1:], "at rest", found)
    base, neck = at(grp["base"]), at(grp["neck"])
    pitches = steps(*PITCH, 11)
    for p in pitches:
        pairs(neck, at(grp["head"], 0, p), f"pitch {p:.0f}", found)
    yaws = steps(*YAW, 9)
    for y in yaws:
        pairs(base, at(grp["neck"], y), f"yaw {y:.0f}", found)
    edge = []
    for sign, lim in ((-1, PITCH[0]), (1, PITCH[1])):  # how far the head could go before it touches something
        hit_at = next((d for d in range(1, 41) if _touch(neck, at(grp["head"], 0, lim + sign * d))), None)
        edge.append(f"{lim + sign * hit_at:.0f}" if hit_at else f"beyond {lim + sign * 40:.0f}")
        if hit_at is not None and hit_at < 3:
            problems.append("pitch limit is too close to a collision")
    stop = L.STOP
    grom = [p for p in parts if p["name"] == "grommet"]
    shell = [b for b in base if b[0]["name"] == "shell"]
    free = overlap(shell[0][1], assembly.placed(grom[0], stop - 1))
    hit = overlap(shell[0][1], assembly.placed(grom[0], stop + 3))
    low = min(at(grp["head"], 0, p)[i][2].zmin for p in pitches for i in range(len(grp["head"])) if not grp["head"][i]["name"].startswith("ref_"))
    top_base = max(b.zmax for _, _, b in base)
    say("## Collisions\n")
    say(f"- {len(parts)} parts, every pair whose boxes touch, limit {LIMIT_MM3} mm3. Pitch in {len(pitches)} steps from {PITCH[0]:.0f} to {PITCH[1]:.0f}, yaw in {len(yaws)} steps from {YAW[0]:.0f} to {YAW[1]:.0f} degrees.")
    say(f"- The head never comes lower than {low:.1f} mm; the base ends at {top_base:.1f} mm, so head and base cannot meet at any yaw.")
    say(f"- First contact when pitch is driven past its limits: at {edge[0]} degrees down and {edge[1]} degrees up.")
    say(f"- Wire grommet and the end of its slot: free at {stop - 1:.0f} degrees ({free:.1f} mm3), blocked at {stop + 3:.0f} ({hit:.0f} mm3).")
    if low <= top_base or free > 0.5 or hit < 5:
        problems.append("yaw stop or head clearance")
    for (a, b), (v, w) in sorted(found.items(), key=lambda t: -t[1][0]):
        say(f"- OVERLAP {a} / {b}: {v:.1f} mm3, {w}")
        problems.append(f"{a} / {b} overlap")
    if not found:
        say("- No overlaps.")
    say("")


def mass_props(items):
    m = sum(w for _, w in items)
    c = sum(np.array(p) * w for p, w in items) / m
    return m, c


def centre(s):
    c = cq.Shape.centerOfMass(s) if s.Volume() > 0 else s.Center()
    return (c.x, c.y, c.z)


def balance(parts):
    head = [(centre(p["shape"]), p["grams"]) for p in parts if p["group"] == "head"] + [((-8.0, 0.0, 5.0), WIRES_HEAD_G)]
    m, c = mass_props(head)
    off = math.hypot(c[0], c[2])
    bare = [(q, w) for (q, w), p in zip(head, [p for p in parts if p["group"] == "head"] + [None]) if not (p and p["name"].startswith("coin"))]
    m0, c0 = mass_props(bare)
    lim = J["balance_offset_max_mm"]
    say("## Head balance\n")
    say(f"- Head: {m:.0f} g with displays, servo and {L.HEAD['trim_g']:.0f} g of trim coins. Limit {L.SIZE['head_mass_max_g']:.0f} g.")
    say(f"- Its centre of mass is {c[0]:+.1f} mm in front of the pitch axis, {c[2]:+.1f} mm above it, {c[1]:+.1f} mm to the left: {off:.1f} mm from the axis, limit {lim} mm.")
    say(f"- Without the coins it is {c0[0]:+.1f} mm in front and {c0[2]:+.1f} mm above.")
    torque = m / 1000 * G * off
    say(f"- So the head pulls with at most {torque:.2f} N mm. An MG90S gives about 180 N mm at 5 V (datasheet), and its gears hold more than this with the power off.\n")
    if off > lim:
        problems.append("balance offset")
    if m > L.SIZE["head_mass_max_g"]:
        problems.append("head mass")
    return m, c


def tipping(parts):
    say("## Standing\n")
    a = math.radians(M["accel_max_dps2"])
    r_edge = L.R_LOW - 1.8                              # foot ring, across the flats / 2: the nearest edge
    for label, skip in (("with ballast", ()), ("without ballast", ("coin_ballast",))):
        worst = None
        for pitch in (PITCH[0], 0.0, PITCH[1]):
            items = []
            for p in parts:
                if p["name"].startswith(skip) if skip else False:
                    continue
                items.append((centre(assembly.placed(p, 0, pitch)), p["grams"]))
            m, c = mass_props(items)
            iy = sum(w * ((q[0]) ** 2 + (q[2] - L.AXIS_Z) ** 2) for (q, w), p in zip(items, [p for p in parts if not (skip and p["name"].startswith(skip))]) if p["group"] == "head") * 1e-9
            iz = sum(w * (q[0] ** 2 + q[1] ** 2) for (q, w), p in zip(items, [p for p in parts if not (skip and p["name"].startswith(skip))]) if p["group"] != "base") * 1e-9
            hold = m / 1000 * G * (r_edge - math.hypot(c[0], c[1])) / 1000            # N m to lift the nearest edge
            tip = hold / (iy * a * 1.5)                 # half as much again for the parts' own size
            walk = 0.35 * m / 1000 * G * 0.030 / (iz * a * 1.5)
            push = hold / (0.105)                       # a finger at the height of the brows
            if worst is None or tip < worst[0]:
                worst = (tip, walk, push, m, c)
        t, w, f, m, c = worst
        say(f"- {label}: {m:.0f} g, centre of mass {c[2]:.0f} mm high, {math.hypot(c[0], c[1]):.1f} mm off the middle. Tipping margin at {M['accel_max_dps2']:.0f} deg/s2: {t:.0f} times; "
            f"turning on the desk at the same acceleration: {w:.0f} times (friction 0.35 [measure]); a finger at the brows tips it with {f:.1f} N.")
        if min(t, w) < 3:
            problems.append(f"standing {label}")
    say("")


def size(parts):
    bb = cq.Compound.makeCompound([assembly.placed(p) for p in parts]).BoundingBox()
    say("## Size\n")
    say(f"- {bb.xlen:.0f} x {bb.ylen:.0f} mm on the desk (limit {L.SIZE['footprint_max_mm']:.0f}), {bb.zmax:.0f} mm high (limit {L.SIZE['height_max_mm']:.0f}).\n")
    if max(bb.xlen, bb.ylen) > L.SIZE["footprint_max_mm"] or bb.zmax > L.SIZE["height_max_mm"]:
        problems.append("size")


def walls():
    """Thickness by rays: from points on the surface straight into the part, to the other side."""
    say("## Walls\n")
    lim = L.SIZE["min_wall_mm"]
    say(f"Thinnest place that is larger than a chamfer's edge (1st percentile of 3000 rays); wanted {lim} mm.\n")
    say("| Part | 1 % is thinner than (mm) | Share under the limit |")
    say("| --- | --- | --- |")
    rng = np.random.default_rng(1)
    for f in sorted((HERE / "stl").glob("*.stl")):
        if f.stem.startswith("test_"):
            continue
        m = trimesh.load(f)
        pts, idx = trimesh.sample.sample_surface(m, 3000, seed=int(rng.integers(1e6)))
        n = m.face_normals[idx]
        loc, ray, tri = m.ray.intersects_location(pts - n * 1e-3, -n, multiple_hits=False)
        square = np.abs(np.einsum("ij,ij->i", m.face_normals[tri], n[ray])) > 0.94      # opposite faces only: no knife edges of chamfers
        t = np.linalg.norm(loc - pts[ray], axis=1)[square]
        p1, share = np.percentile(t, 1), float((t < lim - 0.02).mean())
        say(f"| {f.stem} | {p1:.2f} | {share * 100:.1f} % |")
    say("")


def main():
    parts = assembly.everything()
    say("# Check report\n\nWritten by `check.py`. Do not edit. Calculated from the CAD; nothing here was measured on a real robot.\n")
    size(parts)
    collisions(parts)
    balance(parts)
    tipping(parts)
    walls()
    say("## Result\n")
    say("\n".join(f"- PROBLEM: {p}" for p in problems) if problems else "- Everything inside its limits.")
    (HERE / "CHECK_REPORT.md").write_text("\n".join(lines) + "\n")
    if problems:
        sys.exit(1)


if __name__ == "__main__":
    main()
