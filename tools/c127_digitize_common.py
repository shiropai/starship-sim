"""Shared helpers for the C127 TR R-6 supersonic-nozzle digitizing scripts (D-89).

Source (NASA, downloaded from NTRS; pinned below):
  trr6  Eugene S. Love, Carl E. Grigsby, Louise P. Lee, Mildred J. Woodling,
        "Experimental and Theoretical Studies of Axisymmetric Free Jets",
        NASA Technical Report R-6, Langley Research Center, 1959, NTRS 19980228067.
The scripts never download a PDF; they take its path, check it against the
pinned SHA-256 and size, and take the page's own scanned image out of the PDF
with pdfimages (poppler), so no resampling happens. The scans are bilevel,
300 dpi. Only numpy is needed (tools/requirements.txt).

Method (in the line of D-12, D-45, D-46 and D-47, adapted to a printed grid):
  grid     - every printed grid line is located on its own: in the bands
             between the crossing lines, the centre of the dark run within
             +-6 px of its nominal place is sampled every 4 px, and a straight
             line is fitted (samples more than 2 px off are dropped once and the
             line refitted, to remove marker and curve strokes). Each crossing
             of a vertical and a horizontal line is a calibration point; an
             affine map (pixel -> data, scan rotation and shear included) is
             fitted to all crossings by least squares and its largest residual
             is reported per axis.
  markers  - the kind of each marker (hence its nozzle angle) is read by eye
             from enlarged crops and seeded by hand; template scores do not
             separate the kinds reliably on this scan. The centre is then moved
             within +-6 px to where the legend's own symbol (its dark outline)
             covers the most dark pixels (fit A, the value), and separately to
             where that score minus half the dark fraction inside the outline is
             highest (fit B); |A - B| measures how much overlap moves it.
  curve    - the faired theta_N = 0 deg curve is followed from hand-placed start
             points (trace_curve); samples are not taken at grid crossings, on
             grid lines running alongside the curve, inside marker discs or in
             the stacked-symbol boxes.
  uncertainty, per axis: calibration max residual + 2 px / (px per unit),
  2 px = half a printed stroke (1.5 px) + the 0.5 px search step; for a marker
  max(2 px, |A - B| px) in place of the 2 px. A bound on
  reading the figure, not a standard deviation, and not the report's
  measurement error, which it gives only in words.

Run with python -I. Output is JSON on stdout.
"""
import hashlib
import os
import subprocess
import sys
import tempfile

import numpy as np

PDF = dict(
    key='trr6',
    url='https://ntrs.nasa.gov/api/citations/19980228067/downloads/19980228067.pdf',
    sha256='90ff299747ab1d6bc88367961fc08790b02861127002b2a299bf51683db1da7e', bytes=13233862)
STROKE_PX = 2.0
SEARCH_PX = 6
GRID_WIN = 6


def check_pdf(pdf_path):
    data = open(pdf_path, 'rb').read()
    digest = hashlib.sha256(data).hexdigest()
    if digest != PDF['sha256']:
        sys.exit(f'{pdf_path} does not match the pinned TR R-6 file: sha256 {digest}')
    return len(data)


def read_pbm(path):
    """Binary PBM (P4) -> bool array, True = dark."""
    raw = open(path, 'rb').read()
    parts, pos = [], 0
    while len(parts) < 3:
        while raw[pos:pos + 1].isspace():
            pos += 1
        if raw[pos:pos + 1] == b'#':
            while raw[pos:pos + 1] != b'\n':
                pos += 1
            continue
        start = pos
        while not raw[pos:pos + 1].isspace():
            pos += 1
        parts.append(raw[start:pos])
    if parts[0] != b'P4':
        sys.exit(f'{path}: not a binary PBM')
    w, h = int(parts[1]), int(parts[2])
    pos += 1
    rowbytes = (w + 7) // 8
    bits = np.unpackbits(np.frombuffer(raw[pos:pos + rowbytes * h], np.uint8).reshape(h, rowbytes), axis=1)
    return bits[:, :w].astype(bool)


def load_page(pdf_path, pdf_page, rotate_cw=False):
    """The page's only scanned image, as a bool array (True = dark). rotate_cw turns
    it 90 deg clockwise (Fig. 8(c) is printed sideways)."""
    check_pdf(pdf_path)
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(['pdfimages', '-f', str(pdf_page), '-l', str(pdf_page), pdf_path, os.path.join(tmp, 'p')], check=True)
        names = sorted(n for n in os.listdir(tmp) if n.endswith('.pbm'))
        if len(names) != 1:
            sys.exit(f'PDF page {pdf_page}: expected one bilevel image, found {names}')
        a = read_pbm(os.path.join(tmp, names[0]))
    return np.rot90(a, -1).copy() if rotate_cw else a


