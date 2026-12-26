"""C107 part 2a, set H: NASA/TM-1999-209357 (HL-20, Mach 9.94, air), read under ruling 51.

  figures 9(d), 10(d)  C_m with one body flap (left) at several angles; clean grids
  figure 7(a), (b)     C_N and C_m of the elevons. The report doubled one-side
                       increments. No grid lines, only ticks, unevenly drawn, so the
                       tick residual is large and enters every error. The top tick
                       of (b) is printed 1.0; the spacing shows it means 0.01.
The report plots no C_A increments, and figures 8 to 10 (a) to (c) are lateral.

Figure 7 draws seven markers on top of each other. Each outline is placed by eye and
fitted by its darkest position; the error is the largest vertical distance to any
position (up to REACH_PX away) scoring within PLATEAU of the best one, plus ORIGIN_PX for the unknown plot
origin of the marker (the legend rows put it about two thirds down the unsymmetric
markers). No marker is dropped for being overlapped: its error is larger instead.

Usage: python3 -I tools/c107_digitize_hl20.py <folder with <ntrs id>.pdf>
"""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from c107_digitize_common import DARK_BELOW, LEAST_PX, calibrate, fit_outline, lines, load, read_marker, seeds  # noqa: E402

SOURCE = dict(ntrs='19990117251', sha256='6a4a7e47f1f5933c7860794757fb67f9a3d73eaab223cae1519ffbd32071d827')
ORIGIN_PX = 2.0
GRID = {
    '9d': dict(pdf_page=39, page=35, figure='9(d)', cols=lines(938.6, 195, 6, 20, 4), rows=lines(443.6, 231.4, 9, 0.02, -0.01, skip=(0, 2)), at=(1900, 1000)),
    '10d': dict(pdf_page=43, page=39, figure='10(d)', cols=lines(938.6, 195, 6, 20, 4), rows=lines(457.5, 231.4, 9, 0.02, -0.01, skip=(0, 2)), at=(1900, 1000)),
}
FIGURE_7 = dict(pdf_page=32, page=28)
SCALE = 15 / 7  # the starting pixels were read from a copy reduced by this factor
SERIES = [
    ('9d', 0, 'circle', 14, '1636,381 1687,427 1734,470 1782,509 1830,559 1876,601 1925,636 1971,660 2020,706 2068,740 2115,776'),
    ('9d', 10, 'square', 12, '1638,403 1687,451 1734,505 1782,541 1830,594 1876,641 1925,677 1971,716 2020,758 2068,788 2115,825'),
    ('9d', 20, 'diamond', 17, '1638,427 1687,479 1734,529 1782,592 1829,637 1876,682 1925,725 1972,761 2020,808 2068,851 2117,872'),
    ('10d', 0, 'circle', 14, '1636,388 1687,434 1734,477 1782,516 1830,566 1876,608 1925,643 1971,666 2020,713 2068,747 2115,783'),
    ('10d', 15, 'square', 12, '1639,411 1687,466 1734,515 1782,568 1829,612 1876,659 1925,698 1972,741 2020,772 2067,819 2116,847'),
    ('10d', 30, 'diamond', 17, '1638,465 1687,532 1734,595 1782,647 1830,703 1877,749 1925,786 1972,831 2020,870 2068,895 2116,923'),
]
# figure 7: ticks (pixel, value) on the 300 dpi page
TICKS_X = [(806.5, 20), (1031.5, 24), (1247, 28), (1465.5, 32), (1685, 36), (1905, 40), (2120, 44)]
TICKS_N = [(343.5, 1.0), (558.5, 0.8), (774.5, 0.6), (989.5, 0.4), (1202, 0.2), (1425, 0.0)]
TICKS_M = [(1527, 0.01), (1753.5, 0.0), (1954.5, -0.01), (2169, -0.02), (2381, -0.03), (2608, -0.04)]


def arc(cx, cy, r, a0, a1, n=60):
    t = np.radians(np.linspace(a0, a1, n))
    return list(zip(cx + r * np.cos(t), cy + r * np.sin(t)))


