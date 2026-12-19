"""Digitize NASA SP-106 fig. 4.2 (book p. 109, PDF page 115): damping ratio of an
annular ring baffle in a cylindrical tank against wave-amplitude ratio (ref. 4.6).

Usage: python -I tools/c110_digitize_fig42.py <path to SP-106 PDF>  > fig42.json

Axes: the plot frame (z/R = 0 and 0.25, gamma = 0 and 0.07) and the ticks on all
four sides (z/R every 0.05, gamma every 0.01) give the calibration points: each
tick's centre line is intersected with its frame line. Affine least squares.

Markers: only the 20 markers at z/R >= 0.10, which stand clear of each other and
of the curves (ring force = square, drive force = triangle, wave-amplitude
response = half circle). The cluster at z/R < 0.06 overlaps and is not
digitized; table 4.1 on book p. 108 prints those values. Seeds are the marker
positions read by eye on the page; the fits then move up to 10 px.
A triangle's value is its centroid; the middle of its bounding box lies s/4
higher, and that difference is added to the gamma uncertainty of triangles.

Curves: the three Miles curves are followed column by column from a seed at
z/R = 0.20 (read by eye), then sampled at fixed z/R away from labels and
arrows, with the two estimates of c110_digitize_common.trace_curve.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from c110_digitize_common import (affine, dark, dump, fit_marker, line_fit, load_page,
                                  run_centre, scales, to_data, trace_curve, PDF_SHA256, PDF_URL, DPI)

PAGE = 115
X_TICKS = [0.05, 0.10, 0.15, 0.20]
Y_TICKS = [0.01, 0.02, 0.03, 0.04, 0.05, 0.06]
X_FRAME, Y_FRAME = (0.0, 0.25), (0.0, 0.07)

# (id, kind, ds/R group, seed col, seed row) - page pixels at 600 dpi, read by eye.
MARKERS = [
    ('R253a', 'square', 0.253, 2620, 2125), ('R253b', 'square', 0.253, 2754, 2094), ('R253c', 'square', 0.253, 3160, 2121),
    ('D253a', 'triangle', 0.253, 2620, 1951), ('D253b', 'triangle', 0.253, 2751, 1951), ('D253c', 'triangle', 0.253, 3160, 2085),
    ('W253a', 'dome', 0.253, 4231, 1572), ('W253b', 'dome', 0.253, 4231, 1627),
    ('R505a', 'square', 0.505, 2882, 2797), ('R505b', 'square', 0.505, 3015, 2789), ('R505c', 'square', 0.505, 3285, 2753),
    ('R505d', 'square', 0.505, 3416, 2764), ('R505e', 'square', 0.505, 3682, 2716),
    ('D505a', 'triangle', 0.505, 2882, 2740), ('D505b', 'triangle', 0.505, 3015, 2689), ('D505c', 'triangle', 0.505, 3285, 2694),
    ('D505d', 'triangle', 0.505, 3416, 2685), ('D505e', 'triangle', 0.505, 3682, 2591),
    ('W505a', 'dome', 0.505, 3960, 2189), ('W505b', 'dome', 0.505, 3960, 2231),
]
SIZES = {'square': range(16, 23), 'triangle': range(21, 29), 'dome': range(16, 23)}

# Miles curves as labelled on the figure: printed coefficient, printed ds/R,
# seed row at z/R = 0.20 (read by eye), sample z/R (away from labels and arrows).
CURVES = [
    ('M010', 0.10, 0.253, 1508, [0.06, 0.08, 0.10, 0.13, 0.15, 0.18, 0.20, 0.22]),
    ('M080', 0.080, 0.253, 1783, [0.06, 0.08, 0.10, 0.13, 0.15, 0.18, 0.20, 0.22]),
    ('M032', 0.032, 0.505, 2533, [0.06, 0.08, 0.10, 0.16, 0.18, 0.20, 0.22]),
]


def tick_centre(im, orient, frame, approx, inward, lo=8, hi=30, win=20):
    """Centre of a tick that leaves a frame line. orient 'x': tick on a horizontal
    frame line (returns the column); 'y': on a vertical one (returns the row)."""
    if orient == 'x':
        prof = []
        for c in range(int(approx) - win, int(approx) + win + 1):
            r = frame[0] + frame[1] * c
            rows = np.arange(int(r) + inward * lo, int(r) + inward * hi, inward)
            prof.append(im[rows, c].mean() > 0.5)
        return run_centre(np.array(prof), 0, len(prof)) + int(approx) - win
    prof = []
    for r in range(int(approx) - win, int(approx) + win + 1):
        c = frame[0] + frame[1] * r
        cols = np.arange(int(c) + inward * lo, int(c) + inward * hi, inward)
        prof.append(im[r, cols].mean() > 0.5)
    return run_centre(np.array(prof), 0, len(prof)) + int(approx) - win


def main(pdf):
    im = dark(load_page(pdf, PAGE))
    L = line_fit(im, 'v', 1150, (700, 2950))
    R = line_fit(im, 'v', 4498, (700, 2950))
    B = line_fit(im, 'h', 3000, (1250, 4450))
    T = line_fit(im, 'h', 645, (1250, 4450))

    px, dat, cal = [], [], []
    # frame corners
    for v, xv in ((L, X_FRAME[0]), (R, X_FRAME[1])):
        for h, yv in ((B, Y_FRAME[0]), (T, Y_FRAME[1])):
            row = (h[0] + h[1] * v[0]) / (1 - h[1] * v[1])
            col = v[0] + v[1] * row
            px.append((col, row)); dat.append((xv, yv)); cal.append(('corner', xv, yv, round(col, 2), round(row, 2)))
    # x ticks on bottom (pointing up) and top (pointing down)
    for xv in X_TICKS:
        guess = 1143 + xv / 0.25 * (4498 - 1143)
        for h, inward, yv, name in ((B, -1, 0.0, 'bottom'), (T, 1, 0.07, 'top')):
            col = tick_centre(im, 'x', h, guess, inward)
            if np.isfinite(col):
                row = h[0] + h[1] * col
                px.append((col, row)); dat.append((xv, yv)); cal.append((name, xv, yv, round(float(col), 2), round(float(row), 2)))
    # y ticks on left (pointing right) and right (pointing left)
    for yv in Y_TICKS:
        guess = 3003 - yv / 0.07 * (3003 - 645)
        for v, inward, xv, name in ((L, 1, 0.0, 'left'), (R, -1, 0.25, 'right')):
            row = tick_centre(im, 'y', v, guess, inward)
            if np.isfinite(row):
                col = v[0] + v[1] * row
                px.append((col, row)); dat.append((xv, yv)); cal.append((name, xv, yv, round(float(col), 2), round(float(row), 2)))

    coef, res = affine(px, dat)
    cal_x, cal_y = float(np.abs(res[:, 0]).max()), float(np.abs(res[:, 1]).max())
    sx, sy = scales(coef)

    markers = []
    for mid, kind, grp, c0, r0 in MARKERS:
        sa, (ax, ay, asz) = fit_marker(im, kind, c0, r0, SIZES[kind], 'A')
        sb, (bx, by, bsz) = fit_marker(im, kind, c0, r0, SIZES[kind], 'B')
        xv, yv = to_data(coef, bx, by)
        dx = max(2.0, abs(ax - bx))
        dy = max(2.0, abs(ay - by))
        conv = bsz / 4 if kind == 'triangle' else 0.0
        markers.append(dict(id=mid, kind=kind, ds_over_R=grp, fit_a_px=[ax, ay], fit_b_px=[bx, by],
                            size_px=bsz, score_b=round(sb, 3), z_over_R=float(xv), gamma=float(yv),
                            u_z_over_R=cal_x + dx / sx, u_gamma=cal_y + (dy + conv) / sy))

    curves = []
    for cid, coefp, dsr, seed, xs in CURVES:
        col0 = int(round(1143 + 0.20 / 0.25 * (4498 - 1143)))
        track = {col0: run_centre(im[:, col0], seed - 40, seed + 41)}
        for direction in (-1, 1):
            prev = track[col0]
            c = col0
            while 1200 < c < 4450:
                c += 2 * direction
                r = run_centre(im[:, c], int(prev) - 15, int(prev) + 16)
                if np.isfinite(r):
                    track[c] = r
                    prev = r
        pts = []
        for xv in xs:
            # column where the affine map gives this z/R on the curve's row
            col = 1143 + xv / 0.25 * (4498 - 1143)
            for _ in range(3):  # solve z/R(col, row on the curve) = xv for col
                row = track[min(track, key=lambda k: abs(k - col))]
                col = (xv - coef[2, 0] - coef[1, 0] * row) / coef[0, 0]
            col = int(round(col))
            row = track[min(track, key=lambda k: abs(k - col))]
            a, b = trace_curve(im, col, int(row) - 15, int(row) + 16)
            yv_b = to_data(coef, col, b)[1]
            xv_b = to_data(coef, col, b)[0]
            dy = max(2.0, abs(a - b))
            pts.append(dict(col_px=col, row_a_px=a, row_b_px=b, z_over_R=float(xv_b), gamma=float(yv_b),
                            u_gamma=cal_y + dy / sy))
        curves.append(dict(id=cid, printed_coefficient=coefp, printed_ds_over_R=dsr, points=pts))

    dump(dict(source=dict(pdf_url=PDF_URL, pdf_sha256=PDF_SHA256, pdf_page=PAGE, book_page=109, dpi=DPI),
              frame=dict(left=L, right=R, bottom=B, top=T),
              calibration=dict(points=cal, affine=coef.tolist(), max_residual=[cal_x, cal_y],
                               px_per_unit=[sx, sy]),
              markers=markers, curves=curves))


if __name__ == '__main__':
    main(sys.argv[1])
