"""Body alone at 30 to 90 deg below Mach 5: formula, judgement of the measurements and output rule (C107 part 2b, docs/findings/C107_2b_belly_method.md).

NASA TR R-474 eq. 2.12 and 2.13 with both ends of the crossflow drag of section 2 of the method; C_A = C_A(0) cos^2 a (eq. 2.18).
A point: {group, shape, mach, alpha, re (on the diameter), cn, sigma, and optionally x (centre of pressure from the nose, in lengths),
ca, ca_zero (C_A of the same model and Mach number at zero angle), sigma_ca}. Ratios are MEASURED / CALCULATED.
"""
import math
from collections import defaultdict

import c107_ascent_formula as formula
import c107_ascent_shapes as shapes
from c107_belly_compare import CLEAR, ORDER, band, outside, verdict

MACH_BANDS = ((0.0, 0.8), (0.8, 1.2), (1.2, 2.86), (2.86, 5.0))
ALPHA_BANDS = ((30.0, 60.0), (60.0, 90.0))
LEAST_MACH, MEASURED_FROM = 0.2, 0.4
TRANSCRITICAL, CRITICAL = 2e6, 2e5
ROUGH, SUBCRITICAL = 1.04, 1.2            # upper ends: rough cylinder beyond the critical range, smooth one before it (method, section 2)
SOURCES = {'V': 'SRB', 'W': 'SRB', 'V2': 'SRB', 'K': 'K', 'X': 'X'}

# V2: DMS-DR-2277, PDF p. 37 table III and p. 39 fig. 2 (inches); the nozzle at the skirt is not dimensioned, taken in proportion to V
V2_LENGTH, V2_REFERENCE, V2_DIAMETER = 15.326, 8.683, 1.25
V2 = formula.body(shapes.round_cone(0.114, 18.167, 1.655, 0.625) + [(15.326 - 1.278, 0.625), (15.326 - 0.459, 1.690 / 2), (15.326 - 0.458, 0.5625), (15.326, 1.247 / 2)],
                  1.227, V2_DIAMETER, pointed=False)


def shape_of(name):
    return V2 if name == 'V2' else shapes.SHAPES[name]


def drag(mach_n, log_re):
    """(low, high) of the crossflow drag for the Reynolds number across the body."""
    if mach_n >= formula.FIG_1_MACH:
        return formula.first_drag(mach_n, log_re)
    low, high = formula.slow_drag(log_re)
    if log_re >= math.log10(TRANSCRITICAL):
        high = max(high, ROUGH)
    elif log_re >= math.log10(CRITICAL):
        low, high = min(low, critical_floor()), max(high, SUBCRITICAL)
    if mach_n <= formula.LOW_MACH:
        return low, high
    w = (mach_n - formula.LOW_MACH) / (formula.FIG_1_MACH - formula.LOW_MACH)
    return tuple((1 - w) * a + w * b for a, b in zip((low, high), formula.fast_drag(formula.FIG_1_MACH, log_re)))


def critical_floor():
    """Lowest smooth-cylinder value of figure 2 in the critical range."""
    steps = 101
    first, last = math.log10(CRITICAL), math.log10(TRANSCRITICAL)
    return min(formula.slow_drag(first + (last - first) * i / (steps - 1))[0] for i in range(steps))


def calculated(shape, mach, alpha, reynolds):
    """((C_N low, high), (centre least, most) from the nose in lengths)."""
    b = shape if isinstance(shape, dict) else shape_of(shape)
    ends = formula.body_loads(b, mach, alpha, reynolds, crossflow=drag).values()
    return tuple(sorted(v[0] for v in ends)), tuple(sorted(v[1] / b['length'] for v in ends))


def row(point, value, sigma, pair, stations=None):
    beyond = outside(value, pair)
    nearer = pair[0] if beyond < 0 else pair[1]
    clear = abs(value) > CLEAR * sigma
    return {**point, 'panel': point['group'], 'value': value, 'pair': pair, 'inside': beyond == 0, 'clear': clear,
            'ratio': 1.0 if beyond == 0 else (value / nearer if abs(nearer) > CLEAR * sigma else None),
            'width': pair[1] / pair[0] if pair[0] > 0 else math.inf, 'against': value if beyond == 0 else nearer, 'differs': abs(beyond) > CLEAR * sigma,
            'shift': outside(point['x'], stations) if clear and stations and 'x' in point else None}


def normal_row(point):
    pair, stations = calculated(point['shape'], point['mach'], point['alpha'], point['re'])
    return row(point, point['cn'], point['sigma'], pair, stations)


def axial_row(point):
    value = point['ca_zero'] * math.cos(math.radians(point['alpha']))**2
    return {**row(point, point['ca'], point['sigma_ca'], (value, value)), 'difference': point['ca'] - value}


def cell(point):
    return band(point['mach'], MACH_BANDS), band(point['alpha'], ALPHA_BANDS)


def deciding(point):
    """V2 sets the range beyond the critical Reynolds number only (section 5, rule 4)."""
    return point['group'] != 'V2' or point['re'] >= TRANSCRITICAL


def check(points):
    for p in points:
        if p['group'] not in SOURCES or not MEASURED_FROM <= p['mach'] <= MACH_BANDS[-1][1] or not ALPHA_BANDS[0][0] <= p['alpha'] <= ALPHA_BANDS[-1][1]:
            raise ValueError(f'outside the comparison: {p}')


def analyse(points, make=normal_row):
    """{(group, Mach band, angle band): verdict}; the V2 points below the limit appear as the group 'V2 low Re', report only."""
    check(points)
    groups = defaultdict(list)
    for p in points:
        groups[(p['group'] if deciding(p) else 'V2 low Re', *cell(p))].append(make(p))
    out = {}
    for key, rows in sorted(groups.items()):
        out[key] = {**verdict(rows), 'report_only': key[0] == 'V2 low Re'}
        if make is axial_row:
            out[key]['differences'] = (min(r['difference'] for r in rows), max(r['difference'] for r in rows))
    return out


def released(result):
    """{(Mach band, angle band): what the Ship may use}: every report on its own; one stop closes the cell."""
    out = {}
    for m in MACH_BANDS:
        for a in ALPHA_BANDS:
            found = {k[0]: v for k, v in result.items() if k[1:] == (m, a) and not v['report_only']}
            held = {g: v for g, v in found.items() if v['verdict'] != 'nothing to compare'}
            worst = max((v['verdict'] for v in held.values()), key=ORDER.index, default='nothing to compare')
            entry = {'verdict': worst, 'sources': sorted({SOURCES[g] for g in held}), 'stopped_by': sorted(g for g, v in held.items() if v['verdict'] != 'usable')}
            if worst == 'usable':
                shifts = [v['largest_shift'] for v in held.values() if v['largest_shift'] is not None]
                entry |= {'ratios': (min(v['range'][0] for v in held.values()), max(v['range'][1] for v in held.values())),
                          'shifts': (min(0.0, *shifts), max(0.0, *shifts)) if shifts else None,
                          'only_no_contradiction': any(v['only_no_contradiction'] for v in held.values())}
            out[m, a] = entry
    return out
