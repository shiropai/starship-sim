"""Digitize FIRE II flight heating from Cauchon, NASA TM X-1402 (July 1967):
  fig. 5  (report p. 57, PDF page 60): radiative heating rate, stagnation
          radiometer (heavy solid line), log scale, W/cm^2;
  fig. 15 (report p. 67, PDF page 70): stagnation-point heating rate,
          heavy solid lines (measured calorimeter rates, details in the
          report's ref. 12), linear scale, W/cm^2.

Usage: python -I tools/c108_digitize_fire2.py <path to 19720063676_Redacted.pdf>  > fire2.json

Calibration. The scan is warped: grid lines that should be straight and
parallel change slope across the page, so one affine map for the whole plot
leaves residuals of 12-15 px (fig. 5: 0.07 s; fig. 15: 0.06 s, 2.3 W/cm^2).
Each data period therefore gets its own affine map, fitted by least squares
to the intersections of the grid lines that bracket it (local block). Each
grid line is a straight line fitted over that block only.
  fig. 15: upright page; a line every 1 s and every 50 W/cm^2.
  fig. 5:  the plot is printed sideways: in the page image time runs up the
           rows and the heating rate runs across the columns (decreasing to
           the right). Calibrated with the heavy odd-second time lines and
           the decade lines, in (t, log10 q). Among dense minor lines the
           longest dark run in the search band is taken (a heavy line).
Approximate grid positions below were read off the page image by eye; the
fits then find each line within +-12 to 14 px.

Curves. c108_digitize_common.track_heavy follows a heavy solid line from a seed
(read by eye), skipping grid lines, dashed lines and the hollow data symbols
because their dark runs across the tracking direction are shorter (or, for a
grid line along the tracking direction, longer) than the heavy line's.
Tracking direction: across the steeper axis, so that the heavy line's run is
close to its stroke width.
  fig. 15: tracked column by column (time), sampled at fixed times between
           the 1-s grid lines (n + 0.25 s and n + 0.75 s; in period 2
           n + 0.125 s, step 0.25 s). A first run sampled every 0.5 s, whole
           seconds included; on the whole-second grid lines the heavy line's
           centre is disturbed (|A - B| up to 6.5 W/cm^2 there, against
           under 1 W/cm^2 between lines), so the sample times were moved off
           the lines before the values were used.
  fig. 5 period 1 and 3: tracked along the heating-rate axis, sampled at fixed
           log10 q; the measured coordinate is time.
  fig. 5 period 2: the mark is nearly constant in q; tracked along time on the
           transposed image, sampled at fixed times.
Each sample has two estimates: A = the tracked centre in that column, B = a
straight line through the tracked centres of the 24 neighbouring columns.
Value = B. Uncertainty of the measured coordinate:
  u = max calibration residual of the block + max(2 px, |A - B|) / (px per unit);
the sampling coordinate gets the calibration residual only.

Excluded on fig. 15: 1635.5-1636.6 s, where two heavy lines run together (the
overlap was seen on the page before any values were computed); the track is
split into P1a (to 1635.0 s) and P1b (from 1636.7 s). On fig. 15 period 2 the
samples start at 1642.9 s (a vertical arrow line sits at 1642.6 s) and period
3 starts at 1649.0 s (left of that two heavy lines run in parallel; the short
left one is the radiometer-derived line).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from c108_digitize_common import (affine, curve_point, dark, dump, intersect, line_fit,
                                  load_page, scales, to_data, track_heavy, PDFS, DPI)

KEY = 'cauchon1967'
PAGE_FIG5, PAGE_FIG15 = 60, 70


def block(im, t_lines, y_lines, t_orient, band, longest, pad=20):
    """Local affine calibration. t_lines / y_lines: [(data value, approx px)].
    t_orient: 'v' if constant-time lines are vertical on the page image."""
    y_orient = 'h' if t_orient == 'v' else 'v'

    def span(lines):
        px = [p for _, p in lines]
        return (min(px) - pad, max(px) + pad)

    tf = [(t, line_fit(im, t_orient, p, span(y_lines), band, longest=longest)) for t, p in t_lines]
    yf = [(y, line_fit(im, y_orient, p, span(t_lines), band, longest=longest)) for y, p in y_lines]
    px, data = [], []
    for t, f in tf:
        for y, g in yf:
            v, h = (f, g) if t_orient == 'v' else (g, f)
            px.append(intersect(v, h))
            data.append((t, y))
    coef, res = affine(px, data)
    return dict(
        coef=coef,
        points=[[round(c, 2), round(r, 2), t, y] for (c, r), (t, y) in zip(px, data)],
        max_residual=[float(abs(res[:, 0]).max()), float(abs(res[:, 1]).max())],
        px_per_unit=list(scales(coef)),
        grid_line_samples=min(n for _, (_, _, n) in tf + yf),
    )


def sample(track, blk, along, targets, transposed, decimals, tol):
    """Sample a tracked curve at fixed values of data coordinate `along`
    (0 = time, 1 = the other axis). track: {u: v}; page (col, row) = (u, v),
    or (v, u) if transposed. The reported sampling coordinate is that of the
    tracked column used, within `tol` of the target."""
    coef = blk['coef']
    measured = 1 - along
    ppu = blk['px_per_unit'][measured]
    res = blk['max_residual']

    def page(u, v):
        return (v, u) if transposed else (u, v)

    keys = sorted(track)
    data_at = {k: to_data(coef, *page(k, track[k]))[along] for k in keys}
    pts, used = [], set()
    for target in targets:
        # the tracked column (or row) whose centre lies nearest the target value;
        # skipped if it is more than `tol` away (a gap in the track there)
        u = min(keys, key=lambda k: abs(data_at[k] - target))
        if abs(data_at[u] - target) > tol or u in used:
            continue
        used.add(u)
        a, b = curve_point(track, u)
        if not (np.isfinite(a) and np.isfinite(b)):
            continue
        dA, dB = to_data(coef, *page(u, a)), to_data(coef, *page(u, b))
        u_meas = res[measured] + max(2.0, abs(a - b)) / ppu
        p = {'page_A': [float(x) for x in page(u, round(a, 1))],
             'page_B': [float(x) for x in page(u, round(b, 2))]}
        vals = [round(float(dB[0]), 3), round(float(dB[1]), decimals)]
        unc = [round(res[0], 3), round(res[1], decimals)]
        unc[measured] = round(u_meas, 3 if measured == 0 else decimals)
        p.update(t_s=vals[0], value=vals[1], u_t_s=unc[0], u_value=unc[1],
                 A_minus_B=round(float(dA[measured] - dB[measured]), 4))
        pts.append(p)
    return pts


def frange(a, b, step):
    n = int(round((b - a) / step))
    return [round(a + i * step, 4) for i in range(n + 1)]


def calib_out(blk):
    out = dict(blk)
    out.pop('coef')
    out['max_residual'] = [round(x, 4) for x in out['max_residual']]
    out['px_per_unit'] = [round(x, 2) for x in out['px_per_unit']]
    return out


def fig15(pdf):
    im = dark(load_page(pdf, KEY, PAGE_FIG15))
    V = [(1627 + i, 578.5 + 125.8 * i) for i in range(29)]
    H = [(50 * j, 4655 - 125.9 * j) for j in range(31)]

    def blk(tr, qr):
        return block(im, [(t, c) for t, c in V if tr[0] <= t <= tr[1]],
                     [(q, r) for q, r in H if qr[0] <= q <= qr[1]], 'v', band=14, longest=False)

    blocks = {'P1': blk((1627, 1640), (0, 600)), 'P2': blk((1642, 1646), (900, 1200)),
              'P3': blk((1648, 1655), (0, 750))}

    def col(t):
        return int(round(578.5 + 125.8 * (t - 1627)))

    # (id, block, seed col, seed row, first col, last col, sample times)
    runs = [
        ('P1a', 'P1', 1300, 4356, col(1627.6), col(1635.3), frange(1628.25, 1634.75, 0.5)),
        ('P1b', 'P1', 1962, 3522, col(1636.7), col(1639.3), frange(1637.25, 1638.75, 0.5)),
        ('P2', 'P2', 2717, 1830, col(1642.9), col(1645.3), frange(1643.125, 1645.125, 0.25)),
        ('P3', 'P3', 3597, 3660, col(1648.95), col(1654.8), frange(1649.25, 1654.75, 0.5)),
    ]
    curves = []
    for cid, bid, c0, r0, lo, hi, times in runs:
        tr = track_heavy(im, c0, r0, lo, hi, min_len=9, max_len=80)
        curves.append(dict(id=cid, block=bid, seed=[c0, r0], tracked_columns=[min(tr), max(tr)],
                           sampled='t_s', points=sample(tr, blocks[bid], 0, times, False, 1, tol=0.05)))
    return dict(page=PAGE_FIG15, report_page=67, units=['s', 'W/cm^2'], value='q_total_W_per_cm2',
                calibration={k: calib_out(v) for k, v in blocks.items()}, curves=curves)


def fig5(pdf):
    im = dark(load_page(pdf, KEY, PAGE_FIG5))
    # heavy odd-second time lines (page rows) and decade lines (page columns)
    T = {1627: 5290, 1629: 4942.6, 1631: 4592.4, 1633: 4241.7, 1635: 3893.8, 1637: 3545.9,
         1639: 3198.1, 1641: 2849, 1643: 2500.3, 1645: 2154, 1647: 1806, 1649: 1457, 1651: 1107.8}
    D = {3: 333, 2: 1200, 1: 2066, 0: 2926, -1: 3798}

    def blk(ts, ds):
        return block(im, [(t, T[t]) for t in ts], [(d, D[d]) for d in ds], 'h', band=12, longest=True)

    blocks = {'P1': blk([1629, 1631, 1633, 1635, 1637, 1639], [-1, 0, 1, 2]),
              'P2': blk([1641, 1643, 1645], [1, 2, 3]),
              'P3': blk([1647, 1649, 1651], [0, 1, 2])}
    curves = []
    # period 1: track along the q axis (page columns), sample at fixed log10 q
    tr = track_heavy(im, 3618, 4513, 1600, 3760, min_len=12, max_len=70)
    curves.append(dict(id='P1', block='P1', seed=[3618, 4513], tracked_columns=[min(tr), max(tr)],
                       sampled='log10_q', points=sample(tr, blocks['P1'], 1, frange(-0.9, 1.45, 0.05), False, 4, tol=0.01)))
    # period 2: short mark at ~300 W/cm^2; track along time on the transposed page
    trT = track_heavy(im.T, 2550, 755, 2470, 2630, min_len=14, max_len=60)
    curves.append(dict(id='P2', block='P2', seed=[755, 2550], tracked_rows=[min(trT), max(trT)],
                       sampled='t_s', points=sample(trT, blocks['P2'], 0, frange(1642.5, 1642.9, 0.05), True, 4, tol=0.02)))
    # period 3: short line from ~30 to ~20 W/cm^2
    tr3 = track_heavy(im, 1700, 1575, 1630, 1772, min_len=12, max_len=70)
    curves.append(dict(id='P3', block='P3', seed=[1700, 1575], tracked_columns=[min(tr3), max(tr3)],
                       sampled='log10_q', points=sample(tr3, blocks['P3'], 1, frange(1.30, 1.48, 0.02), False, 4, tol=0.005)))
    return dict(page=PAGE_FIG5, report_page=57, units=['s', 'log10(W/cm^2)'], value='log10_q_rad_W_per_cm2',
                calibration={k: calib_out(v) for k, v in blocks.items()}, curves=curves)


def main(pdf):
    dump(dict(source=KEY, pdf_sha256=PDFS[KEY]['sha256'], dpi=DPI, fig5=fig5(pdf), fig15=fig15(pdf)))


if __name__ == '__main__':
    main(sys.argv[1])
