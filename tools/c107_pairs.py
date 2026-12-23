"""Measured side of the C107 comparison: which readings are compared, with their errors (supervisor rulings 49 to 52).

Nothing here computes a load. Every item is a dict: set, config, item (CN, CA, CP or Cm), alpha, value, error parts, and the
name of the shape with its deflections, so that tools/c107_compare.py can ask the panel program for the same quantity.
"""
import itertools
import json
import math
import os

from c107_check_shuttle_140ab import read_tables as read_j
from c107_check_shuttle_2a import read_reynolds, read_tables as read_i

HERE = os.path.dirname(os.path.abspath(__file__))
READINGS = os.path.join(HERE, '../data/reference/c107/readings_figures.json')
CORRECTIONS = os.path.join(HERE, '../data/reference/c107/readings_corrections.json')
ALPHA_MIN, ALPHA_MAX = 15.0, 90.0
EDGE = 0.5  # deg: a marker meant to sit at 15 or 90 deg may be read this far outside
MACH = {'A': 6.86, 'B': 10.46, 'C': 6.83, 'D': 6.77, 'E': 6.8, 'F': 6.0, 'G': 5.8, 'H': 9.94, 'J': 16.0}
SOURCE_ALPHA = {'A': 0.0, 'B': 0.0, 'C': 0.1, 'D': 0.2, 'E': 0.1, 'F': 0.1, 'G': 0.0, 'H': 0.0}  # deg; A, B, G, H (and I) give none
B_FORCE, B_MOMENT = 0.04, 0.005
A_LIFT, A_DRAG, A_PRESSURE = 0.1, 0.05, 3.416  # lb, lb, psi
C_LIFT, C_DRAG = 0.016, 0.012
E_ERROR = {'CL': 0.026, 'CD': 0.008, 'Cm': 0.004}
F_ERROR = {'CN': 0.007, 'CA': 0.001, 'Cm': 0.0006}
G_ERROR = {'Cm': 0.003}
H_ERROR = {'CN': 0.00352, 'Cm': 0.00090}
# set I: rms difference of repeated runs (ruling 52 section 2); Mach 10.3 has fewer than 5 points and takes the largest
I_REPEAT = {5.3: {'CN': 0.021, 'CA': 0.0010, 'Cm': 0.0050}, 7.3: {'CN': 0.022, 'CA': 0.0032, 'Cm': 0.0091}, 10.3: {'CN': 0.0222, 'CA': 0.0032, 'Cm': 0.0091}}
I_SOURCE = {5.3: {'CN': 0.016, 'CA': 0.0048}, 7.3: {'CN': 0.0156, 'CA': 0.0047}, 10.3: {'CN': 0.025, 'CA': 0.0075}}
I_TOLERANCE, I_NARROW = 0.2, 0.1  # deg
REYNOLDS_BAND, UNCLEAR_REYNOLDS = 0.10, {'039'}
J_FORCE = {'CN': 0.06, 'CA': 0.07}
J_MOMENT = {20: 0.0088, 25: 0.0125, 30: 0.0163, 35: 0.0200}
COLUMNS_I = {'CN': 1, 'CA': 2, 'Cm': 3}
COLUMNS_J = {'CN': 3, 'CA': 8, 'Cm': 4}


def norm(*parts):
    return math.sqrt(sum(p * p for p in parts))


def in_range(alpha):
    return ALPHA_MIN - EDGE <= alpha <= ALPHA_MAX + EDGE


def series(points, name, figure, case, coefficient):
    chosen = [p for p in points if (p['set'], p['figure'], p['case'], p['coefficient']) == (name, figure, case, coefficient)]
    return sorted(chosen, key=lambda p: p['alpha'])


def nearest(rows, alpha, extra):
    """The reading at the same angle of attack: closer than the stated and reading errors of both angles; else None."""
    best = min(rows, key=lambda p: abs(p['alpha'] - alpha), default=None)
    return best if best and abs(best['alpha'] - alpha) <= extra + best['alpha_error'] else None


def slope(rows, alpha):
    """Measured slope per degree between the two neighbours of alpha."""
    near = sorted(rows, key=lambda p: abs(p['alpha'] - alpha))[:3]
    lo, hi = min(near, key=lambda p: p['alpha']), max(near, key=lambda p: p['alpha'])
    return (hi['value'] - lo['value']) / (hi['alpha'] - lo['alpha']) if hi['alpha'] > lo['alpha'] else 0.0


def item(name, config, quantity, alpha, value, shape, errors, **more):
    return {'set': name, 'config': config, 'item': quantity, 'alpha': alpha, 'value': value, 'shape': shape, 'errors': errors, **more}


