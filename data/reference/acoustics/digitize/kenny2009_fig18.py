"""Reads Kenny et al. 2009 (NTRS 20090023641) fig. 18, far-field OASPL at
50 s (FVM-2 and FSM-15), from the page image, and prints the rows of
../kenny2009_fig18_oaspl.csv. numpy + Pillow. Duet, D-49 review 1.

Render the page first (PDF page 16, printed p. 11):
    pdftoppm -r 200 -f 16 -l 16 -png 20090023641.pdf k16
    python3 kenny2009_fig18.py k16-16.png

Calibration (all in pixels of the 200 dpi page, crop origin (880, 180)):
 - polar origin = crossing of the 0 deg (vertical) and 90 deg (horizontal)
   axis lines: (144.5, 478.5) in the crop;
 - the plot has 7 equally spaced rings, measured on the 90 deg line at
   r = 55, 111.5, 166, 223, 277.5, 334, 389 px (55.6 px per ring);
 - reading A (used): the outer ring is 145 dB and each ring is 5 dB, so the
   centre is 110 dB (eight printed labels 110 ... 145 for the centre and
   seven rings, as in a radar chart whose axis starts at 110);
 - reading B (reported only): the printed labels themselves sit 48 px apart
   (145 at r = 384.5, 110 at r = 47.5), i.e. 105.07 dB + r / 9.63 px/dB.
   The labels and the rings do not line up, so the axis is ambiguous; A and
   B agree within 0.3 dB above 140 dB and differ by up to 3 dB at 120 dB.
 - angle from the 0 deg (plume) direction, clockwise, as printed.
Data squares: pixels whose 9 x 9 neighbourhood is all darker than 90/255,
grouped; centroid = square centre. Reading uncertainty of a centre about
+-2 px = +-0.2 dB, +-0.4 deg at the outer ring.
"""
import math, sys
import numpy as np
from PIL import Image

CROP = (880, 180, 1500, 1100)
ORIGIN = (144.5, 478.5)
RING_PX = 389.0 / 7.0

im = np.array(Image.open(sys.argv[1]).convert('L').crop(CROP)).astype(int)
d = im < 90
k = 4
H, W = d.shape
cells = []
for y in range(k, H - k):
    for x in range(k, W - k):
        if d[y - k:y + k + 1, x - k:x + k + 1].all():
            for c in cells:
                if abs(c[0] - y) < 15 and abs(c[1] - x) < 15:
                    c[2].append((y, x)); break
            else:
                cells.append([y, x, [(y, x)]])
rows = []
for c in cells:
    a = np.array(c[2]); x, y = a[:, 1].mean(), a[:, 0].mean()
    dx, dy = x - ORIGIN[0], ORIGIN[1] - y
    r = math.hypot(dx, dy)
    rows.append((math.degrees(math.atan2(dx, dy)), x, y, 110 + 5 * r / RING_PX, 105.07 + r / 9.63))
print('angle_deg,x_px,y_px,oaspl_db,oaspl_labels_db')
for th, x, y, a, b in sorted(rows):
    print(f'{th:.1f},{x:.1f},{y:.1f},{a:.1f},{b:.1f}')
