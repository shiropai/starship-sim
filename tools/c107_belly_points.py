"""Turns the readings of N1, N2, N3, O and N4 into the points of c107_belly_compare.py (C107 part 2b, rulings 76, 78).

    python3 tools/c107_belly_points.py        writes data/reference/c107/belly/points.json
    python3 tools/c107_belly_points.py n5     writes data/reference/c107/belly/points_n5.json (N5 widens only, so it stays out of the comparison)

A point is the increment of a pair of panels: configuration with the panels minus the one without, at the angle of attack of the first;
the second is interpolated linearly between its neighbours. No calculated value is used here.
"""
import json
import math
import sys
from collections import defaultdict
from pathlib import Path

import c107_belly_models as models

FOLDER = Path(__file__).resolve().parent.parent / 'data/reference/c107/belly'
LOWEST_ALPHA = 30.0            # the bands of the comparison start here
HIGHEST_ALPHA = 90.0           # deg: the schedule of N4 ends here; symbols read at 90.0 to 90.1 deg are the 90 deg ones
SAME_ANGLE = 0.8               # deg: symbols of one curve printed twice
FARTHEST = 0.5                 # deg: how far beyond the end of the curve without panels its last value is still taken
MACHS = (0.3, 0.6, 0.8, 0.9, 0.95, 1.0, 1.05, 1.1, 1.2, 1.5, 1.96, 2.0, 2.74, 3.48, 4.96)
N4_MACHS = (0.6, 0.9, 1.2, 1.46, 2.74, 4.96)                # as in the table of test conditions and in the rehearsal
N5_MACHS = (0.8, 0.9, 0.95, 1.05, 1.1)                     # the transonic part only: nothing between 1.10 and 2.00
N3_AREA = {'B2': 4.6225, 'W6B2': 4.6225, 'W9B2V1': 7.7005}      # sq in, printed on the coefficient pages

# panel: (group, configuration with the panels, configuration without them, model or None when no moment was read)
PAIRS = {
    'N1': {f'N1 tail {i}': ('N1 tail', f'tail {i}', 'B8W4V3', models.N1) for i in (0, -20)},
    'N2': {f'N2 {fin} {place}': (f'N2 {place}', f'{body}{fin} {place}', f'{body} body', models.N2[body])
           for fin, body in (('F2', 'N1B1'), ('F6', 'N1B1'), ('F7', 'N2B2')) for place in (0, 30, 45)},
    'N3': {'N3 W6': ('N3 wings', 'W6B2', 'B2', None), 'N3 W9': ('N3 wings', 'W9B2V1', 'B2', None)},
    'O': {f'O {w}': ('O', w, 'body', None) for w in ('W1', 'W2', 'W3', 'W4', 'W5')},
    'N4': {f'N4 {fin}': ('N4', f'N1B7{fin}', 'N1B7', models.N4) for fin in ('F2', 'F3')},
    'N5': {f'N5 {fin} r{k}': ('N5', f'B1{fin}', 'B1S1' if fin.startswith('S1') else 'B1', model) for fin in models.N5_FINS for k, model in enumerate(models.N5)}}


def machs(report):
    return {'N4': N4_MACHS, 'N5': N5_MACHS}.get(report, MACHS)


def nominal(report, mach):
    return min(machs(report), key=lambda m: abs(m - mach))


def to_model_area(report, row):
    """Value and error on the area of the model in c107_belly_models.py; only N3 prints two other areas."""
    factor = N3_AREA[row['config']] / models.N3['area'] if report == 'N3' else 1.0
    return row['value'] * factor, row['error'] * factor


def merged(prints):
    """One curve [(alpha, value, alpha error, error)] from its prints on different pages: means of symbols at the same angle."""
    left = sorted((q for curve in prints for q in curve), key=lambda q: q[0])
    out = []
    while left:
        same = [q for q in left if q[0] - left[0][0] <= SAME_ANGLE]
        left = left[len(same):]
        out.append(tuple(sum(q[i] for q in same) / len(same) for i in range(4)))
    return out