def body_axes(points, name, figure, case, lift_error, drag_error):
    """CN and CA from a CL and a CD reading at the same nominal angle."""
    out = []
    drags = series(points, name, figure, case, 'CD')
    for p in series(points, name, figure, case, 'CL'):
        q = nearest(drags, p['alpha'], p['alpha_error'] + 2 * SOURCE_ALPHA[name])
        if q is None:
            continue
        a = math.radians((p['alpha'] + q['alpha']) / 2)
        el, ed = lift_error(a), drag_error(a)
        common = {'alpha': math.degrees(a), 'alpha_error': max(p['alpha_error'], q['alpha_error'])}
        out.append({**common, 'coefficient': 'CN', 'value': p['value'] * math.cos(a) + q['value'] * math.sin(a),
                    'source': norm(el * math.cos(a), ed * math.sin(a)), 'reading': norm(p['value_error'] * math.cos(a), q['value_error'] * math.sin(a))})
        out.append({**common, 'coefficient': 'CA', 'value': q['value'] * math.cos(a) - p['value'] * math.sin(a),
                    'source': norm(ed * math.cos(a), el * math.sin(a)), 'reading': norm(q['value_error'] * math.cos(a), p['value_error'] * math.sin(a))})
    return out


def body_items(points):
    """Sets A to D: forces, and the centre of pressure of B and D as a distance behind the moment centre in body lengths."""
    out = []
    size = lambda a: A_PRESSURE * 0.5 * 4.0 / max(math.sin(a), 1e-9)
    lists = [('A', 'cylinder', body_axes(points, 'A', 'A12', 'cylinder', lambda a: A_LIFT / size(a), lambda a: A_DRAG / size(a)))]
    for figure, case in (('C17', '5 deg'), ('C18', '10 deg'), ('C19', '15 deg'), ('C20', '20 deg')):
        lists.append(('C', case, body_axes(points, 'C', figure, case, lambda a: C_LIFT, lambda a: C_DRAG)))
    for name, config, rows in lists:
        for r in rows:
            if in_range(r['alpha']):
                out.append(item(name, config, r['coefficient'], r['alpha'], r['value'], [name, config],
                                {'source': r['source'], 'reading': r['reading'], 'alpha': norm(SOURCE_ALPHA[name], r['alpha_error'])},
                                report_only=name == 'A' and r['coefficient'] == 'CA'))
    for name, figure, cases, ratio in (('B', 'B7a', ('flat face',), 1.0), ('D', 'D3', ('h/R 0', 'h/R 0.32', 'h/R 0.65'), None)):
        lengths = {'flat face': 1.0, 'h/R 0': 3.155, 'h/R 0.32': 2.282, 'h/R 0.65': 1.377}
        for case in cases:
            normal = series(points, name, figure, case, 'CN')
            for p in filter(lambda p: in_range(p['alpha']), normal):
                out.append(item(name, case, 'CN', p['alpha'], p['value'], [name, case],
                                {'source': B_FORCE if name == 'B' else 0.0, 'reading': p['value_error'], 'alpha': norm(SOURCE_ALPHA[name], p['alpha_error'])}))
            for m in filter(lambda p: in_range(p['alpha']), series(points, name, figure, case, 'Cm')):
                p = nearest(normal, m['alpha'], m['alpha_error'] + 2 * SOURCE_ALPHA[name])
                if p is None:
                    continue
                behind = -m['value'] / p['value'] / lengths[case]
                read = norm(m['value_error'] / lengths[case], behind * p['value_error']) / p['value']
                stated = (B_MOMENT + B_FORCE * abs(behind)) / p['value'] if name == 'B' else 0.0
                out.append(item(name, case, 'CP', m['alpha'], behind, [name, case],
                                {'source': stated, 'reading': read, 'alpha': norm(SOURCE_ALPHA[name], m['alpha_error'])}))
    return out


def difference(name, config, quantity, base, other, shape, angles, source, times=1.0, **more):
    """Increments of the series `other` over `base` (readings at the same nominal angle only)."""
    out, unpaired = [], []
    for p in other:
        if not in_range(p['alpha']):
            continue
        q = nearest(base, p['alpha'], p['alpha_error'] + 2 * SOURCE_ALPHA[name])
        if q is None:
            unpaired.append((name, config, quantity, angles[1], round(p['alpha'], 2)))
            continue
        a_error = norm(p['alpha_error'], q['alpha_error'], SOURCE_ALPHA[name], SOURCE_ALPHA[name]) * abs(slope(other, p['alpha'])) if len(other) > 1 else 0.0
        out.append(item(name, config, quantity, p['alpha'], (p['value'] - q['value']), shape,
                        {'source': source * times, 'reading': norm(p['value_error'], q['value_error']), 'alpha_total': a_error}, angles=angles, **more))
    return out, unpaired


