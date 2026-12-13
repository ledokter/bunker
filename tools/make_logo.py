"""Writes BUNKER's logo files from the drawing crates/rf-app/assets/bunker-logo-source.png (the yellow emblem and the white
name on a dark background): the two colours are separated and traced to outlines with potrace, so every file is a vector.

  * assets/bunker.svg and assets/bunker-small.svg: the emblem alone in a square, with a dark outline so it reads on a light
    taskbar too (the small one has a thicker outline, for 16-24 px). tools/make_icon.py makes bunker.ico and bunker.png from them.
  * assets/bunker-wordmark.svg: the emblem and the name, the name in ink #f2f0ec (the app swaps it for a dark one on a light theme).

    python3 tools/make_logo.py      (needs Pillow, numpy and potrace on the PATH)
"""
import re
import subprocess
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ASSETS = Path(__file__).resolve().parent.parent / "crates" / "rf-app" / "assets"
SOURCE = ASSETS / "bunker-logo-source.png"
YELLOW, INK, OUTLINE = "#f4c854", "#f2f0ec", "#1d1d1d"


def trace(mask, work, name):
    """The mask's outlines: potrace's transform and its path data."""
    pbm = work / f"{name}.pbm"
    Image.fromarray(np.where(mask, 0, 255).astype("uint8")).save(pbm)
    svg = work / f"{name}.svg"
    subprocess.run(["potrace", "-s", "--flat", "-t", "8", "-a", "1.0", "-O", "0.4", str(pbm), "-o", str(svg)], check=True)
    text = svg.read_text(encoding="utf-8")
    transform = re.search(r'<g transform="([^"]+)"', text).group(1)
    return transform, " ".join(re.findall(r'\bd="([^"]+)"', text))


def filled(mask, gap=31):
    """The mask's whole silhouette: the dark grooves between its blocks (up to `gap` px wide) closed, then its holes filled
    (whatever the outside cannot reach from a corner)."""
    pic = Image.fromarray(np.where(mask, 255, 0).astype("uint8")).filter(ImageFilter.MaxFilter(gap))
    pic = pic.copy()
    ImageDraw.floodfill(pic, (0, 0), 128)
    pic = Image.fromarray(np.where(np.asarray(pic) != 128, 255, 0).astype("uint8")).filter(ImageFilter.MinFilter(gap))
    return np.asarray(pic) == 255


def bounds(mask):
    ys, xs = np.where(mask)
    return xs.min(), ys.min(), xs.max() + 1, ys.max() + 1


def main():
    px = np.asarray(Image.open(SOURCE).convert("RGB")).astype(int)
    r, g, b = px[..., 0], px[..., 1], px[..., 2]
    yellow = (r > 150) & (g > 110) & (b < 150) & (r - b > 60)
    white = (r > 170) & (g > 170) & (b > 170) & (abs(r - b) < 30)
    with tempfile.TemporaryDirectory() as work:
        work = Path(work)
        (ty, dy), (tw, dw) = trace(yellow, work, "yellow"), trace(white, work, "white")
        # the emblem's opening (the slit in the middle) stays dark on a light background, as in the drawing
        th, dh = trace(filled(yellow), work, "whole")
    head = "<!-- BUNKER logo, traced from assets/bunker-logo-source.png by tools/make_logo.py. -->\n"
    emblem = lambda stroke: (
        f'<g transform="{th}"><path d="{dh}" fill="{OUTLINE}" stroke="{OUTLINE}" stroke-width="{stroke}" stroke-linejoin="round"/></g>'
        f'<g transform="{ty}"><path d="{dy}" fill="{YELLOW}"/></g>'
    )
    # the emblem in a square, its outline included, centred
    x0, y0, x1, y1 = bounds(yellow)
    for name, outline in (("bunker.svg", 28), ("bunker-small.svg", 60)):
        side = max(x1 - x0, y1 - y0) + outline * 1.2
        vx, vy = (x0 + x1 - side) / 2, (y0 + y1 - side) / 2
        # (potrace's stroke width is in its own units, ten to a pixel)
        (ASSETS / name).write_text(
            head + f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{vx:.1f} {vy:.1f} {side:.1f} {side:.1f}">\n'
            + emblem(outline * 10) + "\n</svg>\n", encoding="utf-8", newline="\n")
    # the wordmark: everything, with a margin of the outline
    wx0, wy0, wx1, wy1 = bounds(yellow | white)
    m = 16
    (ASSETS / "bunker-wordmark.svg").write_text(
        head + f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{wx0 - m} {wy0 - m} {wx1 - wx0 + 2 * m} {wy1 - wy0 + 2 * m}">\n'
        + emblem(16 * 10) + f'\n<g transform="{tw}"><path d="{dw}" fill="{INK}"/></g>\n</svg>\n', encoding="utf-8", newline="\n")
    print("wrote bunker.svg, bunker-small.svg, bunker-wordmark.svg")


if __name__ == "__main__":
    main()
