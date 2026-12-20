"""Digitize STS-5 flight temperatures and trajectory from Gong, Ko, Quinn &
Richards, NASA TM-88278 (November 1987), NTRS 19880002647:
  fig. 2      (report p. 17, PDF page 19): STS-5 reentry trajectory, flight data:
              altitude (circles, ft), velocity (squares, ft/sec), angle of
              attack (diamonds, deg) against reentry time (s); three value
              axes side by side, ticks at the same heights;
  fig. 17(b)  (report p. 37, PDF page 39, upper plot): TPS lower surface,
              WS328 bay 1, measurement V07T9705 (flight), deg F;
  fig. 17(f)  (report p. 39, PDF page 41, upper plot): TPS lower surface,
              WS328 bay 3, measurement V07T9704 (flight), deg F;
  fig. 20(a)  (report p. 43, PDF page 45, upper plot): TPS surface, FS877
              lower glove, measurement V09T9201 (flight), deg F;
  fig. 22(a)  (report p. 47, PDF page 49, upper plot): aluminium structure,
              WS134 lower glove, measurement V09T9205 (flight), deg F.
Only the flight-measured markers are read; the SPAR curves are not.

Usage: python -I tools/c132_digitize_gong1987.py <19880002647.pdf>  > gong1987.json

Calibration (all five plots): the left axis and the time axis are fitted as
straight lines; the calibration points are the origin (the axes' crossing,
taken as the labelled lower-left values) and the centres of the labelled
ticks where they leave their axis (c132_digitize_common.axes_calibration).
The touchdown line (1821 s) also leaves the time axis; it is not a tick and
is not given as one. Fig. 2: the affine map is fitted for (time, angle of
attack) on the angle-of-attack axis; the altitude and velocity axes are
mapped by a straight line from the angle-of-attack value that the same map
gives at each of their tick centres (their axes stand to the left of the
plot, so their ticks are read on their own axis lines); the largest residual
of that line goes into the uncertainty.

Markers (c132_digitize_common.find_markers / fit_marker): template score
above 0.6, one peak per 18 px, outside the legend box (a box per plot, given
below). Sizes (outer radius, half side, half diagonal) and stroke widths of
the fits: temperature circles 18-23 px, 4 px; trajectory circles 20-25 px,
5 px; squares 19-25 px, 6 px; diamonds 27-34 px, 6 px. Excluded, with no
value: (a) a marker whose fitted outline overlaps a neighbour's (centre
distance under the sum of the two sizes minus 2 px; for two different
shapes, under the larger size plus 8 px); (b) a marker that touches
something: more than 25 % of a ring 3-6 px outside its fitted outline dark
(the faired curve through a marker darkens about 10-20 %).
Fig. 2: peaks within 12 px are one marker (the strongest peak of any
template is kept); its shape is read from the outer end of its stroke along
the 4 axis and 4 diagonal directions (ratio of the medians: diamond 0.71,
circle 1, square 1.41; bounds 0.84 and 1.19); within 0.05 of a bound the
marker is ambiguous and excluded. A circle must also be white 4-8 px beyond
its outline in at least 2 of the 4 axis directions (a diamond's vertices
are not), or it is moved to the ambiguous list; an ambiguous marker still
counts as a neighbour for (a).

Chosen after looking (disclosed): the score threshold 0.6 (fig. 17(b) score
distribution: markers 0.74-0.99, everything else outside the legend at most
0.47); the shape reading of fig. 2, the touch rule (b) and its 25 % bound,
and the vertex test, all added after overlays of earlier runs showed
diamonds taken for circles and markers merged with neighbours; the fig.
20(a) legend box, widened after its legend circle was read as data; the
1600 s tick of fig. 2, dropped because a square covers it. The overlap rule
(a) was set before any value was read.

Uncertainty of a marker, per axis: max calibration residual + max(2 px,
|A - B|) / (px per unit).
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from c132_digitize_common import (axes_calibration, dark, dump, find_markers, fit_marker, frac, line_fit, load_page,
                                  outline, tick_centre, to_data, PDFS, DPI)

KEY = 'gong1987'
THRESHOLD = 0.6
TOUCH = 0.25
IM_CACHE = {}
# marker templates: (nominal size, size range of the fits, outline width), px at 600 dpi
SHAPE_TEMP = {'circle': (21, range(18, 24), 4)}
SHAPE_TRAJ = {'circle': (22, range(20, 26), 5), 'square': (22, range(19, 26), 6), 'diamond': (31, range(27, 35), 6)}

TIME_TICKS = [500, 1000, 1500, 2000, 2500, 3000]
TEMP = dict(
    fig17b=dict(page=39, report_page=37, measurement='V07T9705', origin=(0, 0),
                left=1340, bottom=2620, rows=(700, 2600), cols=(1400, 4100),
                x=[1801.5, 2254, 2700.5, 3154, 3612.5, 4064.5],
                y=[(500, 2167.5), (1000, 1711.5), (1500, 1257.5), (2000, 801.5)],
                box=(740, 2608, 1352, 4110), legend=[(700, 1110, 3000, 4300)]),
    fig17f=dict(page=41, report_page=39, measurement='V07T9704', origin=(0, 0),
                left=1349, bottom=2522, rows=(650, 2500), cols=(1400, 4100),
                x=[1796, 2251, 2694, 3153, 3608, 4063],
                y=[(500, 2073), (1000, 1620), (1500, 1162), (2000, 705)],
                box=(640, 2512, 1360, 4110), legend=[(600, 1010, 2950, 4300)]),
    fig20a=dict(page=45, report_page=43, measurement='V09T9201', origin=(0, 0),
                left=1338, bottom=2338, rows=(480, 2300), cols=(1400, 4100),
                x=[1793, 2246, 2691, 3149, 3607, 4061],
                y=[(500, 1886), (1000, 1428), (1500, 976.5), (2000, 524)],
                box=(460, 2330, 1350, 4110), legend=[(420, 830, 2850, 4300)]),
    fig22a=dict(page=49, report_page=47, measurement='V09T9205', origin=(0, -50),
                left=1337, bottom=2371, rows=(520, 2330), cols=(1400, 4100),
                x=[1794, 2240, 2682, 3134, 3588, 4042],
                y=[(0, 1931), (50, 1473), (100, 1019.5), (150, 566)],
                box=(500, 2362, 1345, 4100), legend=[(550, 1100, 1450, 2800)]),
)

TRAJ = dict(page=19, report_page=17, origin=(0, 0),
            aoa_axis=2030, alt_axis=1120, vel_axis=1580, bottom=2430, rows=(560, 2400), cols=(2080, 3600),
            x=[(400, 2330), (800, 2624), (1200, 2920), (2000, 3516)],
            rows_ticks=[(10, 2056), (20, 1680), (30, 1300), (40, 924), (50, 544)],
            box=(450, 2425, 2036, 3700), legend=[(550, 1000, 3450, 4600)])


def edge(im, c, r, ux, uy, start=8, stop=48):
    """Distance (px) from (c, r) to the end of the first dark run along (ux, uy)."""
    step = float(np.hypot(ux, uy))
    seen, gap, end = False, 0, 0.0
    for k in range(start, stop):
        d = k / step if step > 1 else k
        x, y = int(round(c + ux * d)), int(round(r + uy * d))
        on = im[y, x] > 0.5
        if on:
            seen, gap, end = True, 0, float(np.hypot(ux * d, uy * d))
        elif seen:
            gap += 1
            if gap > 1:
                break
    return end


def probe(im, c, r, rad=3):
    yy, xx = np.mgrid[-rad:rad + 1, -rad:rad + 1]
    m = xx * xx + yy * yy <= rad * rad
    return int(im[int(round(r)) + yy[m], int(round(c)) + xx[m]].mean() > 0.5)


def fit_all(im, peaks, shapes):
    IM_CACHE['im'] = im
    """peaks: [(kind, col, row, score)] -> fitted markers, overlapping ones flagged."""
    fits = []
    for kind, c, r, sc in peaks:
        _, sizes, w = shapes[kind]
        _, (ax, ay, asz) = fit_marker(im, kind, c, r, sizes, 'A', w=w)
        sb, (bx, by, bsz) = fit_marker(im, kind, c, r, sizes, 'B', w=w)
        fits.append(dict(kind=kind, seed=[c, r], peak_score=round(sc, 3), page_A=[ax, ay], size_A=asz,
                         page_B=[bx, by], size_B=bsz, score_B=round(sb, 3)))
    for f in fits:
        # Touch test: a ring 3-6 px outside the fitted outline is white but for
        # the faired curve through the marker; above TOUCH dark the marker
        # touches another marker, an axis or a label and is excluded (rule
        # and bound added after viewing the overlays).
        f['outside_dark'] = round(frac(IM_CACHE['im'], f['page_B'][0], f['page_B'][1],
                                       outline(f['kind'], f['size_B'] + 6, 3)), 3)
    for i, f in enumerate(fits):
        near = []
        for j, g in enumerate(fits):
            if j == i:
                continue
            d = np.hypot(g['page_B'][0] - f['page_B'][0], g['page_B'][1] - f['page_B'][1])
            lim = (f['size_B'] + g['size_B'] - 2) if g['kind'] == f['kind'] else max(f['size_B'], g['size_B']) + 8
            if d < lim:
                near.append(g['seed'])
        if near:
            f['overlaps'] = near
        if f['outside_dark'] > TOUCH:
            f['touches'] = True
    return fits


def values(f, coef, cal, ycols=None):
    sx, sy = cal['px_per_unit']
    rx, ry = cal['max_residual']
    (ax, ay), (bx, by) = f['page_A'], f['page_B']
    t, y = to_data(coef, bx, by)
    return dict(t_s=round(float(t), 2), value=round(float(y), 3),
                u_t_s=round(rx + max(2.0, abs(ax - bx)) / sx, 2),
                u_value=round(ry + max(2.0, abs(ay - by)) / sy, 3))


def temperature(pdf, name):
    cfg = TEMP[name]
    im = dark(load_page(pdf, KEY, cfg['page']))
    left = line_fit(im, 'v', cfg['left'], cfg['rows'], band=20)
    bottom = line_fit(im, 'h', cfg['bottom'], cfg['cols'], band=20)
    coef, cal = axes_calibration(im, left, bottom, list(zip(TIME_TICKS, cfg['x'])), cfg['y'], cfg['origin'])
    nom, _, w = SHAPE_TEMP['circle']
    peaks = [('circle',) + p for p in find_markers(im, cfg['box'], 'circle', nom, THRESHOLD, cfg['legend'], w=w)]
    fits = fit_all(im, peaks, SHAPE_TEMP)
    markers, excluded = [], []
    for f in sorted(fits, key=lambda f: f['page_B'][0]):
        if 'overlaps' in f or 'touches' in f:
            excluded.append(f)
            continue
        v = values(f, coef, cal)
        markers.append(dict(f, t_s=v['t_s'], temperature_F=round(v['value'], 1), u_t_s=v['u_t_s'],
                            u_temperature_F=round(v['u_value'], 2)))
    return dict(page=cfg['page'], report_page=cfg['report_page'], measurement=cfg['measurement'],
                units=['s', 'deg F'], axes=dict(left=list(left), bottom=list(bottom)), calibration=cal,
                box=list(cfg['box']), legend_mask=[list(m) for m in cfg['legend']],
                markers=markers, excluded_overlapping=excluded)


def trajectory(pdf):
    cfg = TRAJ
    im = dark(load_page(pdf, KEY, cfg['page']))
    aoa = line_fit(im, 'v', cfg['aoa_axis'], cfg['rows'], band=20)
    bottom = line_fit(im, 'h', cfg['bottom'], cfg['cols'], band=20)
    coef, cal = axes_calibration(im, aoa, bottom, cfg['x'], cfg['rows_ticks'], cfg['origin'])
    side = {}
    for name, col, scale in (('altitude', cfg['alt_axis'], 1e4), ('velocity', cfg['vel_axis'], 1e3)):
        ax_line = line_fit(im, 'v', col, cfg['rows'], band=20)
        pts = []
        for v, r in cfg['rows_ticks']:
            rr = tick_centre(im, 'y', ax_line, r, 1)
            if np.isfinite(rr):
                pts.append((float(to_data(coef, ax_line[0] + ax_line[1] * rr, rr)[1]), v * scale,
                            ax_line[0] + ax_line[1] * rr, rr))
        a = np.array([[p[0], 1.0] for p in pts])
        k, *_ = np.linalg.lstsq(a, np.array([p[1] for p in pts]), rcond=None)
        res = a @ k - np.array([p[1] for p in pts])
        side[name] = dict(axis=list(ax_line), ticks=[[round(p[2], 2), round(p[3], 2), round(p[0], 4), p[1]] for p in pts],
                          map=[float(k[0]), float(k[1])], max_residual=round(float(abs(res).max()), 3))
    peaks = []
    for kind, (nom, _, w) in SHAPE_TRAJ.items():
        peaks += [(kind,) + p for p in find_markers(im, cfg['box'], kind, nom, THRESHOLD, cfg['legend'], w=w)]
    # Each peak's shape is decided by the outer edge of its stroke (the score
    # of a circle inside a thick diamond is close to the diamond's own). From
    # the peak, walk out along the 4 axis and the 4 diagonal directions and
    # take where the first dark run ends (gaps of 1 px bridged). The ratio
    # R = median(diagonal ends) / median(axis ends) is 1/sqrt(2) = 0.71 for a
    # diamond, 1 for a circle and sqrt(2) = 1.41 for a square; the median of
    # four keeps a faired curve through the marker (at most two directions of
    # a family) from deciding. Bounds halfway (geometric) between the three:
    # R < 0.84 diamond, R > 1.19 square, else circle. A peak within 0.05 of a
    # bound is ambiguous and excluded (rule added after viewing the overlay).
    markers = []
    for p in sorted(peaks, key=lambda p: -p[3]):  # one marker, one peak (the strongest of any shape)
        if all(np.hypot(q[1] - p[1], q[2] - p[2]) > 12 for q in markers):
            markers.append(p)
    kept, ambiguous = [], []
    for _, c, r, sc in markers:
        ax = np.median([edge(im, c, r, ux, uy) for ux, uy in ((1, 0), (-1, 0), (0, 1), (0, -1))])
        dg = np.median([edge(im, c, r, ux, uy) for ux, uy in ((1, 1), (-1, 1), (1, -1), (-1, -1))])
        ratio = float(dg / ax) if ax > 0 else float('nan')
        if not np.isfinite(ratio) or min(abs(ratio - 0.84), abs(ratio - 1.19)) < 0.05:
            ambiguous.append(dict(seed=[c, r], peak_score=round(sc, 3), edge_ratio=round(ratio, 3)))
            continue
        best = 'diamond' if ratio < 0.84 else 'square' if ratio > 1.19 else 'circle'
        kept.append((best, c, r, sc, round(ratio, 3)))
    fits = fit_all(im, [p[:4] for p in kept], SHAPE_TRAJ)
    # Vertex test for circles: just outside a circle (size_B + 4 .. + 8 px
    # along the 4 axes) the page is white except where the faired curve
    # passes (at most two directions); a diamond's vertices make 3 or 4 of
    # them dark. A circle failing it is moved to the ambiguous list (rule
    # added after viewing the overlay).
    keep_fits, keep_kept = [], []
    for f, p in zip(fits, kept):
        if f['kind'] == 'circle':
            n = sum(any(probe(im, f['page_B'][0] + ux * d, f['page_B'][1] + uy * d, rad=2)
                        for d in range(f['size_B'] + 4, f['size_B'] + 9))
                    for ux, uy in ((1, 0), (-1, 0), (0, 1), (0, -1)))
            if n >= 3:
                ambiguous.append(dict(seed=f['seed'], peak_score=f['peak_score'], edge_ratio=p[4], vertex_probes=n))
                continue
        keep_fits.append(f)
        keep_kept.append(p)
    fits, kept = keep_fits, keep_kept
    big = max(v[0] for v in SHAPE_TRAJ.values())
    for f, p in zip(fits, kept):
        f['edge_ratio'] = p[4]
        # an excluded ambiguous marker still covers its neighbours
        near = [a['seed'] for a in ambiguous
                if np.hypot(a['seed'][0] - f['page_B'][0], a['seed'][1] - f['page_B'][1]) < max(f['size_B'], big) + 8]
        if near:
            f['overlaps'] = f.get('overlaps', []) + near
    series = {'circle': ('altitude', 'ft'), 'square': ('velocity', 'ft/sec'), 'diamond': ('angle_of_attack', 'deg')}
    out = {v[0]: dict(units=v[1], markers=[], excluded_overlapping=[]) for v in series.values()}
    sx, sy = cal['px_per_unit']
    rx, ry = cal['max_residual']
    for f in sorted(fits, key=lambda f: f['page_B'][0]):
        name, _ = series[f['kind']]
        if 'overlaps' in f or 'touches' in f:
            out[name]['excluded_overlapping'].append(f)
            continue
        v = values(f, coef, cal)
        if name == 'angle_of_attack':
            val, u = round(v['value'], 2), round(v['u_value'], 2)
        else:
            k1, k0 = side[name]['map']
            val = round(k0 + k1 * v['value'], 0)
            u = round(abs(k1) * v['u_value'] + side[name]['max_residual'], 0)
        out[name]['markers'].append(dict(f, t_s=v['t_s'], value=val, u_t_s=v['u_t_s'], u_value=u))
    return dict(page=cfg['page'], report_page=cfg['report_page'], units=['s', 'deg (angle-of-attack axis)'],
                axes=dict(angle_of_attack=list(aoa), bottom=list(bottom)), calibration=cal, side_axes=side,
                box=list(cfg['box']), legend_mask=[list(m) for m in cfg['legend']],
                excluded_ambiguous_shape=sorted(ambiguous, key=lambda i: i['seed'][0]), **out)


def main(pdf):
    out = dict(source=KEY, pdf_sha256=PDFS[KEY]['sha256'], dpi=DPI, threshold=THRESHOLD,
               shapes=dict(temperature={k: dict(nominal=v[0], sizes=[min(v[1]), max(v[1])], width=v[2])
                                        for k, v in SHAPE_TEMP.items()},
                           trajectory={k: dict(nominal=v[0], sizes=[min(v[1]), max(v[1])], width=v[2])
                                       for k, v in SHAPE_TRAJ.items()}))
    out['fig2'] = trajectory(pdf)
    for name in TEMP:
        out[name] = temperature(pdf, name)
    dump(out)


if __name__ == '__main__':
    main(sys.argv[1])