def figure_flap_items(points):
    out, unpaired = [], []

    def add(result):
        out.extend(result[0])
        unpaired.extend(result[1])

    for angle, figure in ((-45, 'E6b'), (-90, 'E6c')):
        add(difference('E', 'circular wing', 'Cm', series(points, 'E', 'E6a', 0, 'Cm'), series(points, 'E', figure, angle, 'Cm'), ['E', 'wing'], (0, angle), E_ERROR['Cm'], 2))
    axes = {angle: body_axes(points, 'E', figure, angle, lambda a: E_ERROR['CL'], lambda a: E_ERROR['CD']) for angle, figure in ((0, 'E17b'), (-20, 'E17c'), (-40, 'E17d'))}
    for angle, figure in ((-20, 'E17c'), (-40, 'E17d')):
        for quantity in ('CN', 'CA'):
            pick = lambda rows: [{**r, 'value_error': r['reading']} for r in rows if r['coefficient'] == quantity]
            source = max(r['source'] for r in axes[angle] if r['coefficient'] == quantity)
            add(difference('E', 'blunt cone', quantity, pick(axes[0]), pick(axes[angle]), ['E', 'cone'], (0, angle), source, 2))
        add(difference('E', 'blunt cone', 'Cm', series(points, 'E', 'E17b', 0, 'Cm'), series(points, 'E', figure, angle, 'Cm'), ['E', 'cone'], (0, angle), E_ERROR['Cm'], 2))
    for figure, angles in (('F9', (-20, 0, 10)), ('F11', (0,))):
        for angle, quantity in itertools.product(angles, ('CN', 'CA', 'Cm')):
            add(difference('F', f'fig. {figure[1:]}', quantity, series(points, 'F', figure, -10, quantity), series(points, 'F', figure, angle, quantity),
                           ['F', 'elevons'], (-10, angle), F_ERROR[quantity], 2))
    add(difference('G', 'flap 3', 'Cm', series(points, 'G', '8a', 'baseline', 'Cm'), series(points, 'G', '8b', 'flap 3', 'Cm'), ['G', 'flap'], (None, 90), G_ERROR['Cm'], 2))
    for angle, (figure, quantity) in itertools.product((-40, -20, -10, 10, 20, 40), (('7(a)', 'CN'), ('7(b)', 'Cm'))):
        add(difference('H', 'elevons', quantity, series(points, 'H', figure, 0, quantity), series(points, 'H', figure, angle, quantity), ['H', 'elevons'], (0, angle), H_ERROR[quantity], 4))
    for figure, config, angles in (('9d', 'body flap', (10, 20)), ('10d', 'skewed flap', (15, 30))):
        for angle in angles:
            add(difference('H', config, 'Cm', series(points, 'H', figure, 0, 'Cm'), series(points, 'H', figure, angle, 'Cm'), ['H', config], (0, angle), H_ERROR['Cm'], 2))
    return out, unpaired


def nominal_mach(mach):
    return min(I_REPEAT, key=lambda m: abs(m - mach))


def shifted(rows, i, alpha, column):
    """Value of row i moved to alpha with the slope to its neighbour on that side, and |shift| times the change of slope there."""
    a = [r[0] for r in rows]
    k = [(rows[j + 1][column] - rows[j][column]) / (a[j + 1] - a[j]) for j in range(len(rows) - 1)]
    forward = alpha >= a[i]
    j = min(max(i if forward else i - 1, 0), len(k) - 1)
    other = j - 1 if forward else j + 1
    other = other if 0 <= other < len(k) else (j + 1 if other < 0 else j - 1)
    move = alpha - a[i]
    return rows[i][column] + move * k[j], abs(move) * abs(k[j] - k[other])


def runs_i():
    return [{'run': r[0], 'mach': r[2], 'elevon': r[3], 'flap': r[4], 'rows': sorted(r[5])} for r in read_i()]


def matches_i(first, second, tolerance):
    """(i, j) row pairs of two runs: each row of the second run with the closest row of the first, within the tolerance."""
    for j, row in enumerate(second['rows']):
        i = min(range(len(first['rows'])), key=lambda n: abs(first['rows'][n][0] - row[0]))
        if row[0] >= ALPHA_MIN and abs(first['rows'][i][0] - row[0]) <= tolerance + 1e-9:
            yield i, j


