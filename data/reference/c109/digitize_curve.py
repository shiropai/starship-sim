"""Digitize one solid curve from a scanned NASA/AIAA plot (method of D-12/D-70).

Usage: python3 -I digitize_curve.py PAGE.png CONFIG.json
CONFIG (see transients.yaml, per figure): crop box of the plot frame in page
pixels (approximate), axis values at the frame edges, start point of the
curve (value units), sample times.
Steps:
 1. Frame: inside the approximate crop, the frame lines are the rows/columns
    whose dark-pixel count exceeds 45 % of the crop size; the centres of the
    outermost groups of such lines are the axis edges. Calibration is linear between frame edges.
 2. Tracking: in each pixel column the dark pixels form runs; from the start
    point, the run nearest the previous centre is kept (labels, arrows and
    tick marks are other runs). Columns within `edge_px` of the frame are
    skipped (tick marks).
 3. Sample at each time: two centre estimates over the columns within
    +-1 px: (a) mean row of the tracked run's pixels, (b) midpoint of the
    run's top and bottom. Value = mean of (a) and (b); uncertainty = half the
    run height + |a - b| + 1 px (calibration and quantization), in value units.
Prints JSON with frame edges in pixels and the samples."""
import sys, json
import numpy as np
from PIL import Image

img = np.array(Image.open(sys.argv[1]).convert('L')) < 128
cfg = json.load(open(sys.argv[2]))
x0, y0, x1, y1 = cfg['crop']
sub = img[y0:y1, x0:x1]

def lines(profile, frac, n):
    # Groups of adjacent lines above the threshold; a scanned frame line is
    # 2-4 px wide and slightly skewed, so its centre is the group's mean.
    idx = np.nonzero(profile > frac * n)[0]
    groups, cur = [], [idx[0]]
    for i in idx[1:]:
        if i - cur[-1] <= 2: cur.append(i)
        else: groups.append(cur); cur = [i]
    groups.append(cur)
    return float(np.mean(groups[0])), float(np.mean(groups[-1]))

L, R = lines(sub.sum(0), 0.45, sub.shape[0])
T, B = lines(sub.sum(1), 0.45, sub.shape[1])
L, R, T, B = L + x0, R + x0, T + y0, B + y0
(t0, t1), (v0, v1) = cfg['x_range'], cfg['y_range']
px = lambda t: L + (t - t0) / (t1 - t0) * (R - L)
tv = lambda c: t0 + (c - L) / (R - L) * (t1 - t0)
py = lambda v: B - (v - v0) / (v1 - v0) * (B - T)
vy = lambda r: v0 + (B - r) / (B - T) * (v1 - v0)
e = cfg['edge_px']

def runs(col):
    lo, hi = int(round(T)) + e, int(round(B)) - e
    rows = np.nonzero(img[lo:hi, col])[0] + lo
    if len(rows) == 0: return []
    out, cur = [], [rows[0]]
    for r in rows[1:]:
        if r - cur[-1] <= 2: cur.append(r)
        else: out.append(cur); cur = [r]
    out.append(cur)
    return out

track, prev = {}, py(cfg['start'][1])
for col in range(int(round(px(cfg['start'][0]))), int(round(px(cfg['end_t'])))):
    rs = runs(col)
    if not rs: continue
    # Runs touching the previous run (within max_jump) are merged: a steep
    # segment fills a long run in one column.
    best = min(rs, key=lambda r: min(abs(r[0] - prev), abs(r[-1] - prev)))
    if min(abs(best[0] - prev), abs(best[-1] - prev)) > cfg['max_jump_px']: continue
    track[col] = best
    prev = (best[0] + best[-1]) / 2

scale = (v1 - v0) / (B - T)
out = []
for t in cfg['times']:
    c = int(round(px(t)))
    pix = [r for k in (c - 1, c, c + 1) if k in track for r in track[k]]
    if not pix:
        out.append({'t': t, 'value': None}); continue
    a = float(np.mean(pix)); b = (min(pix) + max(pix)) / 2
    val = vy((a + b) / 2)
    unc = ((max(pix) - min(pix)) / 2 + abs(a - b) + 1) * scale
    out.append({'t': t, 'value': round(val, 1), 'unc': round(unc, 1)})
print(json.dumps({'frame_px': [L, T, R, B], 'value_per_px': scale, 'samples': out}, indent=1))
