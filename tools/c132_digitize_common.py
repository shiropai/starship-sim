"""Shared helpers for the C132 TPS validation digitizing scripts (D-47).

Source (NASA, downloaded from NTRS; pinned below):
  gong1987  L. Gong, W. L. Ko, R. D. Quinn, W. L. Richards, "Comparison of
            Flight-Measured and Calculated Temperatures on the Space Shuttle
            Orbiter", NASA TM-88278, NASA Ames Research Center, Dryden Flight
            Research Facility, November 1987, NTRS 19880002647.
The scripts never download a PDF; they take its path, check it against the
pinned SHA-256, render one page with pdftoppm (poppler) at 600 dpi in grey and
work on the pixels. Only numpy is needed (tools/requirements.txt).

Method (as D-12, data/reference/aero_analogs/blm1994_fig11.yaml, D-45 and D-46):
  axes     - the axis lines are fitted as straight lines; tick centres are found
             where a tick leaves its axis; each calibration point is a tick's
             centre line meeting its axis, plus the origin (the axes' crossing).
             An affine map (pixel -> data, scan rotation and shear included) is
             fitted by least squares; the largest residual is reported.
  markers  - open markers (circle, square, diamond) are found by template
             matching: score = dark fraction on the outline minus half the dark
             fraction inside and just outside it (find_markers). Peaks above a
             fixed score are kept, one per 18 px. Two centre estimates per
             marker (fit_marker): A, the outline alone that is darkest; B, the
             outline minus the inside and outside rings (the score above). The
             value is fit B.
  uncertainty, per axis: calibration max residual + max(2 px, |A - B|) / scale.
  It is a bound, not a standard deviation (both terms are maxima).

Run with python -I. Output is JSON on stdout.
"""
import hashlib
import json
import os
import subprocess
import sys
import tempfile

import numpy as np

PDFS = {
    'gong1987': dict(
        url='https://ntrs.nasa.gov/api/citations/19880002647/downloads/19880002647.pdf',
        sha256='87f194bc1e03c3434e465a425d0332a2d67a8a3cca80fe8cee0499fa4a4a9a50', bytes=2371833),
}
DPI = 600


def load_page(pdf_path, key, page):
    """Check the PDF against its pinned checksum and render one page (grey, 600 dpi)."""
    pin = PDFS[key]
    data = open(pdf_path, 'rb').read()
    digest = hashlib.sha256(data).hexdigest()
    if digest != pin['sha256'] or len(data) != pin['bytes']:
        sys.exit(f'{pdf_path} does not match the pinned {key} file: sha256 {digest}, {len(data)} bytes')
    with tempfile.TemporaryDirectory() as tmp:
        out = os.path.join(tmp, 'p')
        subprocess.run(['pdftoppm', '-r', str(DPI), '-f', str(page), '-l', str(page), '-gray', pdf_path, out], check=True)
        name = [n for n in os.listdir(tmp) if n.endswith('.pgm')][0]
        return read_pgm(os.path.join(tmp, name))


def read_pgm(path):
    raw = open(path, 'rb').read()
    fields, pos = [], 0
    while len(fields) < 4:
        while raw[pos:pos + 1].isspace():
            pos += 1
        if raw[pos:pos + 1] == b'#':
            pos = raw.index(b'\n', pos) + 1
            continue
        end = pos
        while not raw[end:end + 1].isspace():
            end += 1
        fields.append(raw[pos:end])
        pos = end
    pos += 1
    assert fields[0] == b'P5' and int(fields[3]) == 255
    w, h = int(fields[1]), int(fields[2])
    return np.frombuffer(raw, dtype=np.uint8, count=w * h, offset=pos).reshape(h, w)


def dark(grey, threshold=128):
    return grey < threshold


def run_centre(profile, lo, hi):
    """Centre of the dark run nearest the middle of profile[lo:hi] (indices in profile)."""
    seg = np.nonzero(profile[lo:hi])[0]
    if len(seg) == 0:
        return np.nan
    runs = np.split(seg, np.nonzero(np.diff(seg) > 1)[0] + 1)
    mid = (hi - lo) / 2
    best = min(runs, key=lambda r: abs((r[0] + r[-1]) / 2 - mid))
    return lo + (best[0] + best[-1]) / 2


