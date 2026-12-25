"""Turns the readings of V, V2, W, K, X and B into the points of c107_belly_body.py (C107 part 2b, rulings 88, 90, 91).

    python3 tools/c107_belly_body_points.py        writes data/reference/c107/belly/body/points.json

Every choice below was made before any measured value was compared with a calculated one. No calculated value is used here.
sigma is the larger and sigma_small the smaller error of the two judgements of ruling 88.
"""
import json
import math
from collections import defaultdict
from pathlib import Path

import c107_ascent_shapes as shapes

FOLDER = Path(__file__).resolve().parent.parent / 'data/reference/c107/belly/body'
FIRST_ALPHA, LAST_ALPHA, STING = 30.0, 90.0, 91.5      # rows of the nominal 90 deg runs with sting deflection are calculated at 90 deg
HALF = 0.5
DIAMETER_FOOT = 0.8 / 12                               # V and W
V_MACHS = (0.4, 0.5, 0.6, 0.8, 0.9, 1.0, 1.2, 1.96, 2.74, 3.48, 4.0, 4.45)
V2_MACHS = (0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.2, 1.42, 2.0, 3.5)
W_MACHS = (0.6, 0.9, 1.2, 2.74)
V_CA_ZERO = {0.4: (.8034, .8321), 0.5: (.8350, .8306), 0.6: (.8407, .8491), 0.9: (1.0427, 1.0628), 1.2: (1.4199, 1.4162), 1.96: (1.1619, 1.1188),
             2.74: (.8849, .8793), 3.48: (.7216, .7261), 4.0: (.6351, .6339), 4.45: (.5502, .5392)}     # alpha .54 deg, PDF pp. 652-656; none at 0.8 and 1.0
W_CA_ZERO = {2.74: (.8541, .8530)}                     # PDF p. 227, run 116
V_AXIAL = 0.25                                         # lb; borrowed for W [analog]
W_ERROR = {0.6: 0.0967, 0.9: 0.0967, 1.2: 0.0967, 2.74: 0.0335}   # from the symmetry about 180 deg (c107_booster.errors_of); the largest one where there are no such angles
V2_AREA, V2_FORCE = 1.227, 15.0                        # sq in, lb
V2_BAD_CENTRE = ((154, 35.24), (155, 35.50), (177, 90.66))        # the printed C_N, C_m and centre do not agree
K_ERROR, K_HALF_SYMBOL = 0.03, 0.206                   # assumed; 6.5 px
X_ERROR, X_HALF_SYMBOL = 0.150, 5.2                    # stated; px
B_ERROR, B_HALF_SYMBOL, B_FOOT = 0.03, 0.029, 0.2937   # assumed; 6.5 px; diameter in ft
B_RE = {0.8: 3.55e6, 0.9: 3.75e6, 0.95: 3.8e6, 1.05: 3.9e6, 1.1: 3.95e6, 2.0: 7.7e6, 2.7: 9.0e6, 3.5: 10.2e6, 4.0: 10.0e6}     # per foot, nominal
BLUNT_AT_90 = 'X 7+'                                   # hemisphere nose near 90 deg: report only (method, section 4)


def nominal(value, machs):
    return min(machs, key=lambda m: abs(m - value))


def rms(values):
    return math.sqrt(sum(v * v for v in values) / len(values))


def mean(values):
    return sum(values) / len(values)


def tables(name):
    """(header fields, row fields) of a table typed from print; None where the print is not legible."""
    header = None
    for line in (FOLDER / name).read_text().splitlines():
        if line.startswith('@'):
            header = line.split()[1:]
        elif line.strip() and not line.startswith('#'):
            yield header, [None if f == '-' else float(f) for f in line.lstrip('~').split()]


def printed(group, shape, mach, alpha, reynolds, cn, sigma):
    if not FIRST_ALPHA <= alpha <= STING:
        raise ValueError(f'{group}: alpha {alpha}')
    return {'group': group, 'shape': shape, 'mach': mach, 'alpha': min(alpha, LAST_ALPHA), 're': round(reynolds), 'cn': cn, 'sigma': sigma, 'sigma_small': HALF * sigma}


def axial(ca, zero, sigma):
    return {} if ca is None or zero is None else {'ca': ca, 'ca_zero': mean(zero), 'sigma_ca': sigma, 'sigma_ca_small': HALF * sigma}


def dynamic_pressure(mach, per_foot):
    """psi: the value of the test programme, in proportion to the Reynolds number of the run."""
    return shapes.V_Q[mach] * per_foot * DIAMETER_FOOT * 1e6 / shapes.V_RE[mach]


def v_points():
    for (_, _, mach, per_foot), (alpha, cn, cm, ca, centre) in tables('v.txt'):
        if cn is None:
            continue
        m, per_foot = nominal(float(mach), V_MACHS), float(per_foot)
        qs = dynamic_pressure(m, per_foot) * shapes.SRB_AREA
        x = centre if centre is not None else (5.721 - cm / cn * 0.8) / shapes.V_LENGTH if cm is not None else None
        yield {**printed('V', 'V clean', m, alpha, per_foot * DIAMETER_FOOT * 1e6, cn, 1.0 / qs), **({} if x is None else {'x': x}), **axial(ca, V_CA_ZERO.get(m), V_AXIAL / qs)}


