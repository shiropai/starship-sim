"""Read circle-marker points from a scanned NASA chart (raster pages).

Usage: python3 -I marker_digitize.py PAGE.png CONFIG.json FIGURE_KEY
PAGE.png is the page rendered with `pdftoppm -r 300 -f P -l P -png FILE.pdf`.
CONFIG.json holds, per figure: the box to search for grid lines, the grid
lines used for calibration (approximate pixel -> printed axis value) and one
search window per marker.

Method (D-12 family, adapted to markers instead of curves):
 1. Grid lines: inside the box, rows (columns) whose dark-pixel count
    (grey < 120) exceeds `line_frac` of the box width (height) are line
    pixels; adjacent ones (gap <= 2 px) form a line, its centre is their mean.
    Each calibration entry snaps to the nearest detected line within 6 px;
    an entry with no line that close stops the script.
 2. Calibration: least-squares straight line value = a + b * pixel through
    the snapped lines of each axis; the RMS residual is reported.
 3. Markers: in each window, every centre (1 px grid) and radius in
    [r_min, r_max] gets score = fraction of 90 ring points that are dark
    after a 3x3 dilation, minus the dark fraction of a ring 5 px further out
    (solid lines and fills score low). The best centre is the marker; the
    spread of centres scoring within 0.03 of the best is its locating error.
 4. Uncertainty (value units) per axis = (spread / 2 + 1 px) * |b| + RMS
    residual of that axis.
Prints JSON."""
import sys, json
import numpy as np
from PIL import Image

page, cfg_path, key = sys.argv[1], sys.argv[2], sys.argv[3]
cfg = json.load(open(cfg_path))[key]
img = np.asarray(Image.open(page).convert('L')) < 120

def centres(profile, limit):
    idx = np.nonzero(profile > limit)[0]
    if len(idx) == 0:
        return []
    out, cur = [], [idx[0]]
    for i in idx[1:]:
        if i - cur[-1] <= 2:
            cur.append(i)
        else:
            out.append(cur); cur = [i]
    out.append(cur)
    return [float(np.mean(c)) for c in out]

x0, y0, x1, y1 = cfg['box']
sub = img[y0:y1, x0:x1]
f = cfg['line_frac']
vlines = [c + x0 for c in centres(sub.sum(0), f * sub.shape[0])]
hlines = [c + y0 for c in centres(sub.sum(1), f * sub.shape[1])]

def calibrate(entries, found):
    px, val = [], []
    for approx, v in entries:
        near = min(found, key=lambda c: abs(c - approx))
        if abs(near - approx) > 6:
            sys.exit(f'no grid line within 6 px of {approx} (found {near:.1f})')
        px.append(near); val.append(v)
    px, val = np.array(px), np.array(val, dtype=float)
    b, a = np.polyfit(px, val, 1)
    rms = float(np.sqrt(np.mean((a + b * px - val) ** 2)))
    return float(a), float(b), rms, [[round(p, 1), v] for p, v in zip(px.tolist(), val.tolist())]

ax, bx, rx, xs = calibrate(cfg['x_lines'], vlines)
ay, by, ry, ys = calibrate(cfg['y_lines'], hlines)

dil = np.zeros_like(img)
for dy in (-1, 0, 1):
    for dx in (-1, 0, 1):
        dil |= np.roll(np.roll(img, dy, 0), dx, 1)
ang = np.linspace(0, 2 * np.pi, 90, endpoint=False)
r_min, r_max = cfg['radius']
points = []
for name, (wx0, wy0, wx1, wy1) in cfg['markers']:
    scores = []
    for r in range(r_min, r_max + 1):
        for cy in range(wy0, wy1):
            for cx in range(wx0, wx1):
                on = dil[np.round(cy + r * np.sin(ang)).astype(int), np.round(cx + r * np.cos(ang)).astype(int)].mean()
                off = img[np.round(cy + (r + 5) * np.sin(ang)).astype(int), np.round(cx + (r + 5) * np.cos(ang)).astype(int)].mean()
                scores.append((float(on - off), cx, cy, r))
    scores.sort(reverse=True)
    s, cx, cy, r = scores[0]
    near = [q for q in scores if q[0] >= s - 0.03]
    sx = max(q[1] for q in near) - min(q[1] for q in near)
    sy = max(q[2] for q in near) - min(q[2] for q in near)
    points.append({
        'marker': name, 'px': [cx, cy], 'radius_px': r, 'score': round(s, 2),
        'x': round(ax + bx * cx, 2), 'y': round(ay + by * cy, 3),
        'ux': round((sx / 2 + 1) * abs(bx) + rx, 2), 'uy': round((sy / 2 + 1) * abs(by) + ry, 3),
    })
print(json.dumps({'figure': key, 'x_cal': {'a': ax, 'b': bx, 'rms': rx, 'lines': xs},
                  'y_cal': {'a': ay, 'b': by, 'rms': ry, 'lines': ys}, 'points': points}, indent=1))
