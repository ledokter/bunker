"""Makes crates/rf-app/assets/splash.gif (the picture Velopack's installer and updater show) and splash.webp (BUNKER's own
update window) from the logo, crates/rf-app/assets/bunker-wordmark.svg: the emblem and the name on a dark dotted background,
a band of light sweeping across the emblem and a glowing line drawn behind, looped seamlessly.

Replaces the old scene (make_splash.py, rustyfiles.com's 3-D logo) that still showed the name rustyfiles.

    python3 tools/splash/make_splash_bunker.py        (needs Pillow, numpy and rsvg-convert on the PATH)
"""

import math
import os
import subprocess
import tempfile

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
ASSETS = os.path.join(ROOT, "crates", "rf-app", "assets")
YELLOW = (244, 200, 84)
BG = (14, 12, 10)


def logo(width):
    with tempfile.TemporaryDirectory() as d:
        out = os.path.join(d, "w.png")
        subprocess.run(["rsvg-convert", "-w", str(width), os.path.join(ASSETS, "bunker-wordmark.svg"), "-o", out], check=True)
        return Image.open(out).convert("RGBA")


def background(w, h, s):
    im = Image.new("RGB", (w, h), BG)
    d = ImageDraw.Draw(im)
    step = 14 * s
    for y in range(step // 2, h, step):
        for x in range(step // 2, w, step):
            d.ellipse([x - s * 0.6, y - s * 0.6, x + s * 0.6, y + s * 0.6], fill=(34, 30, 26))
    # a soft warm halo behind the emblem
    halo = Image.new("L", (w, h), 0)
    ImageDraw.Draw(halo).ellipse([w * 0.06, h * 0.18, w * 0.46, h * 0.82], fill=70)
    halo = halo.filter(ImageFilter.GaussianBlur(40 * s))
    warm = Image.new("RGB", (w, h), (120, 70, 10))
    return Image.composite(warm, im, halo)


def wave(w, h, s, t):
    """The glowing line behind the logo, its light running along it (t in 0..1)."""
    layer = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    pts = [(x, h * 0.62 - math.sin(x / w * math.pi * 1.6 + 0.4) * h * 0.18 - (x / w) * h * 0.12) for x in range(0, w + 1, 2)]
    d = ImageDraw.Draw(layer)
    d.line(pts, fill=(255, 150, 30, 90), width=max(1, s))
    # the bright run: a short stretch that travels left to right
    n = len(pts)
    head = int(t * n * 1.3)
    for i in range(max(0, head - n // 4), min(n - 1, head)):
        a = int(255 * (1 - (head - i) / (n / 4)))
        d.line([pts[i], pts[i + 1]], fill=(255, 190, 70, a), width=2 * s)
    glow = layer.filter(ImageFilter.GaussianBlur(3 * s))
    return Image.alpha_composite(glow, layer)


def sweep(mark, t):
    """The logo with a diagonal band of light crossing its yellow parts (t in 0..1)."""
    w, h = mark.size
    a = np.asarray(mark).astype(np.float32)
    yellow = (a[..., 0] > 180) & (a[..., 1] > 140) & (a[..., 2] < 140) & (a[..., 3] > 0)
    yy, xx = np.mgrid[0:h, 0:w]
    pos = (xx + yy * 0.6) / (w * 0.45 + h * 0.6)  # 0 at top left of the emblem, 1 past it
    center = -0.3 + t * 1.6
    band = np.clip(1 - np.abs(pos - center) / 0.12, 0, 1) ** 2
    out = a.copy()
    lift = (band * yellow)[..., None] * 0.75
    out[..., :3] = out[..., :3] + (255 - out[..., :3]) * lift
    return Image.fromarray(out.clip(0, 255).astype(np.uint8), "RGBA")


def frames(w, h, s, n):
    bg = background(w, h, s)
    mark = logo(int(w * 0.80))
    mx, my = (w - mark.width) // 2, (h - mark.height) // 2
    # the emblem's glow, fixed
    glow = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    m = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    m.paste(mark, (mx, my), mark)
    yellow_only = Image.fromarray(np.where((np.asarray(m)[..., 2:3] < 140) & (np.asarray(m)[..., 3:4] > 0), np.asarray(m), 0).astype(np.uint8), "RGBA")
    glow = yellow_only.filter(ImageFilter.GaussianBlur(10 * s))
    out = []
    for i in range(n):
        t = i / n
        im = bg.convert("RGBA")
        im = Image.alpha_composite(im, wave(w, h, s, t))
        pulse = 0.55 + 0.25 * (0.5 - 0.5 * math.cos(2 * math.pi * t))
        g = glow.copy()
        g.putalpha(g.getchannel("A").point(lambda v: int(v * pulse)))
        im = Image.alpha_composite(im, g)
        # the sweep in the first half of the loop, then rest
        st = min(1.0, t * 2)
        lit = sweep(mark, st) if t < 0.5 else mark
        im.alpha_composite(lit, (mx, my))
        out.append(im.convert("RGB"))
    return out


def main():
    # the installer's GIF: 520 x 300, 15 frames a second, one palette for all frames
    gif = frames(520, 300, 1, 45)
    pal = gif[len(gif) // 4].quantize(colors=128, method=Image.Quantize.MEDIANCUT)
    q = [f.quantize(palette=pal, dither=Image.Dither.NONE) for f in gif]
    q[0].save(os.path.join(ASSETS, "splash.gif"), save_all=True, append_images=q[1:], duration=1000 // 15, loop=0, optimize=True, disposal=1)
    # BUNKER's own update window: twice the size, 30 frames a second, full colour
    webp = frames(1040, 600, 2, 90)
    webp[0].save(os.path.join(ASSETS, "splash.webp"), save_all=True, append_images=webp[1:], duration=1000 // 30, loop=0, quality=80, method=6)
    for name in ("splash.gif", "splash.webp"):
        print(name, os.path.getsize(os.path.join(ASSETS, name)) // 1024, "KB")


if __name__ == "__main__":
    main()