def line_fit(im, orient, approx, span, band=12, step=8):
    """An axis line near `approx` (column for 'v', row for 'h'), sampled across `span`.
    Returns (a, b, n): position = a + b * coordinate along the line."""
    xs, ys = [], []
    for t in range(int(span[0]), int(span[1]), step):
        prof = im[:, t] if orient == 'h' else im[t, :]
        c = run_centre(prof, int(approx) - band, int(approx) + band + 1)
        if np.isfinite(c):
            xs.append(t)
            ys.append(c)
    xs, ys = np.array(xs, float), np.array(ys, float)
    for _ in range(2):  # drop samples where a marker, curve or label sits on the line
        b, a = np.polyfit(xs, ys, 1)
        keep = np.abs(ys - (a + b * xs)) < 2.5
        xs, ys = xs[keep], ys[keep]
    b, a = np.polyfit(xs, ys, 1)
    return float(a), float(b), int(len(xs))


def axes_crossing(v, h):
    """v: col = a + b*row; h: row = c + d*col -> (col, row)."""
    a, b = v[:2]
    c, d = h[:2]
    row = (c + d * a) / (1 - d * b)
    return a + b * row, row


def affine(points_px, points_data):
    P = np.hstack([np.array(points_px, float), np.ones((len(points_px), 1))])
    D = np.array(points_data, float)
    coef, *_ = np.linalg.lstsq(P, D, rcond=None)
    res = P @ coef - D
    return coef, res


def to_data(coef, col, row):
    return np.array([col, row, 1.0]) @ coef


def scales(coef):
    """Pixels per data unit along x and y (from the inverse of the linear part)."""
    inv = np.linalg.inv(coef[:2, :])
    return float(np.hypot(*inv[0, :])), float(np.hypot(*inv[1, :]))


def tick_centre(im, orient, axis, approx, inward, lo=6, hi=30, win=20, need=0.9):
    """Centre of a tick that leaves an axis line (as in tools/c108_digitize_common.py).
    orient 'x': tick on a horizontal axis (returns the column); 'y': on a vertical
    one (returns the row). A column (row) counts as tick where more than `need`
    of its pixels from lo to hi px off the axis are dark."""
    if orient == 'x':
        prof = []
        for c in range(int(approx) - win, int(approx) + win + 1):
            r = axis[0] + axis[1] * c
            rows = np.arange(int(r) + inward * lo, int(r) + inward * hi, inward)
            prof.append(im[rows, c].mean() > need)
        return run_centre(np.array(prof), 0, len(prof)) + int(approx) - win
    prof = []
    for r in range(int(approx) - win, int(approx) + win + 1):
        c = axis[0] + axis[1] * r
        cols = np.arange(int(c) + inward * lo, int(c) + inward * hi, inward)
        prof.append(im[r, cols].mean() > need)
    return run_centre(np.array(prof), 0, len(prof)) + int(approx) - win


def calib(px, dat):
    coef, res = affine(px, dat)
    return coef, dict(points=[[round(float(c), 2), round(float(r), 2), x, y] for (c, r), (x, y) in zip(px, dat)],
                      max_residual=[round(float(abs(res[:, 0]).max()), 4), round(float(abs(res[:, 1]).max()), 4)],
                      px_per_unit=[round(x, 3) for x in scales(coef)])


def axes_calibration(im, left, bottom, x_ticks, y_ticks, origin):
    """left: vertical axis line fit, bottom: horizontal; ticks: [(value, approx px)];
    tick marks point into the plot (x ticks up, y ticks right). A tick that is
    not found (no run over 90 % dark from 6 to 30 px off the axis) is left out
    and listed."""
    px, dat, missing = [axes_crossing(left, bottom)], [origin], []
    for xv, guess in x_ticks:
        c = tick_centre(im, 'x', bottom, guess, -1)
        if np.isfinite(c):
            px.append((c, bottom[0] + bottom[1] * c))
            dat.append((xv, origin[1]))
        else:
            missing.append(['x', xv])
    for yv, guess in y_ticks:
        r = tick_centre(im, 'y', left, guess, 1)
        if np.isfinite(r):
            px.append((left[0] + left[1] * r, r))
            dat.append((origin[0], yv))
        else:
            missing.append(['y', yv])
    coef, cal = calib(px, dat)
    cal['ticks_not_found'] = missing
    return coef, cal


