"""C107 part 2a, set G: AIAA 2002-4408 (Mars lander, Mach 6, air), read under ruling 51.

In air the report plots only C_m, for the baseline (figure 8a) and flap 3 (figure 8b);
the other flaps and the C_N and C_A plots are in CF4 and are not used. The plots have
ticks but no grid. The scan is turned by about 0.7 degrees, so one affine map is fitted
to every numbered tick, placed by eye on an enlarged copy.

Usage: python3 -I tools/c107_digitize_lander.py <folder with <ntrs id>.pdf>
"""
import json
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import c132_digitize_common as cm  # noqa: E402
from c107_digitize_common import DARK_BELOW, LEAST_PX, fit_outline, load, seeds  # noqa: E402

SOURCE = dict(ntrs='20030005447', sha256='336849e966bee210a6bcb088519c7f8992dcc05b0494bd4ec9c61bc859f5134a')
PDF_PAGE, PAGE = 13, 11
DIAMOND = [(0, -7.5), (7.5, 0), (0, 7.5), (-7.5, 0), (0, -7.5)]
CM_TICKS, ALPHA_TICKS = (0.04, 0.02, 0.0, -0.02, -0.04, -0.06), (5, 10, 15, 20, 25)
PANELS = {
    '8a': dict(case='baseline', left='1529.5,1353 1527.8,1472.4 - 1525.7,1715.7 1523,1836.5 1521.3,1956.6',
               bottom='1666.5,1957 1812,1958.5 1955,1960.5 2100.9,1962 2246,1963.5', markers='2012.9,1851.5 2099.1,1903.5'),
    '8b': dict(case='flap 3', left='1514.6,2136.1 1513.6,2257.6 1511.5,2377.4 1510.5,2498.5 1508.4,2619.3 1506.7,2738.7',
               bottom='1651.8,2740.4 1796.5,2741.9 1940.6,2743.5 2086.2,2745 2231.4,2746.5', markers='1999.6,2523.2 2085.4,2582.4 2170.9,2648.2'),
}
UNREADABLE = [dict(figure='8a', case='baseline', alpha=23, reason='the marker lies below the bottom axis (-0.06) and is cut off; only the top of its error bar is printed')]


def panel_map(panel):
    left = [(t, (0.0, y)) for t, y in zip(panel['left'].split(), CM_TICKS) if t != '-']
    ticks = left + list(zip(panel['bottom'].split(), [(float(a), -0.06) for a in ALPHA_TICKS]))
    coef, residual = cm.affine([seeds(t)[0] for t, _ in ticks], [v for _, v in ticks])
    return dict(coef=coef, residual=np.abs(residual).max(axis=0), scale=np.array(cm.scales(coef)))


def read_all(folder):
    im = load(folder, SOURCE, PDF_PAGE) < DARK_BELOW
    out, maps = [], {}
    for figure, panel in PANELS.items():
        cal = maps[figure] = panel_map(panel)
        for x0, y0 in seeds(panel['markers']):
            score, x, y, spread = fit_outline(im, x0, y0, DIAMOND, 3)
            value = cm.to_data(cal['coef'], x, y)
            error = cal['residual'] + np.array([LEAST_PX, max(LEAST_PX, spread)]) / cal['scale']
            out.append(dict(set='G', figure=figure, case=panel['case'], coefficient='Cm', alpha=float(value[0]), alpha_error=float(error[0]),
                            value=float(value[1]), value_error=float(error[1]), px=[float(x), float(y)], score=float(score), kind='diamond', size=7.5))
    return maps, out, UNREADABLE


if __name__ == '__main__':
    maps, points, missing = read_all(sys.argv[1])
    print({k: (m['residual'].tolist(), m['scale'].tolist()) for k, m in maps.items()}, *missing, sep='\n', file=sys.stderr)
    print(json.dumps(points, indent=0))
