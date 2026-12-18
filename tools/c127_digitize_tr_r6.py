"""C127 (D-89): digitize NASA TR R-6 Figs. 8(b)-(e), distance from the jet exit to the
Riemann wave (Mach disk) or to the focal point of the intersecting shock pattern,
l/d_j against p_j/p_inf, for the supersonic nozzles M_j = 1.50, 2.00, 2.50, 3.00.

Usage: python3 -I tools/c127_digitize_tr_r6.py <path to 19980228067.pdf>  > out.json
The method and the uncertainty rule are in tools/c127_digitize_common.py. Everything
read by eye is in CONFIG below: the nominal grid, the legend boxes, every marker's
kind and seed pixel, the markers left out and why, the stacked-symbol boxes and the
curve start points. Pixels are those of the page's own scan (Fig. 8(c) after a
90 deg clockwise turn).
"""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import c127_digitize_common as cm  # noqa: E402

THETA = {'circle': 0, 'square': 5, 'diamond': 10, 'tri': 15, 'rtri': 20}
KINDS = list(THETA)


def grid(c0, dc, nc, r0, dr, nr, xmax):
    cols = [c0 + k * dc for k in range(nc)]
    rows = [r0 + k * dr for k in range(nr)]
    return cols, [k * xmax / (nc - 1) for k in range(nc)], rows, [12.0 - 0.5 * k for k in range(nr)]


def seeds(text):
    """'id kind col row [note]' per line."""
    out = []
    for line in text.strip().splitlines():
        f = line.split(None, 4)
        out.append({'id': f[0], 'kind': f[1], 'seed': [int(f[2]), int(f[3])], 'note': f[4] if len(f) > 4 else ''})
    return out


