"""What render_blender.py draws, as JSON on stdout, and `join`, which puts the finished pictures together. Called by pictures.sh."""
import json
import pathlib
import sys
import tomllib

ROOT = pathlib.Path(__file__).parents[2]
P = tomllib.loads((ROOT / "hardware" / "params.toml").read_text())
AXIS = P["joints"]["pitch_axis_z_mm"]
LOOK = {"light": 0.55, "floor": "#6A655E", "wall": "#5A564F"}
ATT = P["attitudes"]
POSES = [("idle", 0, ATT["idle_pitch_deg"], 24), ("working", -22, ATT["work_pitch_deg"], 24), ("needs you", 26, ATT["attention_pitch_deg"], 24), ("asleep", 8, ATT["sleep_pitch_deg"], 24)]


def concept(work, c):
    yaw, pitch = {"a": (-8, 4), "b": (-10, 6), "c": (-8, 3)}[c]
    shot = lambda n, az, el, size, fill: {"out": f"{work}/{c}{n}.png", "az": az, "el": el, "size": size, "fill": fill}  # noqa: E731
    return {"axis_z": 78, "still": ["base", "ring", "scr_ring", "foot", "plate"], **LOOK, "robots": [{"mesh": f"{work}/{c}", "yaw": yaw, "pitch": pitch}], "samples": 40,
            "shots": [shot(1, 30, 13, [900, 1000], 0.98), shot(2, 0, 3, [640, 640], 0.98), shot(3, 150, 18, [640, 640], 0.98)]}


def owl(work, yaw, pitch, shots, samples):
    return {"axis_z": AXIS, "still": ["base"], **LOOK, "robots": [{"mesh": f"{work}/owl", "yaw": yaw, "pitch": pitch}], "samples": samples, "shots": shots}


def main():
    what, work = sys.argv[1], sys.argv[2]
    if what == "concept":
        print(json.dumps(concept(work, sys.argv[3])))
    elif what == "hero":
        print(json.dumps(owl(work, 16, 8, [{"out": f"{work}/hero.png", "az": 34, "el": 10, "size": [1500, 1500], "fill": 1.2}], 96)))
    elif what == "views":
        size = [760, 820]
        print(json.dumps(owl(work, 0, 0, [{"out": f"{work}/v{i}.png", "az": az, "el": el, "size": size, "fill": 1.18} for i, (az, el) in enumerate(((0, 3), (90, 5), (155, 20)))], 48)))
    elif what == "poses":
        # Four robots would need four times the memory, so one job draws one robot; the caller asks for this once per pose.
        print(json.dumps({"many": [owl(work, y, p, [{"out": f"{work}/p{i}.png", "az": az, "el": 7, "size": [620, 700], "fill": 1.18}], 40) for i, (_, y, p, az) in enumerate(POSES)]}))
    elif what == "join":
        join(pathlib.Path(work), pathlib.Path(sys.argv[3]))


def join(work, out):
    from PIL import Image, ImageDraw, ImageFont
    font = ImageFont.truetype(str(ROOT / "docs/manual/latex/fonts/SairaExpanded-ExtraBold.ttf"), 30)
    Image.open(work / "hero.png").convert("RGB").save(out / "owl.jpg", quality=90)
    for name, files, words in (("owl-views.jpg", ["v0", "v1", "v2"], ["front", "left", "back"]), ("owl-poses.jpg", [f"p{i}" for i in range(4)], [p[0] for p in POSES])):
        ims = [Image.open(work / f"{f}.png").convert("RGB") for f in files]
        gap, w, h = 16, ims[0].width, ims[0].height
        page = Image.new("RGB", (len(ims) * (w + gap) - gap, h + 58), "#F9F5EE")
        d = ImageDraw.Draw(page)
        for i, (im, t) in enumerate(zip(ims, words)):
            page.paste(im, (i * (w + gap), 58))
            d.text((i * (w + gap) + 4, 10), t, font=font, fill="#1F1D1A")
        page.save(out / name, quality=88)


main()
