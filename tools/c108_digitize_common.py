"""Shared helpers for the C108 validation digitizing scripts (D-46).

Sources (all NASA, downloaded from NTRS; pinned below):
  cauchon1967       D. L. Cauchon, "Radiative Heating Results from the Fire II
                    Flight Experiment at a Reentry Velocity of 11.4 Kilometers Per
                    Second", NASA TM X-1402, July 1967, NTRS 19720063676.
  ried1972          R. C. Ried Jr., W. C. Rochelle, J. D. Milhoan, "Radiative
                    Heating to the Apollo Command Module: Engineering Prediction
                    and Flight Measurement", NASA TM X-58091, April 1972,
                    NTRS 19720017314.
  lee_goodrich1972  D. B. Lee, W. D. Goodrich, "The Aerothermodynamic Environment
                    of the Apollo Command Module During Superorbital Entry",
                    NASA TN D-6792, April 1972, NTRS 19720016296.
The scripts never download a PDF; they take its path, check it against the
pinned SHA-256, render one page with pdftoppm (poppler) at 600 dpi in grey and
work on the pixels. Only numpy is needed (tools/requirements.txt).

Method (as D-12, data/reference/aero_analogs/blm1994_fig11.yaml, and D-45):
  axes      - grid lines or ticks are located by dark-pixel profiles; an affine
              map (pixel -> data, scan rotation included) is fitted by least
              squares to the calibration points; the largest residual is
              reported. A log axis is calibrated in log10 of the value.
  markers   - two centre estimates per marker. Outline circles: fit A is the
              template with the largest dark fraction on the outline, fit B the
              same minus the dark fraction on a smaller ring inside. Filled dots:
              fit A the centroid, fit B the filled-disc template. The value is
              fit B.
  curves    - a heavy solid line is followed column by column (track_heavy);
              two estimates per sample column: A (centre of the line's dark run
              in that column) and B (straight line through the centres of the
              neighbouring columns, evaluated at the column).
  bands     - a shaded band of flight data is read as its upper and lower edges
              at each sample column (outermost dark pixel of the band); A is the
              edge in the column, B the median edge of the neighbouring columns.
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

# The three source PDFs, as downloaded from NTRS on 2026-12-14. The scripts never
# download them; they take a path and refuse a file whose bytes differ.
PDFS = {
    'cauchon1967': dict(
        url='https://ntrs.nasa.gov/api/citations/19720063676/downloads/19720063676_Redacted.pdf',
        sha256='96eddf79832c703902ed53b006ab87700c180c994cd658f50e53d0d2fd96991b', bytes=5129264),
    'ried1972': dict(
        url='https://ntrs.nasa.gov/api/citations/19720017314/downloads/19720017314.pdf',
        sha256='fd15b1a55ad659527137e3b36dfc6423fa127e5ef36fec01d1137807fa07748a', bytes=2121790),
    'lee_goodrich1972': dict(
        url='https://ntrs.nasa.gov/api/citations/19720016296/downloads/19720016296.pdf',
        sha256='cfbfed79152b5eb1fdea4b91d7428dfb851ed433d9f00dfc4e8a21c8ba3b1e94', bytes=9943168),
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


def run_centre_longest(profile, lo, hi):
    """Centre of the longest dark run in profile[lo:hi]: picks a heavy (major)
    grid line out of finer lines a few pixels away. Runs that touch either end
    of the window are dropped (there the sample sits on a crossing line)."""
    seg = np.nonzero(profile[lo:hi])[0]
    if len(seg) == 0:
        return np.nan
    runs = np.split(seg, np.nonzero(np.diff(seg) > 1)[0] + 1)
    runs = [r for r in runs if r[0] > 0 and r[-1] < hi - lo - 1]
    if not runs:
        return np.nan
    best = max(runs, key=len)
    return lo + (best[0] + best[-1]) / 2


def line_fit(im, orient, approx, span, band=12, step=8, longest=False):
    """A grid line near `approx` (column for 'v', row for 'h'), sampled across `span`.
    longest=True takes the longest dark run in the band (a major line among
    minor ones) instead of the run nearest the middle.
    Returns (a, b, n): position = a + b * coordinate along the line."""
    xs, ys = [], []
    pick = run_centre_longest if longest else run_centre
    for t in range(int(span[0]), int(span[1]), step):
        prof = im[:, t] if orient == 'h' else im[t, :]
        c = pick(prof, int(approx) - band, int(approx) + band + 1)
        if np.isfinite(c):
            xs.append(t)
            ys.append(c)
    xs, ys = np.array(xs, float), np.array(ys, float)
    for _ in range(2):  # drop samples where a marker or label sits on the line
        b, a = np.polyfit(xs, ys, 1)
        keep = np.abs(ys - (a + b * xs)) < 2.5
        xs, ys = xs[keep], ys[keep]
    b, a = np.polyfit(xs, ys, 1)
    return float(a), float(b), int(len(xs))


def intersect(v, h):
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
    lin = coef[:2, :]
    inv = np.linalg.inv(lin)
    return float(np.hypot(*inv[0, :])), float(np.hypot(*inv[1, :]))


def disc_offsets(r0, r1):
    rr = int(np.ceil(r1))
    yy, xx = np.mgrid[-rr:rr + 1, -rr:rr + 1]
    d = np.hypot(xx, yy)
    m = (d >= r0) & (d <= r1)
    return xx[m], yy[m]


def square_offsets(s0, s1):
    rr = int(np.ceil(s1))
    yy, xx = np.mgrid[-rr:rr + 1, -rr:rr + 1]
    d = np.maximum(np.abs(xx), np.abs(yy))
    m = (d >= s0) & (d <= s1)
    return xx[m], yy[m]


def frac(im, cx, cy, offs):
    xs = np.round(cx + offs[0]).astype(int)
    ys = np.round(cy + offs[1]).astype(int)
    return float(im[ys, xs].mean())


def template(kind, size, part):
    """Template pixels: part 'in' is the marker itself, 'out' a 4 px ring just outside.
    kind: disc (filled), circle, square, triangle (outlines)."""
    if kind == 'disc':
        return disc_offsets(0, size) if part == 'in' else disc_offsets(size + 2, size + 6)
    if kind == 'circle':
        return disc_offsets(size - 3, size) if part == 'in' else disc_offsets(size - 9, size - 6)
    if kind == 'square':
        return square_offsets(size - 3, size) if part == 'in' else square_offsets(size - 9, size - 6)
    if kind == 'triangle':
        return triangle_offsets(size, 3) if part == 'in' else triangle_offsets(size - 7, 3)
    raise ValueError(kind)


def triangle_offsets(s, w):
    """Outline of an upright equilateral triangle, centroid at 0, circumradius s, line width w."""
    pts = []
    verts = [(0, -s), (s * np.sin(np.pi / 3), s / 2), (-s * np.sin(np.pi / 3), s / 2)]
    for i in range(3):
        (x0, y0), (x1, y1) = verts[i], verts[(i + 1) % 3]
        for t in np.linspace(0, 1, int(3 * s)):
            for k in np.linspace(-w / 2, w / 2, 3):
                nx, ny = -(y1 - y0), (x1 - x0)
                n = np.hypot(nx, ny)
                pts.append((x0 + t * (x1 - x0) + k * nx / n, y0 + t * (y1 - y0) + k * ny / n))
    pts = np.round(np.array(pts)).astype(int)
    pts = np.unique(pts, axis=0)
    return pts[:, 0], pts[:, 1]


def centroid(im, x0, y0, radius, iters=4):
    """Fit A for filled dots: centroid of the dark pixels within `radius` of the
    current centre, iterated from the seed."""
    xo, yo = disc_offsets(0, radius)
    x, y = x0, y0
    for _ in range(iters):
        xs = np.round(x + xo).astype(int)
        ys = np.round(y + yo).astype(int)
        m = im[ys, xs]
        x, y = float(xs[m].mean()), float(ys[m].mean())
    return x, y


def fit_marker(im, kind, x0, y0, sizes, mode, win=10):
    best = (-9.0, None)
    for s in sizes:
        tin, tout = template(kind, s, 'in'), template(kind, s, 'out')
        for dx in np.arange(-win, win + 0.5, 0.5):
            for dy in np.arange(-win, win + 0.5, 0.5):
                x, y = x0 + dx, y0 + dy
                sc = frac(im, x, y, tin)
                if mode == 'B':
                    sc -= frac(im, x, y, tout)
                if sc > best[0] + 1e-12:
                    best = (sc, (x, y, s))
    return best


def trace_curve(im, col, row_lo, row_hi, half=12, step=2):
    """Curve centre in column `col` between rows row_lo..row_hi.
    A: centre of the dark run in that column. B: line through the run centres of
    the columns col-half..col+half (excluding col), evaluated at col."""
    a = run_centre(im[:, col], row_lo, row_hi)
    xs, ys = [], []
    for c in range(col - half, col + half + 1, step):
        if c == col:
            continue
        r = run_centre(im[:, c], row_lo, row_hi)
        if np.isfinite(r):
            xs.append(c)
            ys.append(r)
    if len(xs) < 4 or not np.isfinite(a):
        return a, np.nan
    b1, b0 = np.polyfit(xs, ys, 1)
    return a, float(b0 + b1 * col)



def track_heavy(im, col0, row0, col_lo, col_hi, min_len, window=40, step=1, max_gap=60, max_len=None):
    """Follow a heavy (thick) solid line from (col0, row0) left and right.
    In each column the dark runs at least `min_len` px long within `window` px of
    the previous centre are candidates; the nearest one is taken. Thin grid and
    dashed lines (runs shorter than min_len where they cross the column) are
    skipped, and so are runs longer than `max_len` (a grid line running along
    the column). Stops after `max_gap` columns without a candidate.
    Returns {col: row centre}."""
    def pick(c, prev):
        lo, hi = int(prev) - window, int(prev) + window + 1
        prof = im[lo:hi, c]
        idx = np.nonzero(prof)[0]
        if len(idx) == 0:
            return np.nan
        runs = np.split(idx, np.nonzero(np.diff(idx) > 1)[0] + 1)
        runs = [r for r in runs if len(r) >= min_len and (max_len is None or len(r) <= max_len)]
        if not runs:
            return np.nan
        best = min(runs, key=lambda r: abs(lo + (r[0] + r[-1]) / 2 - prev))
        return lo + (best[0] + best[-1]) / 2
    track = {}
    r = pick(col0, row0)
    if not np.isfinite(r):
        raise ValueError(f'no heavy line at column {col0} near row {row0}')
    track[col0] = r
    for d in (-1, 1):
        prev, c, gap = r, col0, 0
        while col_lo < c + d * step < col_hi and gap < max_gap:
            c += d * step
            rr = pick(c, prev)
            if np.isfinite(rr):
                track[c] = rr
                prev, gap = rr, 0
            else:
                gap += step
    return track


def curve_point(track, col, half=12):
    """Fit A: the tracked centre in `col`. Fit B: straight line through the
    tracked centres of the columns col-half..col+half (col excluded)."""
    if col not in track:
        return np.nan, np.nan
    xs = [c for c in range(col - half, col + half + 1) if c != col and c in track]
    if len(xs) < 6:
        return track[col], np.nan
    b1, b0 = np.polyfit(xs, [track[c] for c in xs], 1)
    return track[col], float(b0 + b1 * col)


def tick_centre(im, orient, frame, approx, inward, lo=8, hi=30, win=20, need=0.5):
    """Centre of a tick that leaves a frame line (as in tools/c110_digitize_fig42.py).
    orient 'x': tick on a horizontal frame line (returns the column);
    'y': on a vertical one (returns the row). A column (row) counts as tick when
    more than `need` of its pixels from lo to hi px off the frame are dark."""
    if orient == 'x':
        prof = []
        for c in range(int(approx) - win, int(approx) + win + 1):
            r = frame[0] + frame[1] * c
            rows = np.arange(int(r) + inward * lo, int(r) + inward * hi, inward)
            prof.append(im[rows, c].mean() > need)
        return run_centre(np.array(prof), 0, len(prof)) + int(approx) - win
    prof = []
    for r in range(int(approx) - win, int(approx) + win + 1):
        c = frame[0] + frame[1] * r
        cols = np.arange(int(c) + inward * lo, int(c) + inward * hi, inward)
        prof.append(im[r, cols].mean() > need)
    return run_centre(np.array(prof), 0, len(prof)) + int(approx) - win


def band_edges(im, col, row_lo, row_hi, gap):
    """Outer edges of a hatched or stippled band in one column.
    The dark runs of im[row_lo:row_hi, col] are grouped into clusters whose
    runs are at most `gap` px apart (gap: a little over the hatch or stipple
    spacing); the band is the cluster with the most runs. Returns
    (top, bottom, top_run_len, bottom_run_len, n_runs): the first and last dark
    row of the band (the outer side of its boundary lines) and the lengths of
    its outermost runs, or None when no cluster has two runs or more."""
    idx = np.nonzero(im[row_lo:row_hi, col])[0]
    if len(idx) == 0:
        return None
    runs = np.split(idx, np.nonzero(np.diff(idx) > 1)[0] + 1)
    clusters, cur = [], [runs[0]]
    for r in runs[1:]:
        if r[0] - cur[-1][-1] <= gap:
            cur.append(r)
        else:
            clusters.append(cur)
            cur = [r]
    clusters.append(cur)
    n = max(len(c) for c in clusters)
    best = [c for c in clusters if len(c) == n]
    if n < 2 or len(best) > 1:
        return None
    c = best[0]
    return (row_lo + int(c[0][0]), row_lo + int(c[-1][-1]), len(c[0]), len(c[-1]), n)


def box_sum(a, k):
    """Sum of a over the k x k box centred on each pixel (k odd), zero outside."""
    p = k // 2
    a = np.pad(a.astype(np.int32), ((p + 1, p), (p + 1, p)))
    c = a.cumsum(0).cumsum(1)
    return c[k:, k:] - c[:-k, k:] - c[k:, :-k] + c[:-k, :-k]


def heavy_strokes(im, k):
    """Morphological opening with a k x k square: keeps only strokes at least
    k px thick (k * sqrt 2 on a diagonal), e.g. a heavy curve among thin band
    outlines and hatching."""
    return box_sum(box_sum(im, k) == k * k, k) > 0


def dump(obj):
    print(json.dumps(obj, indent=1))
