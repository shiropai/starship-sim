"""Shared helpers for the C110 digitizing scripts (D-45).

Source: NASA SP-106, "The Dynamic Behavior of Liquids in Moving Containers",
H. N. Abramson (ed.), 1966, NTRS 19670006555. The scripts never download the
PDF; they take its path, check it against the pinned SHA-256 below, render one
page with pdftoppm (poppler) at 600 dpi in grey and work on the pixels. Only
numpy is needed (tools/requirements.txt); the page is read as a binary PGM.

Method (as D-12, data/reference/aero_analogs/blm1994_fig11.yaml):
  axes      - grid lines or ticks are located on the page by dark-pixel
              profiles; an affine map (pixel -> data, the scan rotation
              included) is fitted by least squares to the calibration points;
              the largest residual is reported.
  markers   - two centre estimates per marker. Filled dots: fit A is the
              centroid of the dark pixels within a radius of the seed
              (iterated), fit B the filled-disc template with the largest dark
              fraction inside minus the dark fraction in a ring just outside.
              Outline markers (circle, square, triangle): fit A is the template
              with the largest dark fraction on the outline, fit B the same
              minus the dark fraction on a smaller ring inside, so a line that
              runs through the marker pulls B less. The value is fit B.
  curves    - two estimates per column: A (centre of the dark run of the curve
              in that column) and B (straight line fitted to the run centres of
              the neighbouring columns, evaluated at the column).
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

PDF_SHA256 = 'ac8a780f9faf95b89f5a36a2e657b0e6f0b3554ad1b9b2a897ca5b6132c9bd88'
PDF_BYTES = 40830259
PDF_URL = 'https://ntrs.nasa.gov/api/citations/19670006555/downloads/19670006555.pdf'
DPI = 600


def load_page(pdf_path, page):
    """Check the PDF against the pinned checksum and render one page (grey, 600 dpi)."""
    data = open(pdf_path, 'rb').read()
    digest = hashlib.sha256(data).hexdigest()
    if digest != PDF_SHA256 or len(data) != PDF_BYTES:
        sys.exit(f'PDF does not match the pinned file: sha256 {digest}, {len(data)} bytes')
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
    """A grid line near `approx` (column for 'v', row for 'h'), sampled across `span`.
    Returns (a, b): position = a + b * coordinate along the line."""
    xs, ys = [], []
    for t in range(int(span[0]), int(span[1]), step):
        prof = im[:, t] if orient == 'h' else im[t, :]
        c = run_centre(prof, int(approx) - band, int(approx) + band + 1)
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
    kind: disc (filled), circle, square, triangle, dome (outlines)."""
    if kind == 'disc':
        return disc_offsets(0, size) if part == 'in' else disc_offsets(size + 2, size + 6)
    if kind == 'circle':
        return disc_offsets(size - 3, size) if part == 'in' else disc_offsets(size - 9, size - 6)
    if kind == 'square':
        return square_offsets(size - 3, size) if part == 'in' else square_offsets(size - 9, size - 6)
    if kind == 'triangle':
        return triangle_offsets(size, 3) if part == 'in' else triangle_offsets(size - 7, 3)
    if kind == 'dome':
        return dome_offsets(size - 3, size) if part == 'in' else dome_offsets(size - 9, size - 6)
    raise ValueError(kind)


def dome_offsets(s0, s1):
    """Outline band of the half-circle marker of SP-106 fig. 4.2 ("wave-amplitude
    response"): a semicircle of radius s on top of a box 2s wide and s tall; the
    centre is the middle of the bounding box."""
    rr = int(np.ceil(s1))
    yy, xx = np.mgrid[-rr:rr + 1, -rr:rr + 1]
    d = np.where(yy < 0, np.hypot(xx, yy), np.maximum(np.abs(xx), yy))
    m = (d >= s0) & (d <= s1)
    return xx[m], yy[m]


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


def dump(obj):
    print(json.dumps(obj, indent=1))
