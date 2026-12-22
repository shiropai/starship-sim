"""Digitize Apollo 4 (spacecraft 017) flight heating from Lee & Goodrich,
NASA TN D-6792 (April 1972):
  fig. 14(a) (report p. 39, PDF page 49): heating rates from wafer-calorimeter
             temperatures at Y_c = -0.48 in, Z_c = 0.48 in, S/R = 0.004
             ("Measured" circles), Btu/ft^2-sec, on a printed grid;
  fig. 10    (report p. 31, PDF page 41, printed upside down): radiative
             heating rate measured at the stagnation point ("Flight data",
             hatched band), Btu/ft^2-sec, axes with ticks only;
Ried, Rochelle & Milhoan, NASA TM X-58091 (April 1972), fig. 22 (radiant
intensity from the same stagnation-region radiometer, W/cm^2-sr) is not
digitized here: its stipple is too faint to mark the band at 600 dpi and the
predicted-value curve runs along the band edges over much of the record.
Fig. 10 above gives the radiometer result as a heating rate.

Usage: python -I tools/c108_digitize_apollo4.py <19720016296.pdf>  > apollo4.json

Fig. 14(a). Calibration: affine least squares to the intersections of the
heavier grid lines every 10 s (29 970-30 040 s) and every 20 Btu/ft^2-sec
(0-160), each line fitted as a straight line. The left frame line (29 960 s)
is not used: it leans about 10 px over the plot height against the grid
lines (first run: residual 0.55 s with it, at its own points). Markers: circles with a centre
dot, outer radius about 27 px. The grid is dense (a line every 22 px, 4-10 px
wide), so the grid lines are masked before the fit: in a 161 x 161 px window
around the seed, columns and rows that are more than 60 % dark (grid lines)
are left out, and the ring is fitted to the remaining pixels.
  A: the ring (outer radius s, 6 px wide) that is darkest;
  B: the same ring minus the mean of a ring inside (s-13 to s-10 px, clear of
     the centre dot) and a ring outside (s+3 to s+6 px).
Radius s from 21 to 30 px, centre within 14 px of the seed (seeds read by
eye). Markers whose rings touch or overlap a neighbour's (centre distance
under the sum of the two fitted radii + 4 px) are not digitized: that rule
was set before any value was read and leaves out a run of 7 overlapping
circles at about 30 006-30 018 s. The circles on the zero line sit a little
below it (down to -0.2 Btu/ft^2-sec): that is where they are drawn.

Fig. 10. Calibration: the two axis lines (fitted straight lines) and the
tick centres on them (every 10 s and 20 Btu/ft^2-sec); each point is a tick's
centre line meeting its axis; the origin, the axes' intersection, is taken as
(29 990 s, 0) as labelled. Some ticks lie far from where an even spacing puts
them (the drawing, not the scan): the max residual, about 0.09 s and 0.22
Btu/ft^2-sec, goes into every uncertainty.
Band: sampled every 1 s from 30 001 to 30 089 s. In each sampled column
(c108_digitize_common.band_edges) the band is the cluster of dark runs closer
together than 60 px (the hatch lines are about 41 px apart down a column)
that has the most runs; its edges are the first and last dark rows (the
outer side of the boundary lines). A = that column; B = a straight line
through the edges found in the 24 neighbouring columns. An edge is not
digitized when its outermost run is longer than 30 px (a boundary running
steeply, or another line touching it), when it lies within 8 px of the time
axis, or when fewer than 6 neighbouring columns give that edge (rules set
before any value was read); and when that run touches a heavy stroke
(c108_digitize_common.heavy_strokes: what is left after an opening with an
11 x 11 px square, i.e. the theory curve, about 13 px wide, and the few spots
where band outline and hatching merge into a blot; the band's own outline is
about 5 px wide). That last rule was added after the first run: its overlay
showed edge points lying on the theory curve (lower edge after 30 074 s,
upper edge at 30 055-30 057 s). It removes about 40 % of the edges.
Uncertainty of an edge: max calibration residual + max(2 px, |A - B|) / (px
per unit); time: calibration residual.
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from c108_digitize_common import (affine, band_edges, dark, disc_offsets, dump, heavy_strokes, intersect,
                                  line_fit, load_page, scales, tick_centre, to_data, PDFS, DPI)

LG = 'lee_goodrich1972'


def calib_points(px, dat):
    coef, res = affine(px, dat)
    return coef, dict(points=[[round(float(c), 2), round(float(r), 2), t, y] for (c, r), (t, y) in zip(px, dat)],
                      max_residual=[round(float(abs(res[:, 0]).max()), 4), round(float(abs(res[:, 1]).max()), 4)],
                      px_per_unit=[round(x, 2) for x in scales(coef)])


# ---------------------------------------------------------------- fig. 14(a)

# seeds (page col, row at 600 dpi), read by eye, in time order
SEEDS_14A = [(1783, 4745), (1895, 4745), (2005, 4745), (2115, 4745), (2230, 4745), (2340, 4745),
             (2445, 4740), (2560, 4735), (2600, 4740), (2640, 4740), (2680, 4740), (2720, 4740),
             (2767, 4700), (2817, 4698), (2860, 4605), (2900, 4560), (2932, 4380), (2974, 4162),
             (3015, 3920), (3057, 3727), (3100, 3550), (3138, 3393)]


def ring_fit(im, c0, r0, sizes, mode, win=14, half=80, thr=0.6):
    W = im[r0 - half:r0 + half + 1, c0 - half:c0 + half + 1]
    cols, rows = W.mean(0) > thr, W.mean(1) > thr
    cols = cols | np.roll(cols, 1) | np.roll(cols, -1)
    rows = rows | np.roll(rows, 1) | np.roll(rows, -1)
    M = np.zeros(W.shape, bool)
    M[:, cols] = True
    M[rows, :] = True

    def f(x, y, o):
        xs, ys = np.round(x + o[0]).astype(int), np.round(y + o[1]).astype(int)
        keep = ~M[ys, xs]
        return float(W[ys[keep], xs[keep]].mean()) if keep.sum() > 10 else 0.0

    best = (-9.0, None)
    for s in sizes:
        rin, ins, out = disc_offsets(s - 6, s), disc_offsets(s - 13, s - 10), disc_offsets(s + 3, s + 6)
        for dx in np.arange(-win, win + 0.5, 0.5):
            for dy in np.arange(-win, win + 0.5, 0.5):
                x, y = half + dx, half + dy
                sc = f(x, y, rin)
                if mode == 'B':
                    sc -= 0.5 * (f(x, y, ins) + f(x, y, out))
                if sc > best[0] + 1e-12:
                    best = (sc, (c0 + float(dx), r0 + float(dy), s))
    return best


def fig14a(pdf):
    im = dark(load_page(pdf, LG, 49))
    T = [(29960 + 10 * i, 1528 + 22.4 * 10 * i) for i in range(1, 9)]  # not the left frame (29 960)
    Q = [(20 * j, 4742 - 11.15 * 20 * j) for j in range(9)]
    vs = [(t, line_fit(im, 'v', c, (Q[-1][1] - 20, Q[0][1] + 20), band=10)) for t, c in T]
    hs = [(q, line_fit(im, 'h', r, (T[0][1] - 20, T[-1][1] + 20), band=10)) for q, r in Q]
    px, dat = [], []
    for t, v in vs:
        for q, h in hs:
            px.append(intersect(v, h))
            dat.append((t, q))
    coef, cal = calib_points(px, dat)
    sx, sy = cal['px_per_unit']
    rx, ry = cal['max_residual']
    fits = []
    for c0, r0 in SEEDS_14A:
        sa, (ax, ay, asz) = ring_fit(im, c0, r0, range(21, 31), 'A')
        sb, (bx, by, bsz) = ring_fit(im, c0, r0, range(21, 31), 'B')
        fits.append(dict(seed=[c0, r0], A=[ax, ay, asz], B=[bx, by, bsz]))
    markers, excluded = [], []
    for i, f in enumerate(fits):
        bx, by, bs = f['B']
        near = [j for j, g in enumerate(fits) if j != i and
                np.hypot(g['B'][0] - bx, g['B'][1] - by) < bs + g['B'][2] + 4]
        entry = dict(seed=f['seed'], page_A=[f['A'][0], f['A'][1]], radius_A=f['A'][2],
                     page_B=[bx, by], radius_B=bs)
        if near:
            entry['overlaps'] = [fits[j]['seed'] for j in near]
            excluded.append(entry)
            continue
        tA, qA = to_data(coef, f['A'][0], f['A'][1])
        tB, qB = to_data(coef, bx, by)
        entry.update(t_s=round(float(tB), 2), q_btu_ft2_s=round(float(qB), 2),
                     u_t_s=round(rx + max(2.0, abs(f['A'][0] - bx)) / sx, 2),
                     u_q=round(ry + max(2.0, abs(f['A'][1] - by)) / sy, 2))
        markers.append(entry)
    return dict(page=49, report_page=39, units=['s', 'Btu/ft^2-sec'], calibration=cal,
                markers=markers, excluded_overlapping=excluded)


# ---------------------------------------------------------------- bands

def band_curve(im, coef, cal, cols, row_lo, row_hi, axis_row, gap, heavy, half=12):
    """cols: [(target time, page column)] -> upper and lower edge samples.
    The page is upright (time to the right); row_lo..row_hi bounds the search."""
    sx, sy = cal['px_per_unit']
    rx, ry = cal['max_residual']
    cache = {}

    def edges(c):
        if c not in cache:
            e = band_edges(im, c, row_lo, row_hi, gap)
            top = bot = None
            if e is not None:
                top_r, bot_r, top_len, bot_len, _ = e
                # the outermost run: top_r .. top_r + top_len - 1 (bottom likewise)
                if top_len <= 30 and not heavy[top_r - 2:top_r + top_len + 2, c].any():
                    top = top_r
                if bot_len <= 30 and bot_r < axis_row(c) - 8 and not heavy[bot_r - bot_len - 1:bot_r + 3, c].any():
                    bot = bot_r
            cache[c] = (top, bot)
        return cache[c]

    out = {'upper': [], 'lower': []}
    for target, c in cols:
        for k, side in ((0, 'upper'), (1, 'lower')):
            a = edges(c)[k]
            if a is None:
                continue
            xs = [cc for cc in range(c - half, c + half + 1) if cc != c and edges(cc)[k] is not None]
            if len(xs) < 6:
                continue
            b1, b0 = np.polyfit(xs, [edges(cc)[k] for cc in xs], 1)
            b = float(b0 + b1 * c)
            tA, qA = to_data(coef, c, a)
            tB, qB = to_data(coef, c, b)
            out[side].append(dict(page_A=[c, a], page_B=[c, round(b, 2)], t_s=round(float(tB), 3),
                                  value=round(float(qB), 2), u_t_s=round(rx, 3),
                                  u_value=round(ry + max(2.0, abs(a - b)) / sy, 2)))
    return out


def axes_calibration(im, left, bottom, x_ticks, y_ticks, origin):
    """left: vertical axis line fit, bottom: horizontal; ticks: [(value, approx px)];
    tick marks point into the plot (x ticks up, y ticks right). A tick counts
    where its column (row) is over 90 % dark from 6 to 30 px off the axis, so
    the hatching of a band that comes down to the axis is not taken for one;
    a tick hidden that way is left out."""
    px, dat = [], []
    row = (bottom[0] + bottom[1] * left[0]) / (1 - bottom[1] * left[1])
    px.append((left[0] + left[1] * row, row))
    dat.append(origin)
    for xv, guess in x_ticks:
        c = tick_centre(im, 'x', bottom, guess, -1, lo=6, hi=30, need=0.9)
        if np.isfinite(c):
            px.append((c, bottom[0] + bottom[1] * c))
            dat.append((xv, origin[1]))
    for yv, guess in y_ticks:
        r = tick_centre(im, 'y', left, guess, 1, lo=6, hi=30, need=0.9)
        if np.isfinite(r):
            px.append((left[0] + left[1] * r, r))
            dat.append((origin[0], yv))
    return calib_points(px, dat)


def fig10(pdf):
    im = np.ascontiguousarray(dark(load_page(pdf, LG, 41))[::-1, ::-1])  # page printed upside down
    left = line_fit(im, 'v', 1300, (1100, 3700))
    bottom = line_fit(im, 'h', 3814, (1500, 6000))
    xt = [(30000 + 10 * i, 1318 + 47.5 * (10 + 10 * i)) for i in range(10)]
    yt = [(20 * j, 3814 - 23.61 * 20 * j) for j in range(1, 7)]
    coef, cal = axes_calibration(im, left, bottom, xt, yt, (29990, 0))
    inv = np.linalg.inv(coef[:2, :])

    def col(t):
        c, _ = (np.array([t, 0.0]) - coef[2]) @ inv
        return int(round(float(c)))

    row_lo = int(round(float(((np.array([30030, 106.0]) - coef[2]) @ inv)[1])))
    times = [30000 + i for i in range(1, 90)]
    bands = band_curve(im, coef, cal, [(t, col(t)) for t in times], row_lo, int(bottom[0] + bottom[1] * 3000),
                       lambda c: bottom[0] + bottom[1] * c, gap=60, heavy=heavy_strokes(im, 11))
    return dict(page=41, report_page=31, rotated='180 deg', units=['s', 'Btu/ft^2-sec'], calibration=cal,
                band=bands)


def main(lg_pdf):
    dump(dict(source=LG, pdf_sha256=PDFS[LG]['sha256'], dpi=DPI,
              fig14a=fig14a(lg_pdf), fig10=fig10(lg_pdf)))


if __name__ == '__main__':
    main(sys.argv[1])