def w_points():
    for (_, _, mach, per_foot), (alpha, cn, _, ca, _, centre) in tables('w.txt'):
        m, per_foot = nominal(float(mach), W_MACHS), float(per_foot)
        qs = dynamic_pressure(m, per_foot) * shapes.SRB_AREA
        yield {**printed('W', 'W clean', m, alpha, per_foot * DIAMETER_FOOT * 1e6, cn, W_ERROR[m]), 'x': centre, **axial(ca, W_CA_ZERO.get(m), V_AXIAL / qs)}


def v2_points():
    pressures = {}
    for _, (mach, *rest) in tables('v2_q.txt'):
        pressures[mach] = list(zip(rest[::2], rest[1::2]))
    for _, (page, mach, alpha, cn, _, centre, reynolds) in tables('v2.txt'):
        m = nominal(mach, V2_MACHS)
        near = min(pressures[m], key=lambda p: abs(p[0] - reynolds))
        x = {} if (int(page), alpha) in V2_BAD_CENTRE else {'x': centre}
        yield {**printed('V2', 'V2', m, alpha, reynolds * 1e6, cn, V2_FORCE / (near[1] * reynolds / near[0] * V2_AREA)), **x}


def k_points():
    """Two readings of every symbol; N1C1 and N2C1 are printed in two figures, so those have two more. No moment error is stated: the centre counts as read."""
    rows = json.loads((FOLDER / 'k.json').read_text())
    spread = rms([r['cn'][1] - r['cn'][3] for r in rows])
    for r in rows:
        values, centres = [r['cn'][1], r['cn'][3]], [r['cp'][1], r['cp'][3]]
        value = mean([mean(values), r['cn_other'][1]]) if 'cn_other' in r else mean(values)
        ahead = mean([mean(centres), r['cp_other'][1]]) if 'cp_other' in r else mean(centres)
        apart = abs(mean(values) - r['cn_other'][1]) if 'cn_other' in r else abs(values[0] - values[1])
        alpha, length = mean([r['cn'][0], r['cn'][2]]), shapes.SHAPES[f"K {r['shape']}"]['length']
        if alpha < FIRST_ALPHA:
            continue
        yield {'group': 'K', 'shape': f"K {r['shape']}", 'mach': r['mach'], 'alpha': alpha, 're': shapes.K_RE[r['mach']], 'cn': value, 'sigma': math.hypot(K_ERROR, K_HALF_SYMBOL),
               'sigma_small': math.hypot(HALF * K_ERROR, max(apart, spread)), 'x': (length - ahead) / length}


def x_points():
    """Mean of all symbols of the same model, Mach number and angle. Symbols of X 3+0 for the moment run together (figure 10): no centre there."""
    found = defaultdict(list)
    rows = json.loads((FOLDER / 'x.json').read_text())
    spread = rms([(r['seed'] - r['y']) / r['scale'] for r in rows if r['it'] == 'cn'])
    for r in rows:
        found[r['shape'], r['mach'], r['alpha'], r['it']].append(r)
    for (shape, mach, alpha, it), here in sorted(found.items()):
        if it != 'cn':
            continue
        cn = mean([r['v'] for r in here])
        apart = max(abs(r['seed'] - r['y']) / r['scale'] for r in here) if len(here) == 1 else max(r['v'] for r in here) - min(r['v'] for r in here)
        moments = [r['v'] for r in found.get((shape, mach, alpha, 'cm'), [])] if shape != 'X 3+0' else []
        yield {'group': 'X', 'shape': shape, 'mach': mach, 'alpha': float(alpha), 're': shapes.X_RE[mach], 'cn': cn, 'sigma': math.hypot(X_ERROR, X_HALF_SYMBOL / here[0]['scale']),
               'sigma_small': max(apart, spread), **({'x': 0.5 - mean(moments) / (cn * shapes.SHAPES[shape]['length'])} if moments else {})}


def b_points():
    rows = json.loads((FOLDER / 'b.json').read_text())
    spread = rms([r['first'][1] - r['second'][1] for r in rows])
    for r in rows:
        (a1, c1), (a2, c2) = r['first'], r['second']
        yield {'group': 'B', 'shape': 'B', 'mach': r['mach'], 'alpha': mean([a1, a2]), 're': B_RE[r['mach']] * B_FOOT, 'cn': mean([c1, c2]), 'sigma': math.hypot(B_ERROR, B_HALF_SYMBOL),
               'sigma_small': math.hypot(HALF * B_ERROR, max(abs(c1 - c2), spread))}


def report_only(point):
    return point['shape'].startswith(BLUNT_AT_90) and point['alpha'] == LAST_ALPHA


def every_point():
    return [{k: round(v, 5) if isinstance(v, float) else v for k, v in p.items()} for make in (v_points, v2_points, w_points, k_points, x_points, b_points) for p in make()]


if __name__ == '__main__':
    points = every_point()
    (FOLDER / 'points.json').write_text('[\n' + ',\n'.join(json.dumps(p) for p in points) + '\n]\n')
    for g in ('V', 'V2', 'W', 'K', 'X', 'B'):
        here = [p for p in points if p['group'] == g]
        print(g, len(here), 'points', 'sigma', min(p['sigma'] for p in here), max(p['sigma'] for p in here), 'small', min(p['sigma_small'] for p in here), max(p['sigma_small'] for p in here),
              'x', sum('x' in p for p in here), min((p['x'] for p in here if 'x' in p), default=None), max((p['x'] for p in here if 'x' in p), default=None), 'ca', sum('ca' in p for p in here), 'Re', min(p['re'] for p in here), max(p['re'] for p in here))