# outlines about the centre of their box, and the height of the plot origin below it
SHAPES = {
    0: (arc(0, 0, 15.5, 0, 360), 0.0),
    -10: ([(-13, -13), (13, -13), (13, 13), (-13, 13), (-13, -13)], 0.0),
    -20: ([(0, -18), (18, 0), (0, 18), (-18, 0), (0, -18)], 0.0),
    -40: ([(0, -14), (18, 14), (-18, 14), (0, -14)], 5.0),
    10: ([(-16, -16), (16, 16), (-16, 16), (-16, -16)], 8.7),
    20: (arc(-13, 13, 26, -90, 0) + [(-13, 13), (-13, -13)], 4.7),
    40: ([(-13, 15)] + arc(0, -2, 13, 180, 360) + [(13, 15), (-13, 15)], 5.0),
}


def tick_fit(ticks):
    a = np.array(ticks, float)
    k = np.polyfit(a[:, 0], a[:, 1], 1)
    return k, float(np.abs(a[:, 1] - np.polyval(k, a[:, 0])).max())


def read_grids(folder):
    out, cals, pages = [], {}, {}
    for key, g in GRID.items():
        im = load(folder, SOURCE, g['pdf_page']) < DARK_BELOW
        pages[key], cals[key] = im, calibrate(im, g['cols'], g['rows'], *g['at'])
    for key, angle, kind, size, text in SERIES:
        for col, row in seeds(text):
            m = read_marker(pages[key], cals[key], kind, col * SCALE - 2550, row * SCALE, size, 5)
            out.append(dict(set='H', figure=key, case=angle, coefficient='Cm', alpha=m['x'], alpha_error=m['dx'], value=m['y'], value_error=m['dy'],
                            px=m['px'], score=m['score'], kind=kind, size=size))
    return out, cals


def third(text, origin):
    """Starting pixels read from a copy enlarged three times: {column number: (x, y)}."""
    return {int(k): (origin[0] + float(x) / 3, origin[1] + float(y) / 3) for k, x, y in (t.split(',') for t in text.split())}


LEFT, RIGHT = (800, 1590), (1370, 1990)
# figure 7(b): column number, x, y of the box centre. At column 1 two circles are drawn
# (C_m near +0.002 and near -0.0006); which one is 0 deg cannot be told, so none is read.
MOMENT = {
    -40: {**third('1,104,99 2,466,275 3,819,600 4,1147,892 5,1493,1137', LEFT), **third('6,97,180 7,455,315 8,806,615 9,1158,705 10,1479,878 11,1817,1160', RIGHT)},
    -20: {**third('1,108,150 2,466,360 3,799,680 4,1148,908 5,1492,1163', LEFT), **third('6,105,135 7,462,447 8,803,640 9,1149,815 10,1496,973 11,1817,1163', RIGHT)},
    -10: {**third('1,97,200 2,470,493 3,795,680 4,1157,1132 5,1515,1217', LEFT), **third('6,116,222 7,461,436 8,791,743 9,1153,891 10,1469,1051 11,1827,1283', RIGHT)},
    0: {**third('2,467,505 3,791,741 4,1137,990 5,1494,1294', LEFT), **third('6,98,322 7,449,560 8,785,697 9,1158,978 10,1476,1177 11,1823,1385', RIGHT)},
    10: {**third('1,131,268 2,488,490 3,805,762 4,1173,1120 5,1507,1350', LEFT), **third('6,97,379 7,462,541 8,801,859 9,1168,882 10,1493,1278 11,1839,1399', RIGHT)},
    20: {**third('1,110,358 2,470,628 3,820,963 4,1168,1213 5,1496,1386', LEFT), **third('6,100,380 7,474,722 8,799,901 9,1155,1017 10,1486,1260 11,1834,1380', RIGHT)},
    40: {**third('1,107,552 2,462,652 3,809,992 4,1151,1241 5,1495,1405', LEFT), **third('6,80,378 7,445,562 8,797,925 9,1152,982 10,1470,1264 11,1818,1295', RIGHT)},
}
AMBIGUOUS = [dict(figure='7(b)', case=0, column=1, reason='two circles are drawn at this angle of attack; which one is 0 deg cannot be told')]