def print_errors(prints):
    """Differences between two prints of one curve."""
    return [b[1] - a[1] for i, first in enumerate(prints) for second in prints[i + 1:] for a in first for b in second if abs(a[0] - b[0]) <= SAME_ANGLE]


def curves(readings):
    """{(report, coef, configuration, Mach): curve} and {(report, coef): error seen between two prints}."""
    by_page = defaultdict(lambda: defaultdict(list))
    for r in readings:
        if r.get('used', True):
            value, error = to_model_area(r['report'], r)
            by_page[r['report'], r['coef'], r['config'], nominal(r['report'], r['mach'])][r['page']].append((r['alpha'], value, r['alpha_error'], error))
    twice = defaultdict(list)
    for key, pages in by_page.items():
        twice[key[:2]] += print_errors(list(pages.values()))
    return ({key: merged(list(pages.values())) for key, pages in by_page.items()},
            {key: math.sqrt(sum(d * d for d in v) / len(v) / 2) for key, v in twice.items() if v})


def at(curve, alpha):
    """Value, error and slope of a curve at an angle; None outside it or across a hole."""
    below, above = [q for q in curve if q[0] <= alpha], [q for q in curve if q[0] > alpha]
    if not below or not above:
        end = below[-1] if below else above[0]
        return (end[1], end[3], 0.0) if abs(end[0] - alpha) <= FARTHEST else None
    a, b = below[-1], above[0]
    part = (alpha - a[0]) / (b[0] - a[0])
    return a[1] + part * (b[1] - a[1]), math.hypot((1 - part) * a[3], part * b[3]), (b[1] - a[1]) / (b[0] - a[0])


def increments(with_panels, without, shared):
    """[(alpha, increment, error)]: the errors of both curves, never less than what two prints of a curve differ, and the error of the angle
    times the slope of the increment."""
    for q in with_panels:
        base, own = at(without, q[0]), at([p for p in with_panels if p is not q], q[0])
        if base is None:
            continue
        slope = (own[2] if own else 0.0) - base[2]
        yield q[0], q[1] - base[0], math.sqrt(max(q[3], shared)**2 + max(base[1], shared)**2 + (q[2] * slope)**2)


def points(readings):
    found, twice = curves(readings)
    out = []
    for report, panels in PAIRS.items():
        for panel, (group, config, bare, model) in panels.items():
            for mach in machs(report):
                key = lambda coef, name: (report, coef, name, mach)
                if key('CN', config) not in found or key('CN', bare) not in found:
                    continue
                force = increments(found[key('CN', config)], found[key('CN', bare)], twice.get((report, 'CN'), 0.0))
                moments = ()
                if model and key('CM', config) in found and key('CM', bare) in found:
                    moments = list(increments(found[key('CM', config)], found[key('CM', bare)], twice.get((report, 'CM'), 0.0)))
                for alpha, value, error in force:
                    if alpha < LOWEST_ALPHA:
                        continue
                    point = {'group': group, 'panel': panel, 'mach': mach, 'alpha': round(min(alpha, HIGHEST_ALPHA), 2), 'value': round(value, 4), 'reading': round(error, 4)}
                    near = min(moments, key=lambda m: abs(m[0] - alpha), default=None)
                    if near and abs(near[0] - alpha) <= SAME_ANGLE:
                        point['station'] = round((model['moment_centre'] - near[1] * model['reference_length'] / value) / model['length'], 4)
                    out.append(point)
    return out, twice


if __name__ == '__main__':
    tail = '_n5' if sys.argv[1:] == ['n5'] else ''
    result, prints = points(json.loads((FOLDER / f'readings{tail}.json').read_text()))
    (FOLDER / f'points{tail}.json').write_text('[\n' + ',\n'.join(json.dumps(p) for p in result) + '\n]\n')
    print(len(result), 'points; two prints of a curve differ by (rms / sqrt 2)', {' '.join(k): round(v, 4) for k, v in prints.items()})
