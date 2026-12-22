"""Digitize the markers of Blanchard, Larman & Moats (1994) Fig. 11 (D-12).

Usage: python -I fig11_digitize.py fig11.png fig11_seeds.json [dark|contrast]
Input: page 6 of NTRS 19960023958 rendered at 600 dpi (pdftoppm -r 600) and
cropped to the figure. Axes: decade ticks on the x axis and the 0..25 ticks on
the y axis, found by dark-pixel profiles; an affine map (rotation of the scan
included) is fitted to the 13 ticks by least squares. Marker centres: an outline
template (circle or square) is matched around a hand-placed starting point;
the score is the count of dark pixels on the outline. Prints JSON.
"""
import json, sys
import numpy as np
from PIL import Image

im = np.array(Image.open(sys.argv[1]).convert('L')) < 128
H, W = im.shape

# --- axes (fig11_axes.py) ---------------------------------------------------
sys.path.insert(0, __import__('os').path.dirname(__file__))
from fig11_axes import calibrate
coef, res = calibrate(im)
to_data = lambda c, r: np.array([c, r, 1.0]) @ coef

# --- markers ----------------------------------------------------------------
def outline(kind, s):
    pts = []
    if kind == 'circle':
        for t in np.linspace(0, 2 * np.pi, 120, endpoint=False):
            pts.append((s * np.cos(t), s * np.sin(t)))
    else:
        for u in np.linspace(-s, s, 40):
            pts += [(u, -s), (u, s), (-s, u), (s, u)]
    return np.array(pts)

def score(cx, cy, tpl):
    xs = np.round(cx + tpl[:, 0]).astype(int); ys = np.round(cy + tpl[:, 1]).astype(int)
    ok = (xs >= 0) & (xs < W) & (ys >= 0) & (ys < H)
    return im[ys[ok], xs[ok]].mean()

def fit(kind, x0, y0, sizes, win=8):
    # contrast score: dark on the outline minus dark just inside it, so the
    # thick model curve (dark on both rings) does not pull the centre
    best = (-1, None)
    for s in sizes:
        tpl, inner = outline(kind, s), outline(kind, s - 4)
        for dx in np.arange(-win, win + 0.5, 0.5):
            for dy in np.arange(-win, win + 0.5, 0.5):
                sc = score(x0 + dx, y0 + dy, tpl) - (score(x0 + dx, y0 + dy, inner) if MODE == 'contrast' else 0.0)
                if sc > best[0]: best = (sc, (x0 + dx, y0 + dy, s))
    return best

MODE = sys.argv[3] if len(sys.argv) > 3 else 'contrast'   # 'dark' = fit A, 'contrast' = fit B
seeds = json.load(open(sys.argv[2]))
out = {'calibration_residual': {'log10_kn_max_abs': float(np.abs(res[:, 0]).max()), 'cn_ca_max_abs': float(np.abs(res[:, 1]).max())},
       'px_per_decade': float(1 / np.hypot(coef[0, 0], coef[1, 0])), 'px_per_unit_y': float(1 / np.hypot(coef[0, 1], coef[1, 1])), 'markers': []}
for s in seeds:
    sc, (cx, cy, size) = fit(s['kind'], s['x'], s['y'], s['sizes'])
    lk, y = to_data(cx, cy)
    out['markers'].append({'id': s['id'], 'kind': s['kind'], 'px': [round(cx, 1), round(cy, 1)], 'half_size_px': size, 'outline_contrast': round(float(sc), 2), 'log10_kn': round(float(lk), 4), 'cn_over_ca': round(float(y), 3)})
print(json.dumps(out, indent=1))