# ---------------------------------------------------------------- markers

def outline(kind, s, w=4):
    """Offsets (dx, dy) of a marker outline of size s (circle: radius; square:
    half side; diamond: half diagonal), w px wide, inner edge at s - w."""
    rr = int(np.ceil(s)) + 1
    yy, xx = np.mgrid[-rr:rr + 1, -rr:rr + 1]
    if kind == 'circle':
        d = np.hypot(xx, yy)
    elif kind == 'square':
        d = np.maximum(np.abs(xx), np.abs(yy))
    elif kind == 'diamond':
        d = np.abs(xx) + np.abs(yy)
        w = w * np.sqrt(2)  # |x| + |y| grows sqrt 2 faster across the outline
    else:
        raise ValueError(kind)
    m = (d > s - w) & (d <= s)
    return xx[m], yy[m]


def rings(kind, s, w=4):
    """The marker outline (w px wide), a ring inside it (clear of the outline)
    and one just outside."""
    return outline(kind, s, w), outline(kind, s - w - 4, 4), outline(kind, s + 7, 3)


def _kernel(offs, P):
    k = np.zeros((2 * P + 1, 2 * P + 1))
    k[offs[1] + P, offs[0] + P] = 1.0
    return k / k.sum()


def _corr(a, k):
    P = k.shape[0] // 2
    shape = (a.shape[0] + 2 * P, a.shape[1] + 2 * P)
    kk = np.zeros(shape)
    kk[:k.shape[0], :k.shape[1]] = k
    kk = np.roll(kk, (-P, -P), (0, 1))
    return np.fft.irfft2(np.fft.rfft2(np.pad(a, P), shape) * np.fft.rfft2(kk), shape)[P:-P, P:-P]


def score_map(im, box, kind, s, w=4):
    """Marker score (outline minus half of inside and outside rings) on im[box]."""
    r0, r1, c0, c1 = box
    sub = im[r0:r1, c0:c1].astype(float)
    P = int(s) + 12
    on, ins, out = (_kernel(o, P) for o in rings(kind, s, w))
    return _corr(sub, on) - 0.5 * (_corr(sub, ins) + _corr(sub, out))


def find_markers(im, box, kind, s, threshold, masks=(), sep=18, w=4):
    """Peaks of the score map above `threshold`, greedily one per `sep` px,
    outside the mask boxes (r0, r1, c0, c1). Returns [(col, row, score)]."""
    S = score_map(im, box, kind, s, w)
    r0, r1, c0, c1 = box
    ys, xs = np.nonzero(S > threshold)
    order = np.argsort(-S[ys, xs])
    kept = []
    for i in order:
        r, c = int(ys[i]) + r0, int(xs[i]) + c0
        if any(m[0] <= r < m[1] and m[2] <= c < m[3] for m in masks):
            continue
        if all((c - kc) ** 2 + (r - kr) ** 2 > sep * sep for kc, kr, _ in kept):
            kept.append((c, r, float(S[ys[i], xs[i]])))
    return kept


def frac(im, cx, cy, offs):
    xs = np.round(cx + offs[0]).astype(int)
    ys = np.round(cy + offs[1]).astype(int)
    return float(im[ys, xs].mean())


def fit_marker(im, kind, x0, y0, sizes, mode, win=6, w=4):
    """Fit A (mode 'A'): the outline alone that is darkest; fit B: outline minus
    half of the inside and outside rings. Centre within `win` px of the seed in
    0.5 px steps; size from `sizes`. Returns (score, (col, row, size))."""
    best = (-9.0, None)
    for s in sizes:
        on, ins, out = rings(kind, s, w)
        for dx in np.arange(-win, win + 0.5, 0.5):
            for dy in np.arange(-win, win + 0.5, 0.5):
                x, y = x0 + dx, y0 + dy
                sc = frac(im, x, y, on)
                if mode == 'B':
                    sc -= 0.5 * (frac(im, x, y, ins) + frac(im, x, y, out))
                if sc > best[0] + 1e-12:
                    best = (sc, (float(x), float(y), s))
    return best


def dump(obj):
    print(json.dumps(obj, indent=1))