def items_i(tolerance, correct):
    reynolds, out = read_reynolds(), []
    for one, two in itertools.combinations(runs_i(), 2):
        if nominal_mach(one['mach']) != nominal_mach(two['mach']) or (one['elevon'] != two['elevon']) == (one['flap'] != two['flap']):
            continue
        base, other = sorted((one, two), key=lambda r: (r['elevon'], r['flap']))
        moved = 'elevon' if base['elevon'] != other['elevon'] else 'flap'
        mach = nominal_mach(base['mach'])
        for i, j in matches_i(base, other, tolerance):
            alpha = other['rows'][j][0]
            for quantity, column in COLUMNS_I.items():
                value, extra = shifted(base['rows'], i, alpha, column) if correct else (base['rows'][i][column], 0.0)
                source = 2 * max(I_REPEAT[mach][quantity], I_SOURCE[mach].get(quantity, 0.0))
                out.append(item('I', 'elevons' if moved == 'elevon' else 'body flap', quantity, alpha, other['rows'][j][column] - value, ['I', moved],
                                {'source': source, 'correction': extra}, angles=(base[moved], other[moved]), mach=base['mach'],
                                runs=(base['run'], other['run']), shift=value - base['rows'][i][column], alpha_gap=alpha - base['rows'][i][0],
                                reynolds_ratio=reynolds[other['run']] / reynolds[base['run']]))
    return out


def repeats_i(limit=0.6):
    """Differences of repeated runs (same Mach number and deflections), the later run moved to the angle of the earlier one."""
    reynolds, out = read_reynolds(), []
    for one, two in itertools.combinations(runs_i(), 2):
        if (nominal_mach(one['mach']), one['elevon'], one['flap']) != (nominal_mach(two['mach']), two['elevon'], two['flap']):
            continue
        for i, j in matches_i(one, two, limit):
            if one['rows'][i][0] < ALPHA_MIN:
                continue
            alpha, first = one['rows'][i][0], one['rows'][i]
            moved = {q: shifted(two['rows'], j, alpha, c)[0] for q, c in COLUMNS_I.items()}
            out.append({'mach': nominal_mach(one['mach']), 'runs': (one['run'], two['run']), 'alpha': alpha, 'reynolds_ratio': reynolds[two['run']] / reynolds[one['run']],
                        'cn_ratio': moved['CN'] / first[1], **{q: moved[q] - first[c] for q, c in COLUMNS_I.items()}})
    return out


def items_j(common_time=True):
    out = []
    for one, two in itertools.combinations(read_j(), 2):
        rows_a, rows_b = one[6], two[6]
        nominal = round(rows_a[0][1])
        if round(rows_b[0][1]) != nominal or (one[3] != two[3]) == (one[4] != two[4]):
            continue
        (a, ra), (b, rb) = sorted(((one, rows_a), (two, rows_b)), key=lambda t: (t[0][3], t[0][4]))
        start, end = max(ra[0][2], rb[0][2]), min(ra[-1][2], rb[-1][2])
        window = (lambda rows: [r for r in rows if start <= r[2] <= end]) if common_time else (lambda rows: rows)
        wa, wb = window(ra), window(rb)
        moved = 3 if a[3] != b[3] else 4
        for quantity, column in COLUMNS_J.items():
            mean = lambda rows: sum(r[column] for r in rows) / len(rows)
            error = J_MOMENT[nominal] * 2 if quantity == 'Cm' else J_FORCE[quantity] * (abs(mean(wa)) + abs(mean(wb)))
            out.append(item('J', 'elevons' if moved == 3 else 'body flap', quantity, float(nominal), mean(wb) - mean(wa), ['J', 'elevon' if moved == 3 else 'flap'],
                            {'source': error}, angles=(a[moved], b[moved]), runs=(f'{a[0]}/{a[1]}', f'{b[0]}/{b[1]}'), times=(start, end),
                            drift=tuple(r[-1][column] - r[0][column] for r in (wa, wb))))
    return out


def load_points(corrected=False):
    """Figure readings; `corrected` puts in the second reading of overlapping symbols (ruling 53)."""
    with open(READINGS) as f:
        points = json.load(f)['points']
    if not corrected:
        return points
    with open(CORRECTIONS) as f:
        name = lambda p, alpha: (p['set'], p['figure'], p['case'], p['coefficient'], p[alpha])
        second = {name(p, 'alpha_first'): p for p in json.load(f)['points']}
    replaced = [{**p, **{k: second[name(p, 'alpha')][k] for k in ('alpha', 'value', 'px')}} if name(p, 'alpha') in second else p for p in points]
    assert sum(p is not q for p, q in zip(points, replaced)) == len(second), 'a correction has no first reading'
    return replaced