IN_STACK = 'in stack'
CONFIG = {
    'b': dict(
        figure='8(b)', page=83, pdf_page=89, rotate_cw=False, M_j=1.50,
        grid=grid(511.4, 64.47, 39, 450.1, 64.25, 25, 38),
        legend={'circle': [566, 591, 1256, 1281], 'square': [625, 649, 1259, 1283], 'diamond': [670, 701, 1256, 1286],
                'tri': [717, 739, 1256, 1279], 'rtri': [766, 792, 1261, 1286]},
        seeds=seeds(f"""
01 circle 716 1715
02 circle 670 1754 {IN_STACK}, partly overlapped
03 circle 648 1772 {IN_STACK}, partly overlapped
04 circle 632 1783 {IN_STACK}, partly overlapped
05 square 735 1705
06 diamond 736 1720 partly overlapped
07 tri 753 1702
08 square 755 1712 partly overlapped
09 circle 769 1678
10 square 818 1655
12 circle 844 1629
13 circle 897 1602
14 tri 962 1588
15 square 965 1573
16 rtri 1013 1572
17 diamond 1027 1548
18 rtri 1502 1408
19 square 1642 1377
20 tri 1684 1348
21 diamond 1802 1315
22 rtri 1830 1307
23 tri 1884 1296
24 circle 1924 1275
25 circle 1950 1277 partly overlapped
26 rtri 2164 1200
27 circle 2222 1211
28 diamond 2232 1247
29 tri 2341 1195
30 diamond 2865 1110
"""),
        excluded=[{'id': '11', 'seed': [818, 1672], 'reason': 'ambiguous_shape',
                   'note': 'partly hidden under marker 10; square or diamond cannot be told'}],
        clusters=[{'pj_over_pinf': [0.6, 2.7], 'l_over_dj': [0.0, 2.0],
                   'note': 'overlapping symbols; only the markers noted "in stack" could be read'}],
        starts=[{'start': [2945, 1071.5], 'dir': [1, -0.2]}, {'start': [2945, 1071.5], 'dir': [-1, 0.2]},
                {'start': [1750, 1321.5], 'dir': [1, -0.28]}, {'start': [1750, 1321.5], 'dir': [-1, 0.28]},
                {'start': [1290, 1457.5], 'dir': [1, -0.32]}, {'start': [1290, 1457.5], 'dir': [-1, 0.32]}]),
    'c': dict(
        figure='8(c)', page=84, pdf_page=90, rotate_cw=True, M_j=2.00,
        grid=grid(553.1, 64.48, 39, 596.0, 64.36, 25, 38),
        legend={'circle': [692, 718, 1309, 1336], 'square': [743, 769, 1308, 1333], 'diamond': [790, 823, 1306, 1338],
                'tri': [846, 871, 1309, 1334], 'rtri': [896, 924, 1315, 1342]},
        seeds=seeds(f"""
01 rtri 677 1902 {IN_STACK}
02 circle 675 1841 {IN_STACK}
03 circle 700 1816 {IN_STACK}
04 diamond 702 1840 {IN_STACK}
05 rtri 705 1860 {IN_STACK}
06 circle 726 1786 {IN_STACK}
07 square 727 1798 {IN_STACK}
08 circle 756 1761 {IN_STACK}
09 rtri 760 1797 {IN_STACK}
10 circle 805 1709 {IN_STACK}
11 tri 1002 1611
12 rtri 1017 1612
13 circle 1028 1568
14 square 1032 1581
15 diamond 1136 1532
16 tri 1173 1511
17 circle 1180 1486
18 rtri 1224 1509
19 square 1232 1465
20 diamond 1424 1412
21 circle 1500 1347
22 square 1630 1305
23 diamond 1678 1316
24 rtri 1687 1340
25 tri 1709 1301
"""),
        excluded=[],
        clusters=[{'pj_over_pinf': [0.4, 4.2], 'l_over_dj': [0.0, 3.4],
                   'note': 'stacked, overlapping symbols; only the markers noted "in stack" could be read'}],
        starts=[{'start': [1700, 1284], 'dir': [1, -0.4]}, {'start': [1700, 1284], 'dir': [-1, 0.4]}]),
    'd': dict(
        figure='8(d)', page=85, pdf_page=91, rotate_cw=False, M_j=2.50,
        grid=grid(565.7, 64.31, 17, 478.0, 64.33, 25, 16),
        legend={'circle': [631, 656, 1315, 1342], 'square': [679, 704, 1314, 1340], 'diamond': [727, 759, 1311, 1343],
                'tri': [784, 807, 1316, 1341], 'rtri': [831, 859, 1319, 1345]},
        seeds=seeds(f"""
01 circle 594 1970 {IN_STACK}
02 circle 602 1942 {IN_STACK}, partly overlapped
03 circle 832 1469
05 rtri 832 1520
06 circle 981 1344
07 square 980 1358 partly overlapped
09 rtri 975 1399
10 rtri 1230 1237
11 square 1434 1105
12 tri 1476 1129
13 diamond 1522 1114 overlapped by another symbol
14 circle 1551 1080
"""),
        excluded=[{'id': '04', 'seed': [830, 1493], 'reason': 'ambiguous_shape',
                   'note': 'partly overlapped; the outline does not match one legend symbol'},
                  {'id': '08', 'seed': [966, 1371], 'reason': 'ambiguous_shape',
                   'note': 'partly overlapped; the outline does not match one legend symbol'}],
        clusters=[{'pj_over_pinf': [0.2, 2.1], 'l_over_dj': [0.3, 2.9],
                   'note': 'stacked, overlapping open and semiopen symbols; only the markers noted "in stack" could be read'}],
        starts=[{'start': [1350, 1154.5], 'dir': [1, -0.43]}, {'start': [1350, 1154.5], 'dir': [-1, 0.43]},
                {'start': [758, 1560], 'dir': [0.8, -1]}, {'start': [758, 1560], 'dir': [-0.8, 1]}]),
    'e': dict(
        figure='8(e)', page=85, pdf_page=91, rotate_cw=False, M_j=3.00,
        grid=grid(1982.0, 64.73, 17, 482.5, 64.25, 25, 16),
        legend={'circle': [631, 656, 1315, 1342], 'square': [679, 704, 1314, 1340], 'diamond': [727, 759, 1311, 1343],
                'tri': [784, 807, 1316, 1341], 'rtri': [831, 859, 1319, 1345]},
        seeds=seeds("""
01 circle 2154 1476
02 square 2158 1488 partly overlapped
03 tri 2148 1527
05 tri 2297 1333
06 circle 2328 1257
07 square 2313 1274
08 diamond 2328 1294
09 rtri 2330 1364
"""),
        excluded=[{'id': '04', 'seed': [2160, 1538], 'reason': 'ambiguous_shape',
                   'note': 'partly overlapped; the outline does not match one legend symbol'},
                  {'id': '10', 'seed': [2156, 1497], 'reason': 'ambiguous_shape',
                   'note': 'lower half of a symbol (probably a diamond) under markers 01 and 02; its centre cannot be placed'}],
        clusters=[{'pj_over_pinf': [0.0, 2.1], 'l_over_dj': [0.5, 3.6],
                   'note': 'stacked, overlapping open and semiopen symbols; not resolvable'}],
        starts=[{'start': [2280, 1300], 'dir': [1, -0.77]}, {'start': [2280, 1300], 'dir': [-1, 0.77]}]),
}
DISC_PX = 17


