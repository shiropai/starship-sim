"""Set G3 (ARL-TR-2318 fig. 16): fins 2 (bottom, windward) and 4 (top, leeward), to widen only (ruling 80). Usage: g3_top_bottom.py crop.png out.json;
the crop, the axes and the turn of the paper are those of g3_read.py. The connecting line shows that a marker stands for the middle of its height.
First reading: the triangle that covers most ink; second: its tip. At 12 deg both markers lie under a solid one: the lines on both sides instead."""
import json
import sys

import numpy as np
from PIL import Image

INK = (np.asarray(Image.open(sys.argv[1]).convert('L')) < 128).astype(float)
Y = [(150, .8), (249.5, .7), (348.5, .6), (445.5, .5), (541.5, .4), (639.5, .3), (737.5, .2), (834.5, .1), (930.5, 0), (1026.5, -.1), (1122.5, -.2)]
X = [(512.5, -5), (895.5, 5), (1088.5, 10), (1281.5, 15), (1474.5, 20), (1668, 25)]
PY, PX = np.polyfit(*zip(*Y), 1), np.polyfit(*zip(*X), 1)
TURN = (927 - 931) / (1668 - 513)
HALF, WIDE = 10.2, 9.9           # px, middle of the outline: half its height and half its width
STARTS = {'fin2': [(551, 990), (628, 964), (783, 899), (859, 862), (1012, 785), (1167, 712), (1322, 636), (1477, 556), (1632, 472)],
          'fin4': [(551, 992), (628, 954), (783, 890), (859, 869), (1012, 877), (1167, 952), (1322, 1035), (1477, 1061), (1632, 1018)]}
COVERED = 1167


def value(x, y):
    return float(np.polyval(PX, x)), float(np.polyval(PY, y - TURN * (x - 520)))


def ink(x, y):
    i, j = np.floor(x).astype(int), np.floor(y).astype(int)
    u, v = x - i, y - j
    return INK[j, i] * (1 - u) * (1 - v) + INK[j, i + 1] * u * (1 - v) + INK[j + 1, i] * (1 - u) * v + INK[j + 1, i + 1] * u * v


def triangle(x, y, up):
    s = np.linspace(0, 1, 40)
    corners = [(x, y - up * HALF), (x + WIDE, y + up * HALF), (x - WIDE, y + up * HALF)]
    sides = [(a, b) for a, b in zip(corners, corners[1:] + corners[:1])]
    return ink(np.concatenate([a[0] + (b[0] - a[0]) * s for a, b in sides]), np.concatenate([a[1] + (b[1] - a[1]) * s for a, b in sides])).mean()


def from_lines(x, y):
    """The height at x of the line on the left and on the right of a covered marker."""
    found = []
    for columns in (range(x - 32, x - 14), range(x + 14, x + 32)):
        rows = [np.flatnonzero(INK[y - 18:y + 19, c]) for c in columns]
        at = [(c, y - 18 + r.mean()) for c, r in zip(columns, rows) if len(r) and np.ptp(r) <= 4]
        found.append(float(np.polyval(np.polyfit(*zip(*at), 1), x)))
    return found


def read(fin, x, y):
    if x == COVERED:
        a, b = from_lines(x, y)
        return x, a, b, None
    up = 1 if fin == 'fin2' else -1
    score, cx, cy = max((triangle(p, q, up), p, q) for p in np.arange(x - 4, x + 4.1, .5) for q in np.arange(y - 6, y + 6.1, .5))
    column = INK[:, int(round(cx)) - 1:int(round(cx)) + 2].max(1)
    k = int(cy - up * (HALF + 4))
    while not column[k]:
        k += up
    return cx, cy, k + up * (HALF + 1.0), score


if __name__ == '__main__':
    out = {}
    for fin, starts in STARTS.items():
        out[fin] = []
        for x, y in starts:
            cx, first, second, score = read(fin, x, y)
            alpha, a = value(cx, first)
            b = value(cx, second)[1]
            out[fin].append((round(alpha, 2), round(a, 4), round(b, 4)))
            print(fin, 'lines' if score is None else f'score {score:.2f}', cx, first, second, *out[fin][-1])
    apart = np.array([p[1] - p[2] for v in out.values() for p in v])
    print(f'mean difference {apart.mean():.4f}, rms / sqrt 2 {np.sqrt((apart ** 2).mean() / 2):.4f}, half a marker {HALF * abs(PY[0]):.4f}')
    json.dump(out, open(sys.argv[2], 'w'))
