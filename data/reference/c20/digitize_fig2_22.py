"""Digitize NASA SP-106 Figure 2.22 (report p. 47, PDF p. 54): the filled markers.

Input: PDF page 54 of NTRS 19670006555 rendered at 600 dpi
(pdftoppm -f 54 -l 54 -r 600 -png 19670006555.pdf page), path as argv[1].
Method: grid lines located as pixel rows/columns with long dark runs; markers
are the dark regions that survive an erosion by a 17x17 square (lines are
about 6 px wide at 600 dpi, markers about 40 px); marker centre = centroid of
the eroded region. Regions under 100 px (the curve where it meets the axis)
are not markers (printed, but left out of sp106_fig2_22.yaml). Prints grid positions and marker centres in page pixels;
sp106_fig2_22.yaml converts them by piecewise-linear interpolation between
the grid lines (x: 0 to 1.8 every 0.2; y: 1.00, 1.25, 1.50)."""
import sys, json
import numpy as np
from PIL import Image

im = np.array(Image.open(sys.argv[1]).convert('L'))
H, W = im.shape
X0, Y0, X1, Y1 = int(W * 0.60), int(H * 0.07), int(W * 0.97), int(H * 0.20)
sub = im[Y0:Y1, X0:X1] < 128

def runs(profile, thresh):
    idx = [i for i, c in enumerate(profile) if c > thresh]
    groups, cur = [], [idx[0]]
    for i in idx[1:]:
        if i - cur[-1] <= 2: cur.append(i)
        else: groups.append(cur); cur = [i]
    groups.append(cur)
    return [sum(g) / len(g) for g in groups]

# Grid: vertical lines (x), horizontal lines (y), absolute pixel coordinates.
vx = [x + X0 for x in runs(sub.sum(0), 380)]
hy = [y + Y0 for y in runs(sub.sum(1), 1000)]
k = 17
s = np.pad(sub.astype(np.int32), ((1, 0), (1, 0))).cumsum(0).cumsum(1)
win = s[k:, k:] - s[:-k, k:] - s[k:, :-k] + s[:-k, :-k]
thick = np.zeros_like(sub)
thick[k // 2: k // 2 + win.shape[0], k // 2: k // 2 + win.shape[1]] = win == k * k
seen = np.zeros_like(thick)
blobs = []
for y, x in zip(*np.nonzero(thick)):
    if seen[y, x]: continue
    stack, pts = [(y, x)], []
    seen[y, x] = True
    while stack:
        a, b = stack.pop(); pts.append((a, b))
        for da, db in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            c, d = a + da, b + db
            if 0 <= c < thick.shape[0] and 0 <= d < thick.shape[1] and thick[c, d] and not seen[c, d]:
                seen[c, d] = True; stack.append((c, d))
    p = np.array(pts)
    blobs.append((p[:, 1].mean() + X0, p[:, 0].mean() + Y0, len(pts)))
print(json.dumps({'vx': vx, 'hy': hy, 'blobs': sorted(blobs)}, indent=0))
