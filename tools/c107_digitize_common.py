"""Reading of printed figures for C107 part 2a (model error range, rulings 49-51).

The scripts never download anything. A PDF is checked against its pinned
SHA-256, one page is rendered in grey at 300 dpi (the scans' own resolution)
with pdftoppm (poppler), and everything is done on those pixels.

  grid     every printed grid line named in the configuration is followed and
           fitted by a straight line; all crossings give one affine map (pixel
           to data). Its largest residual, which contains the uneven spacing of
           hand-drawn grids, is part of the reading error of every point.
  markers  the kind of each marker and a starting pixel are placed by eye. The
           centre is then fitted twice (tools/c132_digitize_common.py): A, the
           darkest outline; B, the outline minus half of the rings inside and
           outside it. The value is B. A filled square is the darkest square
           minus the ring outside it, at two sizes. A triangle is fitted by its
           outline; its value is the centre of its area, and because the reports
           do not say which point of a triangle was meant, a sixth of its height
           (from there to the middle of its height) is added to its error.
  error    largest grid residual + max(2 px, |A - B|), per axis. A bound.

Run with python -I. Needs numpy.
"""
import hashlib
import os
import subprocess
import sys
import tempfile

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import c132_digitize_common as cm  # noqa: E402

DPI = 300
DARK_BELOW = 140
LEAST_PX = 2.0
PLATEAU = 0.04  # an outline this much less dark counts as an equally good place
REACH_PX = 12  # and is looked for this far up and down


def seeds(text):
    return [tuple(float(v) for v in pair.split(',')) for pair in text.split()]


def load(folder, source, pdf_page, quarter_turns=0):
    path = os.path.join(folder, f"{source['ntrs']}.pdf")
    digest = hashlib.sha256(open(path, 'rb').read()).hexdigest()
    if digest != source['sha256']:
        sys.exit(f'{path} is not the pinned file: sha256 {digest}')
    with tempfile.TemporaryDirectory() as tmp:
        out = os.path.join(tmp, 'p')
        subprocess.run(['pdftoppm', '-r', str(DPI), '-f', str(pdf_page), '-l', str(pdf_page), '-gray', '-singlefile', path, out], check=True)
        grey = cm.read_pgm(out + '.pgm')
    return np.rot90(grey, quarter_turns).copy()


def follow(im, vertical, start, at, span, step=6, band=6):
    """Straight line through the grid line that passes `start` at coordinate `at`:
    (intercept, slope), position = intercept + slope * coordinate."""
    points = []
    for sign in (1, -1):
        centre = float(start)
        for t in range(at, span[1] if sign > 0 else span[0], sign * step):
            profile = im[t, :] if vertical else im[:, t]
            lo = max(int(round(centre)) - band, 0)
            run = np.nonzero(profile[lo:lo + 2 * band + 1])[0]
            if 0 < len(run) and run[-1] - run[0] <= 7:
                found = lo + (run[0] + run[-1]) / 2
                points.append((t, found))
                centre += 0.3 * (found - centre)
    a = np.array(points, float)
    for tolerance in (6, 3, 2):
        k = np.polyfit(a[:, 0], a[:, 1], 1)
        a = a[np.abs(a[:, 1] - np.polyval(k, a[:, 0])) < tolerance]
    k = np.polyfit(a[:, 0], a[:, 1], 1)
    return k[1], k[0]


def lines(first, spacing, count, value, step, skip=()):
    """Nominal grid lines [(pixel, value)]; `skip` leaves out hidden ones."""
    return [(first + i * spacing, value + i * step) for i in range(count) if i not in skip]


def calibrate(im, cols, rows, at_row, at_col):
    row_span = (int(min(r for r, _ in rows)), int(max(r for r, _ in rows)))
    col_span = (int(min(c for c, _ in cols)), int(max(c for c, _ in cols)))
    vertical = [(follow(im, True, c, at_row, row_span), x) for c, x in cols]
    level = [(follow(im, False, r, at_col, col_span), y) for r, y in rows]
    pixels = [cm.axes_crossing(v, h) for v, _ in vertical for h, _ in level]
    coef, residual = cm.affine(pixels, [(x, y) for _, x in vertical for _, y in level])
    return dict(coef=coef, residual=np.abs(residual).max(axis=0), scale=np.array(cm.scales(coef)))


