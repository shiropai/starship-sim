#!/usr/bin/env python3
"""C133 (D-103): locate the separation-pressure cells of Ruf, McDaniels and
Brown (NASA MSFC, AIAA Joint Propulsion Conference 2010, NTRS 20100033270),
Appendix A, and crop them for reading.

The appendix tables are images in the PDF (no text layer), so the values in
data/reference/nozzle_separation_bell/ruf2010_psep.yaml were read by eye from
these crops. Each Psep is printed in red bold type (Ruf et al. p. 15: "The
values plotted in figure 16 are the red colored, bold text in Tables A1b and
A2b"; p. 23 for the PAR tables). This tool does not read digits: it
renders the pages, finds every red text cell, and writes

  - <out>/cells.json: page, centre (x, y) in 300 dpi pixels and size of every
    red cell, sorted top to bottom;
  - <out>/p<page>_<n>.png: each cell enlarged 3x, for reading.

The counts it prints are recorded in capture.md and checked against the
number of transcribed points per table.

Usage: python3 -I tools/c133_digitize_bell_tables.py <pdf> <out-dir>
Needs pdftoppm (poppler-utils), numpy and Pillow.
PDF: https://ntrs.nasa.gov/api/citations/20100033270/downloads/20100033270.pdf
SHA-256 cc1dfe5252b68b05632d4c4452cce918c86fbbc17aca4aac84b5571a11764f8c.
"""
import hashlib
import json
import os
import subprocess
import sys

import numpy as np
from PIL import Image

SHA256 = "cc1dfe5252b68b05632d4c4452cce918c86fbbc17aca4aac84b5571a11764f8c"
# PDF pages of Tables A1b (TIC 0 deg), A2b (TIC 180 deg), A3a/A3b (PAR 0 deg)
# and A4a/A4b (PAR 180 deg). On pages 46 and 47 only the lower half (the
# "b" table, normalized by Pamb) is used: y >= HALF.
PAGES = (43, 45, 46, 47)
HALF = 1440
DPI = 300
# Red type: R high, G and B low (the black text and grid are grey < 140).
RED_R, RED_GB = 150, 110


def red_cells(png, y_min):
    im = np.asarray(Image.open(png).convert("RGB")).astype(int)
    red = (im[..., 0] > RED_R) & (im[..., 1] < RED_GB) & (im[..., 2] < RED_GB)
    red[:y_min] = False
    # Merge the digits of one number: dilate 14 px along x, 3 px along y.
    grow = red.copy()
    for d in range(1, 15):
        grow[:, d:] |= red[:, :-d]
        grow[:, :-d] |= red[:, d:]
    g2 = grow.copy()
    for d in range(1, 4):
        g2[d:] |= grow[:-d]
        g2[:-d] |= grow[d:]
    seen = np.zeros_like(g2)
    cells = []
    H, W = g2.shape
    for y, x in zip(*np.nonzero(g2)):
        if seen[y, x]:
            continue
        stack, pts = [(y, x)], []
        seen[y, x] = True
        while stack:
            cy, cx = stack.pop()
            pts.append((cy, cx))
            for ny, nx in ((cy + 1, cx), (cy - 1, cx), (cy, cx + 1), (cy, cx - 1)):
                if 0 <= ny < H and 0 <= nx < W and g2[ny, nx] and not seen[ny, nx]:
                    seen[ny, nx] = True
                    stack.append((ny, nx))
        ys = [p[0] for p in pts]
        xs = [p[1] for p in pts]
        box = (min(xs), min(ys), max(xs), max(ys))
        # A printed number is about 70-110 px wide and 15-25 px high at 300 dpi
        # and has well over 100 red pixels; colour fringes of black type have
        # a few.
        n_red = int(red[box[1]:box[3] + 1, box[0]:box[2] + 1].sum())
        if box[2] - box[0] > 50 and 10 < box[3] - box[1] < 40 and n_red > 100:
            cells.append(tuple(int(v) for v in box))
    cells.sort(key=lambda b: (b[1], b[0]))
    return cells


def main(pdf, out):
    with open(pdf, "rb") as f:
        digest = hashlib.sha256(f.read()).hexdigest()
    if digest != SHA256:
        sys.exit(f"SHA-256 {digest} is not the file read for the transcription ({SHA256})")
    os.makedirs(out, exist_ok=True)
    found = []
    for page in PAGES:
        stem = os.path.join(out, f"page{page}")
        subprocess.run(["pdftoppm", "-f", str(page), "-l", str(page), "-r", str(DPI), "-png", "-singlefile", pdf, stem], check=True)
        png = stem + ".png"
        img = Image.open(png).convert("RGB")
        boxes = red_cells(png, HALF if page in (46, 47) else 0)
        for n, b in enumerate(boxes):
            crop = img.crop((b[0] - 8, b[1] - 6, b[2] + 8, b[3] + 6))
            crop.resize((crop.size[0] * 3, crop.size[1] * 3)).save(os.path.join(out, f"p{page}_{n:02d}.png"))
            found.append({"page": page, "n": n, "x": (b[0] + b[2]) / 2, "y": (b[1] + b[3]) / 2, "w": b[2] - b[0], "h": b[3] - b[1]})
        print(f"page {page}: {len(boxes)} red cells")
    with open(os.path.join(out, "cells.json"), "w") as f:
        json.dump(found, f, indent=1)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    main(sys.argv[1], sys.argv[2])
