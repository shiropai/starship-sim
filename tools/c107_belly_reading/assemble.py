"""Puts the readings of N1, N2, N3, O and N4 into data/reference/c107/belly/readings.json, one line per symbol.

    python3 assemble.py n1.json n2c.json n3c.json o2.json n4.json readings.json

`error` and `alpha_error` are the error of the two readings, `used` is false for symbols that could not be read (`why`).
"""
import collections
import json
import math
import sys

HIDDEN_N1 = 0.6                                       # score of the outline below which a symbol lies under others
N2_RIGHT = {'alpha': 0.3, 'CN': 0.03, 'CM': 0.011}    # right triangles: origin of the angle, and the largest rms between two prints of a curve
GRID_N3, GRID_O = 1.5, 1.0                            # largest residual of the axes [px]
PX_N3, PX_O = (17.8, 284.0), (37.6, 16.1)             # px per degree and per unit of C_N


def row(report, d, coef, config, alpha, value, alpha_error, error, used=True, why=None):
    out = {'report': report, 'page': d['page'], 'coef': coef, 'config': config, 'mach': d['mach'], 'alpha': round(alpha, 3), 'value': round(value, 5),
           'alpha_error': round(alpha_error, 3), 'error': round(error, 5)}
    return out if used else {**out, 'used': False, 'why': why}


def old_style(report, rows):
    """N1 and N2: every symbol carries the difference of two outlines plus the residual of the axes."""
    for d in rows:
        coef = {'CN': 'CN', 'CLM': 'CM'}[d['coef']]
        seen = report == 'N2' or d['score'] >= HIDDEN_N1
        dx, dy = d.get('dx', N2_RIGHT['alpha']), d.get('dy', N2_RIGHT[coef])
        dx = max(dx, N2_RIGHT['alpha']) if d.get('sym') == 'r' else dx
        yield row(report, d, coef, d['case'], d['x'], d['y'], dx, dy, seen, 'hidden by other symbols')


def fitted(report, rows):
    """N4: every symbol carries the difference of two fits (never below 2 px, for triangles a sixth of their height more) plus the residual of the axes."""
    for d in rows:
        yield row(report, d, d['coef'], d['case'], d['x'], d['y'], d['dx'], d['dy'])


def two_values(report, rows, px, grid):
    """N3 and O: rms difference of the two readings of a curve / sqrt 2, or that of the symbol if larger, with the residual of the axes."""
    curves = collections.defaultdict(list)
    for d in rows:
        curves[d['page'], d['case'], d['mach']].append(d)
    for q in curves.values():
        for d in q:
            errors = []
            for i, key in enumerate(('alpha', 'CN')):
                shift = [e[key] - e['second'][i] for e in q]
                own, shared = abs(d[key] - d['second'][i]), math.sqrt(sum(s * s for s in shift) / len(shift))
                errors.append(math.hypot(max(own, shared) / math.sqrt(2), grid / px[i]))
            yield row(report, d, 'CN', d['case'], d['alpha'], d['CN'], *errors)


if __name__ == '__main__':
    n1, n2, n3, o, n4 = (json.load(open(p)) for p in sys.argv[1:6])
    rows = [*old_style('N1', n1), *old_style('N2', n2), *two_values('N3', n3, PX_N3, GRID_N3), *two_values('O', o, PX_O, GRID_O), *fitted('N4', n4)]
    with open(sys.argv[6], 'w') as f:
        f.write('[\n' + ',\n'.join(json.dumps(r) for r in rows) + '\n]\n')
    print(len(rows), collections.Counter((r['report'], r.get('used', True)) for r in rows))
