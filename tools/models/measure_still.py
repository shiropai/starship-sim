"""C64: pixel measurements on a decoded video still (grey, raw bytes from
`ffmpeg -i still.png -f rawvideo -pix_fmt gray still.gray`).

Usage: python -I tools/models/measure_still.py still.gray WIDTH HEIGHT
Prints the booster width in pixels (median over rows 380-475, edge where the
grey level differs from the sky/sea background by more than 25), the truss
edges at row 450, the booster top in column 296, the tower top in column 170
and the upper arm tip in row 322 (coordinates of the crop listed in
data/models/dimensions.yaml).
"""
import sys

import numpy as np

path, w, h = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
a = np.fromfile(path, dtype=np.uint8).reshape(h, w).astype(float)
widths = []
for y in range(380, 480, 5):
    r = a[y]
    bg = np.median(r[330:360])
    idx = np.where(np.abs(r[250:340] - bg) > 25)[0]
    widths.append(idx[-1] - idx[0] + 1)
print("booster width px", np.median(widths), "spread", np.std(widths))
r = a[450]
idx = np.where(np.abs(r[100:260] - np.median(r[20:100])) > 30)[0]
print("truss edges row 450", 100 + idx[0], 100 + idx[-1])
c = a[250:400, 296]
print("booster top", 250 + np.where(np.abs(c - np.median(a[250:280, 296])) > 30)[0][0])
c = a[150:300, 170]
print("tower top", 150 + np.where(np.abs(c - a[150, 170]) > 30)[0][0])
r = a[322]
idx = np.where(np.abs(r[300:500] - np.median(r[420:500])) > 30)[0]
print("arm tip", 300 + idx[-1])
