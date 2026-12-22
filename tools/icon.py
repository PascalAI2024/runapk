"""Draw assets/runapk.ico: a phone in a window, with a play mark. Needs Pillow."""
from pathlib import Path
from PIL import Image, ImageDraw

S = 1024
INK, PAPER, CORAL = "#15171C", "#F5F1E8", "#FF5A36"
img = Image.new("RGBA", (S, S))
d = ImageDraw.Draw(img)
d.rounded_rectangle((0, 0, S - 1, S - 1), 210, fill=CORAL)
d.rounded_rectangle((282, 104, 742, 920), 92, fill=INK)
d.rounded_rectangle((330, 160, 694, 864), 48, fill=PAPER)
d.polygon([(436, 372), (436, 652), (652, 512)], fill=CORAL)
out = Path(__file__).parent.parent / "assets" / "runapk.ico"
img.save(out, sizes=[(n, n) for n in (16, 24, 32, 48, 64, 128, 256)])
img.save(out.with_suffix(".icns"))
img.resize((256, 256), Image.LANCZOS).save(out.with_suffix(".png"))