def run_panel(a, name, cfg):
    cols, xvals, rows, yvals = cfg['grid']
    aff = cm.calibrate(a, cols, xvals, rows, yvals)
    u = cm.uncertainty(aff)
    tmpl = {k: cm.legend_template(a, b) for k in KINDS for b in [cfg['legend'][k]]}
    markers = []
    for s in cfg['seeds']:
        score, cx, cy, inside, bx, by = cm.fit_marker(a, tmpl[s['kind']], *s['seed'])
        x, y = cm.to_data(aff, cx, cy)
        um = cm.marker_uncertainty(aff, (cx, cy), (bx, by))
        markers.append({'id': s['id'], 'kind': s['kind'], 'theta_N_deg': THETA[s['kind']], 'seed_px': s['seed'],
                        'px': [cx, cy], 'px_B': [bx, by], 'outline_score': round(score, 3), 'inside_dark': round(inside, 3),
                        'pj_over_pinf': round(x, 3), 'l_over_dj': round(y, 3),
                        'u_pj_over_pinf': round(um[0], 3), 'u_l_over_dj': round(um[1], 3), 'note': s['note']})
    inv = lambda x, y: tuple(np.linalg.solve(aff['coef'][:2, :].T, np.array([x, y]) - aff['coef'][2]))  # noqa: E731
    boxes = []
    for c in cfg['clusters']:
        corners = [inv(x, y) for x in c['pj_over_pinf'] for y in c['l_over_dj']]
        boxes.append((min(p[0] for p in corners), min(p[1] for p in corners), max(p[0] for p in corners), max(p[1] for p in corners)))

    def stop(col, row):
        x, y = cm.to_data(aff, col, row)
        if x < 0 or x > xvals[-1] - 0.02 or y < 0 or y > 12:
            return True
        return any(b[0] <= col <= b[2] and b[1] <= row <= b[3] for b in boxes)
    discs = [(m['px'][0], m['px'][1], DISC_PX) for m in markers] + [(x['seed'][0], x['seed'][1], DISC_PX) for x in cfg['excluded']]
    samples = set()
    for s in cfg['starts']:
        samples.update(cm.trace_curve(a, s['start'], s['dir'], cols, rows, discs, stop))
    curve = []
    for col, row in sorted(samples):
        x, y = cm.to_data(aff, col, row)
        curve.append([round(x, 4), round(y, 4), col, row])
    curve.sort()
    return {
        'figure': cfg['figure'], 'page': cfg['page'], 'pdf_page': cfg['pdf_page'], 'rotate_cw': cfg['rotate_cw'], 'M_j': cfg['M_j'],
        'calibration': {'points': aff['points'], 'max_abs_residual': [round(v, 5) for v in aff['resid']],
                        'px_per_unit': [round(v, 4) for v in aff['scale']],
                        'line_fit_max_px': [round(v, 2) for v in aff['line_fit_max_px']], 'line_samples': aff['line_samples']},
        'uncertainty': [round(v, 4) for v in u],
        'legend_boxes': cfg['legend'], 'markers': markers, 'excluded': cfg['excluded'], 'clusters': cfg['clusters'],
        'curve_starts': cfg['starts'], 'curve_disc_px': DISC_PX, 'curve': curve}



def main():
    pdf = sys.argv[1]
    nbytes = cm.check_pdf(pdf)
    out = {'pdf_bytes': nbytes, 'panels': {}}
    pages = {}
    for name, cfg in CONFIG.items():
        key = (cfg['pdf_page'], cfg['rotate_cw'])
        if key not in pages:
            pages[key] = cm.load_page(pdf, *key)
        out['panels'][name] = run_panel(pages[key], name, cfg)
    json.dump(out, sys.stdout, indent=1)


if __name__ == '__main__':
    main()
