"""python sheet.py <folder with a1.png...c3.png> <out.jpg>: the three concepts on one page."""
import pathlib
import sys

from PIL import Image, ImageDraw, ImageFont

src, out = pathlib.Path(sys.argv[1]), sys.argv[2]
FONTS = pathlib.Path(__file__).parents[2] / "manual" / "latex" / "fonts"
big, small = ImageFont.truetype(str(FONTS / "SairaExpanded-ExtraBold.ttf"), 44), ImageFont.truetype(str(FONTS / "SourceSansPro-Regular.otf"), 30)
TEXT = {"a": ("A  Visor", "Field helmet, black visor, brow blade, fin"), "b": ("B  Owl", "Eye shrouds, brow blades into ear tufts, toes"),
        "c": ("C  Frame", "Mask on an open cage, crest, side lens")}
W, H1, H2, pad = 900, 1000, 450, 24
page = Image.new("RGB", (3 * W + 4 * pad, H1 + H2 + 3 * pad + 130), "#F9F5EE")
d = ImageDraw.Draw(page)
for i, c in enumerate("abc"):
    x = pad + i * (W + pad)
    page.paste(Image.open(src / f"{c}1.png").convert("RGB"), (x, 130))
    for j, n in enumerate((2, 3)):
        im = Image.open(src / f"{c}{n}.png").convert("RGB").resize((438, 438), Image.LANCZOS)
        page.paste(im, (x + j * 462, 130 + H1 + pad))
    d.text((x, 14), TEXT[c][0], font=big, fill="#1F1D1A")
    d.text((x, 76), TEXT[c][1], font=small, fill="#6F6A62")
page.save(out, quality=88)
