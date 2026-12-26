"""python picture_meshes.py <folder>: coloured meshes of the whole robot for docs/design/concepts/render_blender.py."""
import json
import pathlib
import sys

import cadquery as cq

import assembly
import geom as g
import layout as L
import refs

LEAF = {"plastic_black": "black", "plastic_white": "#E9E6DF", "plastic_ivory": "#D8C9A0", "brass": "#C9A24B", "gold": "#C9A24B", "steel": "steel", "steel_dark": "steel",
        "shield": "steel", "wrap_blue": "#2F5FA8", "mask_blue": "#1F4E9C", "screen": "glass", "lens": "glass", "chip": "black", "wire_brown": "#5B3A21", "wire_red": "red", "wire_orange": "orange"}


def export(shape, path):
    cq.exporters.export(cq.Workplane(obj=shape), str(path), tolerance=0.03, angularTolerance=0.15)


def main(out):
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    for f in out.glob("*.stl"):
        f.unlink()
    index = {}
    up = cq.Vector(0, 0, L.AXIS_Z)
    prefix = {"base": "base_", "neck": "n_", "horn": "n_", "head": "h_"}
    for p in assembly.everything("full"):
        if p.get("subs"):
            for i, (leaf, s) in enumerate(p["subs"]):
                f = f"{prefix[p['group']]}{p['name']}__{i}.stl"
                export(s.translate(up) if p["group"] in ("head", "horn") else s, out / f)
                index[f] = LEAF.get(leaf.split(".")[0], "#8A8A8A")
            continue
        s = p["shape"].translate(up) if p["group"] in ("head", "horn") else p["shape"]
        f = f"{prefix[p['group']]}{p['name']}.stl"
        export(s, out / f)
        index[f] = p["colour"] or ("#C9A24B" if p["name"].startswith("ins_") else "#1F4E9C" if p["name"].startswith("pcb_") else "steel" if p["name"].startswith("brg_") else "black")
    x = L.GLASS_X
    for sy, n in ((1, "L"), (-1, "R")):                 # the glass and a lit eye on it
        export(g.box(x - 0.1, x + 0.06, sy * L.EYE_Y - 11.1, sy * L.EYE_Y + 11.1, L.EYE_Z - 5.8, L.EYE_Z + 5.8).translate(up), out / f"h_glass_{n}.stl")
        eye = cq.Workplane("YZ").workplane(offset=x + 0.08).center(sy * L.EYE_Y, L.EYE_Z).rect(9.0, 9.6).extrude(0.15).edges("|X").fillet(3.8).val()
        export(eye.translate(up), out / f"h_eye_{n}.stl")
        index |= {f"h_glass_{n}.stl": "glass", f"h_eye_{n}.stl": "screen"}
    export(refs.wires(), out / "n_wires.stl")
    index["n_wires.stl"] = "tpu"
    (out / "index.json").write_text(json.dumps(index, indent=1))
    print(len(index), "meshes")


if __name__ == "__main__":
    main(sys.argv[1])