# ---- grid ---------------------------------------------------------------------------------
def _line_samples(a, nominal, crossing, vertical):
    """Centre of the dark run near `nominal`, every 4 px along the line, in the bands
    between the crossing lines. Returns [(along, across)]."""
    out = []
    idx = np.arange(-GRID_WIN, GRID_WIN + 1)
    c = int(round(nominal))
    for j in range(len(crossing) - 1):
        lo, hi = int(crossing[j]) + 8, int(crossing[j + 1]) - 8
        for s in range(lo, hi, 4):
            seg = a[s, c - GRID_WIN:c + GRID_WIN + 1] if vertical else a[c - GRID_WIN:c + GRID_WIN + 1, s]
            n = int(seg.sum())
            if n == 0 or n > 7:
                continue
            out.append((float(s), c + float((idx * seg).sum()) / n))
    return out


def fit_line(samples):
    """across = p0 + p1 * along, with one robust pass (drop > 2 px). Returns (p0, p1, max_abs_resid, n)."""
    s = np.array(samples)
    A = np.c_[np.ones(len(s)), s[:, 0]]
    k, *_ = np.linalg.lstsq(A, s[:, 1], rcond=None)
    ok = np.abs(s[:, 1] - A @ k) < 2.0
    k, *_ = np.linalg.lstsq(A[ok], s[ok, 1], rcond=None)
    r = s[ok, 1] - A[ok] @ k
    return float(k[0]), float(k[1]), float(np.abs(r).max()), int(ok.sum())


def calibrate(a, cols, xvals, rows, yvals):
    """Fit every grid line, intersect, fit the affine map. cols/rows: nominal positions of
    the vertical/horizontal lines carrying the values xvals/yvals."""
    vlines = [fit_line(_line_samples(a, c, rows, True)) for c in cols]
    hlines = [fit_line(_line_samples(a, r, cols, False)) for r in rows]
    points = []
    for (a0, a1, _, _), x in zip(vlines, xvals):        # col = a0 + a1 * row
        for (b0, b1, _, _), y in zip(hlines, yvals):    # row = b0 + b1 * col
            row = (b0 + b1 * a0) / (1 - a1 * b1)
            col = a0 + a1 * row
            points.append([round(col, 2), round(row, 2), x, y])
    aff = fit_affine(points)
    aff['line_fit_max_px'] = [max(v[2] for v in vlines), max(h[2] for h in hlines)]
    aff['line_samples'] = [sum(v[3] for v in vlines), sum(h[3] for h in hlines)]
    aff['points'] = points
    return aff


def fit_affine(points):
    """points [col, row, x, y] -> coef (3 x 2) with data = [col, row, 1] @ coef;
    max abs residual and px per unit along each data axis."""
    P = np.array(points, float)
    A = np.c_[P[:, 0], P[:, 1], np.ones(len(P))]
    coef, *_ = np.linalg.lstsq(A, P[:, 2:4], rcond=None)
    resid = np.abs(A @ coef - P[:, 2:4]).max(axis=0)
    inv = np.linalg.inv(coef[:2, :])
    scale = np.hypot(inv[:, 0], inv[:, 1])
    return {'coef': coef, 'resid': [float(resid[0]), float(resid[1])], 'scale': [float(scale[0]), float(scale[1])]}


def to_data(aff, col, row):
    v = np.array([col, row, 1.0]) @ aff['coef']
    return float(v[0]), float(v[1])


def uncertainty(aff):
    return [aff['resid'][k] + STROKE_PX / aff['scale'][k] for k in (0, 1)]


# ---- markers ------------------------------------------------------------------------------
def legend_template(a, box):
    """box [y0, y1, x0, x1] around a legend symbol -> (outline mask, inside mask)."""
    y0, y1, x0, x1 = box
    sub = a[y0 - 3:y1 + 4, x0 - 3:x1 + 4].copy()
    H, W = sub.shape
    outside = np.zeros_like(sub)
    stack = [(0, 0)]
    outside[0, 0] = True
    while stack:
        y, x = stack.pop()
        for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            yy, xx = y + dy, x + dx
            if 0 <= yy < H and 0 <= xx < W and not sub[yy, xx] and not outside[yy, xx]:
                outside[yy, xx] = True
                stack.append((yy, xx))
    return sub, ~outside & ~sub


def _score(a, tmpl, cx, cy):
    ol, ins = tmpl
    h, w = ol.shape
    y0, x0 = int(round(cy - (h - 1) / 2)), int(round(cx - (w - 1) / 2))
    sub = a[y0:y0 + h, x0:x0 + w]
    if sub.shape != ol.shape:
        return 0.0, 1.0
    return float(sub[ol].mean()), float(sub[ins].mean()) if ins.any() else 0.0


