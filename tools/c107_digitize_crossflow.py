"""Crossflow drag curves of NASA TR R-474 (NTRS 19770026166), figures 1, 2, 4 and 6: inputs of the formula of C107 part 2d,
not the measurements it is compared with.

  python3 -I tools/c107_digitize_crossflow.py FOLDER_WITH_PDF > data/reference/c107/crossflow.json

A place on each curve is given by eye on the 300 dpi page; the program moves it to the middle of the nearest dark line within
REACH_PX, along the value axis (`v`) or along the other axis where the curve is steep (`h`). The edge of a shaded band has no line
(`e`) and keeps the place given by eye. Error: grid residual plus 2 px for a line, 6 px for a band edge or where no line was found.
"""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import c107_digitize_common as dc  # noqa: E402

SOURCE = {'ntrs': '19770026166', 'sha256': 'ddab387548811ed386b885b77bef8432ee62e8f964399370277c0153c1c9f59b'}
VIEW = 3300 / 2184  # the places below were read on a page shown 2184 px high
REACH_PX, LINE_PX, EDGE_PX, THICKEST_PX = 8, 2.0, 6.0, 11

# upright page: column = 3299 - VIEW * y of the sideways page, row = VIEW * x
SIDEWAYS = {'fig1': 85, 'fig2': 86}
FIGURES = {
    'fig1': dict(cols=dc.lines(695, 198.5, 13, 0.0, 0.4), rows=dc.lines(1829, -200.5, 7, 0.0, 0.4), at=(1779, 1638)),
    'fig2': dict(cols=dc.lines(953, 710, 4, 4.0, 1.0), rows=dc.lines(1957, -214, 8, 0.0, 0.2), at=(1850, 1300)),
    'fig6': dict(page=88, cols=dc.lines(733, 167.2, 9, 0.0, 0.2), rows=dc.lines(2480, -168.4, 4, 0.6, 0.2), at=(2353, 942)),
}
# places "x,y" on the shown page, sideways for figures 1 and 2; one letter per place: v, h or e
CURVES = {
    'fig1 supersonic': ('fig1', 'v 690,1263 703,1230 717,1180 727,1140 738,1090 748,1010 755,935 761,850 767,770 771,690 774,620 777,520 780,440 784,300 788,170'),
    'fig1 transonic': ('fig1', 'v 703,1487 727,1460 735,1443 h 640,1431 580,1424 545,1420 v 508,1408 527,1400 566,1386 594,1372 632,1348 667,1322 697,1296'),
    'fig1 subcritical': ('fig1', 'v 812,1700 812,1660 805,1630 790,1592 775,1571 758,1560 738,1538 712,1520 690,1505'),
    'fig1 high Reynolds': ('fig1', 'v 800,1558 762,1530 730,1512 708,1500'),
    # black symbols; eta in figure 6 was derived with them. Symbol centres by eye
    'fig1 symbols': ('fig1', 'e 722,1526 693,1497 705,1463 692,1429 556,1397 616,1361 651,1331'),
    'fig2 low Reynolds': ('fig2', 'v 499,1552 470,1500 447,1456 443,1330 436,1180 431,1100 431,1000 h 447,960 487,940 530,900 600,868 700,840 800,822 1000,797'),
    'fig2 upper': ('fig2', 'e 1080,765 1052,680 1030,614 960,550 893,472 828,389 800,330 780,248 768,200 757,146'),
    'fig2 lower': ('fig2', 'e 1187,765 1187,700 1155,614 1100,550 1035,472 985,389 970,330 945,248 932,200 925,146'),
    'fig6 l/d 10': ('fig6', 'v 520,1596 580,1594 640,1588 680,1581 730,1566 780,1543'),
    'fig6 l/d 12': ('fig6', 'v 520,1586 580,1583 640,1576 680,1568 730,1553 780,1535'),
    'fig6 common': ('fig6', 'v 850,1500 890,1463 920,1434 945,1426 970,1428 h 990,1443 1010,1482 1027,1525 1037,1546 v 1060,1517 1080,1495 1110,1472 1140,1453 1180,1439 1220,1432 1260,1428 1330,1428'),
}
# fig. 4, circular cylinder, read from the markers on the straight printed grid of 0.1 and 2: length/diameter, value
FIGURE_4 = [[2, 0.565], [5, 0.615], [10, 0.68], [20, 0.757], [40, 0.82]]
FIGURE_4_ERROR = 0.015


def nearest_line(profile, centre):
    """Middle of the dark run nearest to `centre`, or None."""
    lo = int(round(centre)) - REACH_PX - THICKEST_PX
    dark = np.concatenate([[False], profile[lo:lo + 2 * (REACH_PX + THICKEST_PX) + 1], [False]])
    change = np.nonzero(np.diff(dark.astype(int)))[0]
    runs = [(a, b - 1) for a, b in zip(change[::2], change[1::2]) if 3 <= b - a <= THICKEST_PX]
    found = [lo + (a + b) / 2 for a, b in runs if abs(lo + (a + b) / 2 - centre) <= REACH_PX]
    return min(found, key=lambda p: abs(p - centre)) if found else None


def read_curve(im, cal, sideways, text):
    out, mode = [], 'v'
    for word in text.split():
        if word in 'vhe':
            mode = word
            continue
        x, y = (float(v) * VIEW for v in word.split(','))
        col, row = (3299 - y, x) if sideways else (x, y)
        found = None
        if mode == 'v':
            found = nearest_line(im[:, int(round(col))], row)
            row = row if found is None else found
        elif mode == 'h':
            found = nearest_line(im[int(round(row)), :], col)
            col = col if found is None else found
        value = dc.cm.to_data(cal['coef'], col, row)
        error = cal['residual'] + (LINE_PX if found is not None else EDGE_PX) / cal['scale']
        out.append([round(float(v), 4) for v in (*value, *error)] + [found is not None])
    return sorted(out)


def main(folder):
    pages, cals = {}, {}
    for key, f in FIGURES.items():
        pages[key] = dc.load(folder, SOURCE, SIDEWAYS.get(key) or f['page'], 3 if key in SIDEWAYS else 0) < dc.DARK_BELOW
        cals[key] = dc.calibrate(pages[key], f['cols'], f['rows'], *f['at'])
        print(key, 'grid residual', cals[key]['residual'], 'px per unit', cals[key]['scale'], file=sys.stderr)
    curves = {name: read_curve(pages[key], cals[key], key in SIDEWAYS, text) for name, (key, text) in CURVES.items()}
    curves['fig4 cylinder'] = [[x, y, 0.1, FIGURE_4_ERROR, False] for x, y in FIGURE_4]
    print(json.dumps({'source': 'NASA TR R-474, NTRS 19770026166, printed pages 75 to 78',
                      'columns': 'x, value, error of x, error of value, on a line; x is the crossflow Mach number, in fig. 2 the common logarithm of the '
                                 'crossflow Reynolds number, in fig. 4 length / diameter', 'curves': curves}, indent=1))


if __name__ == '__main__':
    main(sys.argv[1])