def _solid(size):
    r = int(size) + 6
    y, x = np.mgrid[-r:r + 1, -r:r + 1]
    d = np.maximum(np.abs(x), np.abs(y))
    return (x[d <= size], y[d <= size]), (x[(d > size + 1) & (d <= size + 4)], y[(d > size + 1) & (d <= size + 4)])


def fit_solid(im, x0, y0, size, win):
    face, ring = _solid(size)
    offsets = np.arange(-win, win + 0.5, 0.5)
    best = max((cm.frac(im, x0 + dx, y0 + dy, face) - 0.5 * cm.frac(im, x0 + dx, y0 + dy, ring), -abs(dx) - abs(dy), dx, dy) for dx in offsets for dy in offsets)
    return best[0], (x0 + best[2], y0 + best[3])


def _triangle(half_width, height):
    """Outline (3 px) and inside of an upright triangle about the centre of its area."""
    r = int(max(half_width, height)) + 2
    y, x = np.mgrid[-r:r + 1, -r:r + 1]
    slope = height / half_width
    to_base = height / 3 - y
    to_side = (y + 2 * height / 3 - slope * np.abs(x)) / np.hypot(1, slope)
    depth = np.minimum(to_base, to_side)
    edge, inside = (depth >= 0) & (depth < 3), (depth >= 5) & (depth < 7)
    return (x[edge], y[edge]), (x[inside], y[inside])


def fit_triangle(im, x0, y0, size, win, with_inside):
    edge, inside = _triangle(*size)
    offsets = np.arange(-win, win + 0.5, 0.5)
    score = lambda dx, dy: cm.frac(im, x0 + dx, y0 + dy, edge) - (0.5 * cm.frac(im, x0 + dx, y0 + dy, inside) if with_inside else 0)
    best = max((score(dx, dy), -abs(dx) - abs(dy), dx, dy) for dx in offsets for dy in offsets)
    return best[0], (x0 + best[2], y0 + best[3])


def read_marker(im, cal, kind, x0, y0, size, win=5):
    """{'x','y','dx','dy','px','score'}: value and error bound of one marker."""
    if kind == 'solid':
        (sa, a), (sb, b) = fit_solid(im, x0, y0, size + 1, win), fit_solid(im, x0, y0, size, win)
    elif kind == 'triangle':
        (sa, a), (sb, b) = (fit_triangle(im, x0, y0, size, win, inside) for inside in (False, True))
    else:
        (sa, a), (sb, b) = (cm.fit_marker(im, kind, x0, y0, [size], m, win, 3) for m in 'AB')
    value = cm.to_data(cal['coef'], b[0], b[1])
    shift = np.maximum(LEAST_PX, np.abs(np.array(a[:2]) - np.array(b[:2])))
    if kind == 'triangle':
        shift = shift + np.array([0.0, size[1] / 6])
    error = cal['residual'] + shift / cal['scale']
    return dict(x=float(value[0]), y=float(value[1]), dx=float(error[0]), dy=float(error[1]), px=[float(b[0]), float(b[1])], score=float(sb))


def outline(points):
    out = []
    for (x0, y0), (x1, y1) in zip(points[:-1], points[1:]):
        n = max(int(np.hypot(x1 - x0, y1 - y0) * 2), 1)
        out += [(x0 + (x1 - x0) * k / n, y0 + (y1 - y0) * k / n) for k in range(n)]
    return np.array(out)


def fit_outline(im, x0, y0, points, win):
    """Best (score, x, y) and the largest vertical distance to an equally good place."""
    p = outline(points)
    def scores(reach):
        for dx in np.arange(-win, win + 0.5, 1.0):
            for dy in np.arange(-reach, reach + 0.5, 0.5):
                c, r = np.rint(p[:, 0] + x0 + dx).astype(int), np.rint(p[:, 1] + y0 + dy).astype(int)
                yield im[r, c].mean(), -abs(dx) - abs(dy), x0 + dx, y0 + dy
    best = max(scores(win))
    spread = max(abs(f[3] - best[3]) for f in scores(REACH_PX) if f[0] >= best[0] - PLATEAU)
    return best[0], best[2], best[3], spread