def fit_marker(a, tmpl, x0, y0, win=SEARCH_PX):
    """Two centre estimates within +-win px of the seed. A: the centre where the legend
    symbol's outline covers the most dark pixels. B: the same score minus half the dark
    fraction inside the outline (grid lines, the curve or another marker inside pull A
    and B apart). Returns (A score, A col, A row, inside dark at A, B col, B row)."""
    best_a = (-1.0, x0, y0, 0.0)
    best_b = (-9.0, x0, y0)
    for dx in range(-win, win + 1):
        for dy in range(-win, win + 1):
            s, f = _score(a, tmpl, x0 + dx, y0 + dy)
            if s > best_a[0]:
                best_a = (s, x0 + dx, y0 + dy, f)
            if s - 0.5 * f > best_b[0]:
                best_b = (s - 0.5 * f, x0 + dx, y0 + dy)
    return best_a + best_b[1:]


def marker_uncertainty(aff, a_px, b_px):
    """Per data axis: calibration max residual + max(2 px, |A - B| along that axis) / (px per unit).
    The |A - B| term is taken along the image axis nearer the data axis (the scan is tilted
    by less than 1 deg)."""
    return [aff['resid'][k] + max(STROKE_PX, abs(a_px[k] - b_px[k])) / aff['scale'][k] for k in (0, 1)]


# ---- curve --------------------------------------------------------------------------------
def _runs(v):
    runs, cur = [], []
    for i, x in enumerate(v):
        if x:
            cur.append(i)
        elif cur:
            runs.append(cur)
            cur = []
    if cur:
        runs.append(cur)
    return runs


def trace_curve(a, start, direction, grid_cols, grid_rows, discs, stop, step=2, win=7, maxmiss=40, maxn=6000):
    """Follow a thin dark curve from `start` along `direction` (col, row). Steps along the
    image axis the curve is closer to; the position across is predicted by a straight line
    through the last 10 points and moved to the centre of the nearest dark run (at most
    8 px thick) within 3 px of the prediction. No sample within 3 px of a crossing grid
    line, on a run within 3.5 px of a grid line alongside, or inside a disc (col, row,
    radius) before or after the move. stop(col, row), or more than maxmiss steps in a row without a sample, ends the trace. Returns [(col, row)] of the samples."""
    gc, gr = np.array(grid_cols), np.array(grid_rows)
    p = np.array(start, float)
    t = np.array(direction, float)
    t /= np.hypot(*t)
    hist, out, miss = [tuple(p)], [], 0
    for _ in range(maxn):
        horiz = abs(t[0]) >= abs(t[1])
        h = np.array(hist[-10:])
        if horiz:
            col = p[0] + step * np.sign(t[0])
            row = np.polyval(np.polyfit(h[:, 0], h[:, 1], 1), col) if len(hist) >= 3 else p[1] + step * t[1] / abs(t[0])
        else:
            row = p[1] + step * np.sign(t[1])
            col = np.polyval(np.polyfit(h[:, 1], h[:, 0], 1), row) if len(hist) >= 3 else p[0] + step * t[0] / abs(t[1])
        q = np.array([col, row])
        if stop(*q):
            break
        ok = False
        if not any(np.hypot(q[0] - d[0], q[1] - d[1]) < d[2] for d in discs):
            if horiz:
                c = int(round(q[0]))
                lo = int(round(q[1])) - win
                cross, prof, par = np.abs(gc - c).min() < 3, a[lo:lo + 2 * win + 1, c], gr
            else:
                r = int(round(q[1]))
                lo = int(round(q[0])) - win
                cross, prof, par = np.abs(gr - r).min() < 3, a[r, lo:lo + 2 * win + 1], gc
            if not cross:
                cands = [lo + float(np.mean(rr)) for rr in _runs(prof) if len(rr) <= 8 and rr[0] > 0 and rr[-1] < 2 * win]
                cands = [z for z in cands if np.abs(par - z).min() >= 3.5]
                pred = q[1] if horiz else q[0]
                if cands:
                    z = min(cands, key=lambda v: abs(v - pred))
                    if abs(z - pred) <= 3.0:
                        q = np.array([q[0], z]) if horiz else np.array([z, q[1]])
                        ok = not any(np.hypot(q[0] - d[0], q[1] - d[1]) < d[2] for d in discs)
        if ok:
            out.append((round(float(q[0]), 2), round(float(q[1]), 2)))
            hist.append(tuple(q))
            miss = 0
            if len(hist) >= 4:
                d = np.array(hist[-1]) - np.array(hist[-6:][0])
                if np.hypot(*d) > 0:
                    t = d / np.hypot(*d)
        else:
            miss += 1
            if miss > maxmiss:
                break
        p = q
    return out
