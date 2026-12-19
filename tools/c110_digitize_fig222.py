"""Digitize NASA SP-106 Fig. 2.22 (book p. 47, PDF page 54) for C110 (D-45).

Fig. 2.22: "Experimentally determined natural frequency of a fluid in a circular
cylindrical tank with a spherical bottom (ref. 2.43)". y: lambda_1 =
omega_1 sqrt(a/g), 1.00..1.50; x: h/a, 0..1.8 (a = tank radius, h = liquid
depth measured from the bottom of the spherical bottom). Filled dots joined by
a curve.

Usage: python -I tools/c110_digitize_fig222.py <sp106.pdf>
Calibration: the 10 vertical grid lines (h/a 0, 0.2, .., 1.8; the outer two are
the frame) and the 3 horizontal ones (1.00, 1.25, 1.50) are each fitted as a
straight line through the centres of their dark runs; the 30 intersections give
the affine map. Dots: found where a 19 x 19 px box is at least 97 % dark, then
fitted (fit B: filled-disc template, radius 19..23 px; fit A: centroid of the
dark pixels within the fitted radius + 1 px; see c110_digitize_common.py).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from c110_digitize_common import (affine, centroid, dark, dump, fit_marker, intersect, line_fit,
                                  load_page, scales, to_data)

PAGE = 54
V_COLS = [3110.5, 3272.5, 3434.5, 3593.5, 3759.5, 3920.0, 4083.5, 4247.5, 4409.5, 4568.5]  # h/a = 0 .. 1.8
H_ROWS = [1028.5, 840.0, 647.5]                                                              # lambda = 1.00, 1.25, 1.50
PLOT = (3100, 650, 4580, 1030)  # col0, row0, col1, row1: where dots are searched


def find_dots(im):
    c0, r0, c1, r1 = PLOT
    sub = im[r0:r1, c0:c1].astype(np.int32)
    k = 9
    I = np.pad(sub, ((1, 0), (1, 0))).cumsum(0).cumsum(1)
    H, W = sub.shape
    box = np.zeros(sub.shape)
    box[k:H - k, k:W - k] = (I[2 * k + 1:H + 1, 2 * k + 1:W + 1] - I[:H - 2 * k, 2 * k + 1:W + 1]
                             - I[2 * k + 1:H + 1, :W - 2 * k] + I[:H - 2 * k, :W - 2 * k])[:H - 2 * k, :W - 2 * k] / (2 * k + 1) ** 2
    ys, xs = np.nonzero(box > 0.97)
    clusters = []
    for x, y in sorted(zip(xs.tolist(), ys.tolist())):
        for cl in clusters:
            if abs(cl[0][-1] - x) < 30 and abs(np.mean(cl[1]) - y) < 30:
                cl[0].append(x)
                cl[1].append(y)
                break
        else:
            clusters.append(([x], [y]))
    return [(float(np.mean(a)) + c0, float(np.mean(b)) + r0) for a, b in clusters]


def main():
    im = dark(load_page(sys.argv[1], PAGE))
    vs = [line_fit(im, 'v', c, (H_ROWS[2] + 15, H_ROWS[0] - 15)) for c in V_COLS]
    hs = [line_fit(im, 'h', r, (int(V_COLS[0]) + 15, int(V_COLS[-1]) - 15)) for r in H_ROWS]
    px, dat = [], []
    for i, v in enumerate(vs):
        for j, h in enumerate(hs):
            px.append(intersect(v, h))
            dat.append((0.2 * i, 1.0 + 0.25 * j))
    coef, res = affine(px, dat)
    sx, sy = scales(coef)
    out = {'figure': 'SP-106 Fig. 2.22', 'pdf_page': PAGE, 'dpi': 600,
           'calibration_points': [[d[0], d[1], round(float(c), 2), round(float(r), 2)] for (c, r), d in zip(px, dat)],
           'affine': coef.tolist(),
           'calibration_max_abs_residual': {'h_over_a': float(np.abs(res[:, 0]).max()), 'lambda1': float(np.abs(res[:, 1]).max())},
           'px_per_unit': {'h_over_a': sx, 'lambda1': sy},
           'grid_px': {'v': [[round(a, 2), round(b, 5)] for a, b, _ in vs], 'h': [[round(a, 2), round(b, 5)] for a, b, _ in hs]},
           'dots': []}
    for n, (x0, y0) in enumerate(find_dots(im)):
        sc, (bx, by, bsz) = fit_marker(im, 'disc', x0, y0, [19, 20, 21, 22, 23], 'B', win=10)
        ax, ay = centroid(im, bx, by, bsz + 1)
        x, y = to_data(coef, bx, by)
        dpx = max(2.0, abs(ax - bx)), max(2.0, abs(ay - by))
        out['dots'].append({'id': f'D{n + 1:02d}', 'fit_a_px': [ax, ay], 'fit_b_px': [bx, by], 'radius_px': bsz, 'contrast': round(sc, 3),
                            'h_over_a': round(float(x), 4), 'lambda1': round(float(y), 4),
                            'u_h_over_a': round(float(np.abs(res[:, 0]).max() + dpx[0] / sx), 4),
                            'u_lambda1': round(float(np.abs(res[:, 1]).max() + dpx[1] / sy), 4)})
    dump(out)


if __name__ == '__main__':
    main()