def fifth(text):
    """Figure 7(a): starting pixels of one marker from tiles enlarged five times."""
    xs, ys = [391, 449, 502, 556, 609, 660, 716, 770, 824, 875, 931], [513, 487, 459, 433, 398, 366, 333, 298, 262, 232, 197]
    out = {}
    for k, x, y in (t.split(',') for t in text.split()):
        i = int(k) - 1
        out[i + 1] = (int(xs[i] * 2.1429) - 32 + (float(x) - 330 * (i % 6)) / 5, int(ys[i] * 2.1429) - 42 + (float(y) - 430 * (i // 6)) / 5)
    return out


FORCE = {
    20: fifth('1,172,110 2,490,155 3,840,160 4,1152,130 5,1495,125 6,1815,140 7,175,567 8,495,573 9,842,593 10,1137,567 11,1490,583'),
    -40: fifth('1,176,270 2,487,208 3,837,202 4,1138,190 5,1490,235 6,1808,253 7,160,683 8,480,683 9,820,703 10,1155,673 11,1475,693'),
    10: fifth('1,180,185 2,508,230 3,863,230 4,1162,215 5,1495,220 6,1815,235 7,170,657 8,490,663 9,830,683 10,1160,653 11,1480,673'),
    -10: fifth('1,160,182 2,500,200 3,850,200 4,1140,180 5,1475,195 6,1805,210 7,150,625 8,475,640 9,820,660 10,1150,625 11,1470,650'),
    0: fifth('1,180,190 2,480,210 3,808,160 4,1150,185 5,1475,200 6,1800,215 7,150,635 8,470,650 9,815,665 10,1145,640 11,1462,660'),
    -20: fifth('1,170,257 2,505,210 3,855,210 4,1155,185 5,1487,205 6,1820,215 7,165,635 8,490,650 9,840,660 10,1160,640 11,1487,658'),
    40: fifth('1,170,190 2,490,210 3,840,210 4,1150,195 5,1480,215 6,1805,235 7,155,645 8,480,660 9,820,680 10,1150,650 11,1470,670'),
}


def read_figure7(folder):
    im = load(folder, SOURCE, FIGURE_7['pdf_page']) < DARK_BELOW
    (kx, ex), (kn, en), (km, em) = tick_fit(TICKS_X), tick_fit(TICKS_N), tick_fit(TICKS_M)
    out, unreadable = [], [dict(a) for a in AMBIGUOUS]
    for figure, name, table, k, e in (('7(a)', 'CN', FORCE, kn, en), ('7(b)', 'Cm', MOMENT, km, em)):
        for angle, places in table.items():
            points, below = SHAPES[angle]
            for column, (x0, y0) in sorted(places.items()):
                score, x, y, spread = fit_outline(im, x0, y0, points, 5)
                px = max(LEAST_PX, spread) + ORIGIN_PX
                out.append(dict(set='H', figure=figure, case=angle, coefficient=name, column=column, alpha=float(np.polyval(kx, x)), alpha_error=ex + 4 * abs(kx[0]),
                                value=float(np.polyval(k, y + below)), value_error=e + px * abs(k[0]), px=[float(x), float(y)], score=float(score), kind='outline', size=angle))
    fit = dict(x=[*map(float, kx), ex], CN=[*map(float, kn), en], Cm=[*map(float, km), em])
    return out, unreadable, fit


if __name__ == '__main__':
    points, cals = read_grids(sys.argv[1])
    more, unreadable, fit = read_figure7(sys.argv[1])
    points += more
    print(fit, *unreadable, sep='\n', file=sys.stderr)
    for k, c in cals.items():
        print(k, c['residual'], c['scale'], file=sys.stderr)
    print(json.dumps(points, indent=0))
