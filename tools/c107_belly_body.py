"""Body alone at 30 to 90 deg below Mach 5: formula, judgement of the measurements and output rule (C107 part 2b, docs/findings/C107_2b_belly_method.md).

NASA TR R-474 eq. 2.12 and 2.13 with both ends of the crossflow drag of section 2 of the method; C_A = C_A(0) cos^2 a (eq. 2.18).
A point: {group, shape, mach, alpha, re (on the diameter), cn, sigma, and optionally x (centre of pressure from the nose, in lengths),
ca, ca_zero (C_A of the same model and Mach number at zero angle), sigma_ca}; sigma_small and sigma_ca_small are the smaller errors of the
second judgement (ruling 88). Ratios are MEASURED / CALCULATED.
"""
import math
from collections import defaultdict

import c107_ascent_formula as formula
import c107_ascent_shapes as shapes
from c107_belly_compare import CLEAR, FEWEST, ORDER, band, outside, verdict

MACH_BANDS = ((0.0, 0.8), (0.8, 1.2), (1.2, 2.86), (2.86, 5.0))
ALPHA_BANDS = ((30.0, 60.0), (60.0, 90.0))
LEAST_MACH, MEASURED_FROM = 0.2, 0.4
TRANSCRITICAL, CRITICAL = 2e6, 2e5
ROUGH, SUBCRITICAL = 1.04, 1.2            # upper ends: rough cylinder beyond the critical range, smooth one before it (method, section 2)
SOURCES = {'V': 'SRB', 'W': 'SRB', 'V2': 'SRB', 'K': 'K', 'X': 'X', 'B': 'B'}

# V2: DMS-DR-2277, PDF p. 37 table III and p. 39 fig. 2 (inches); the nozzle at the skirt is not dimensioned, taken in proportion to V
V2_LENGTH, V2_REFERENCE, V2_DIAMETER = 15.326, 8.683, 1.25
V2 = formula.body(shapes.round_cone(0.114, 18.167, 1.655, 0.625) + [(15.326 - 1.278, 0.625), (15.326 - 0.459, 1.690 / 2), (15.326 - 0.458, 0.5625), (15.326, 1.247 / 2)],
                  1.227, V2_DIAMETER, pointed=False)

# B: DMS-DR-1228, configuration B1 alone, PDF p. 28 fig. 2, p. 18 and 14 (inches): sphere .979, cone 31 deg 15 min, cone 14 deg, cylinder.
# No centre of pressure: the moment reference is 60 % of the length in the text and in figure 10, 12.29 in with 17.46 in in the data headings.
# No axial force: nothing was measured at zero angle. No errors are given: .03 as for K (assumed, ruling 91).
B_LENGTH, B_DIAMETER, B_ERROR = 17.981, 3.524, 0.03
B = formula.body(shapes.round_cone(0.979, 31.25, 3.026 - 1.749, 2.652 / 2) + [(3.026, B_DIAMETER / 2), (B_LENGTH, B_DIAMETER / 2)], 9.75, B_DIAMETER, pointed=False)
OWN = {'V2': V2, 'B': B}


def shape_of(name):
    return OWN[name] if name in OWN else shapes.SHAPES[name]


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


def calculated(shape, mach, alpha, reynolds, crossflow=drag):
    """((C_N low, high), (centre least, most) from the nose in lengths)."""
    b = shape if isinstance(shape, dict) else shape_of(shape)
    ends = formula.body_loads(b, mach, alpha, reynolds, crossflow=crossflow).values()
    return tuple(sorted(v[0] for v in ends)), tuple(sorted(v[1] / b['length'] for v in ends))


def row(point, value, sigma, pair, stations=None):
    beyond = outside(value, pair)
    nearer = pair[0] if beyond < 0 else pair[1]
    clear = abs(value) > CLEAR * sigma
    return {**point, 'panel': point['group'], 'value': value, 'pair': pair, 'inside': beyond == 0, 'clear': clear,
            'ratio': 1.0 if beyond == 0 else (value / nearer if abs(nearer) > CLEAR * sigma else None),
            'width': pair[1] / pair[0] if pair[0] > 0 else math.inf, 'against': value if beyond == 0 else nearer, 'differs': abs(beyond) > CLEAR * sigma,
            'shift': outside(point['x'], stations) if clear and stations and 'x' in point else None}


def normal_row(point, crossflow=drag):
    pair, stations = calculated(point['shape'], point['mach'], point['alpha'], point['re'], crossflow)
    return row(point, point['cn'], point['sigma'], pair, stations)


def wide_row(point):
    """With the wider upper ends of ruling 70: listed next to the result, report only."""
    return normal_row(point, None)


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


def smaller_errors(point):
    """The same point with the smaller of its two errors (ruling 88, section 2.5)."""
    return {**point, **{k: point[f'{k}_small'] for k in ('sigma', 'sigma_ca') if k in point}}


def worst_of(verdicts):
    return max((v for v in verdicts if v in ORDER), key=ORDER.index, default='nothing to compare')


def judge(points, make):
    """One report in one cell: as a whole and at every single Mach number, each with the larger and the smaller error. Any stop holds;
    the widest range and the largest shift of the centre count."""
    runs = []
    for version in (points, [smaller_errors(p) for p in points]):
        rows = [make(p) for p in version]
        by_mach = defaultdict(list)
        for r in rows:
            by_mach[r['mach']].append(r)
        runs.append((verdict(rows), {m: verdict(v)['verdict'] for m, v in by_mach.items()}))
    wholes = [w for w, _ in runs]
    counted = [w for w in wholes if 'range' in w]
    shifts = [abs(w['largest_shift']) for w in counted if w['largest_shift'] is not None]
    return {'verdict': worst_of([v for w, single in runs for v in (w['verdict'], *single.values())]), 'whole': [w['verdict'] for w in wholes], 'by_mach': [single for _, single in runs],
            'points': len(points), 'used': min(w['used'] for w in wholes), 'range': (min(w['range'][0] for w in counted), max(w['range'][1] for w in counted)) if counted else None,
            'largest_shift': max(shifts) if shifts else None, 'only_no_contradiction': any(w['only_no_contradiction'] for w in counted)}


def grouped(points):
    check(points)
    groups = defaultdict(list)
    for p in points:
        groups[(p['group'] if deciding(p) else 'V2 low Re', *cell(p))].append(p)
    return sorted(groups.items())


def analyse(points, make=normal_row):
    """{(group, Mach band, angle band): verdict}; the V2 points below the limit appear as the group 'V2 low Re', report only."""
    return {key: {**judge(found, make), 'report_only': key[0] == 'V2 low Re'} for key, found in grouped(points)}


def analyse_axial(points):
    """As `analyse`, with the differences measured - calculated. At 60 to 90 deg the calculated value nears 0: no ratio, no verdict."""
    out = {}
    for key, found in grouped(points):
        differences = [axial_row(p)['difference'] for p in found]
        judged = judge(found, axial_row) if key[2] == ALPHA_BANDS[0] else {'verdict': 'not checked', 'points': len(found)}
        out[key] = {**judged, 'report_only': key[0] == 'V2 low Re', 'differences': (min(differences), max(differences))}
    return out


def released(result):
    """{(Mach band, angle band): what the Ship may use}: every report on its own; one stop closes the cell. Below Mach 0.8 the cell is report
    only without FEWEST usable points of V2 beyond the critical Reynolds number (ruling 88, section 2.4)."""
    out = {}
    for m in MACH_BANDS:
        for a in ALPHA_BANDS:
            found = {k[0]: v for k, v in result.items() if k[1:] == (m, a) and not v['report_only']}
            held = {g: v for g, v in found.items() if v['verdict'] != 'nothing to compare'}
            worst = worst_of([v['verdict'] for v in held.values()])
            sources = sorted({SOURCES[g] for g in held})
            entry = {'verdict': worst, 'sources': sources, 'stopped_by': sorted(g for g, v in held.items() if v['verdict'] != 'usable')}
            if worst == 'usable':
                shifts = [v['largest_shift'] for v in held.values() if v['largest_shift'] is not None]
                enough = m != MACH_BANDS[0] or held.get('V2', {'used': 0})['used'] >= FEWEST
                entry |= {'ratios': (min(v['range'][0] for v in held.values()), max(v['range'][1] for v in held.values())),
                          'shifts': (-max(shifts), max(shifts)) if shifts else None, 'single_shape': len(sources) == 1, 'report_only': not enough,
                          'only_no_contradiction': any(v['only_no_contradiction'] for v in held.values())}
            out[m, a] = entry
    return out


def released_axial(result):
    """{(Mach band, angle band): {verdict, ratios or None, differences}}: one stop at 30 to 60 deg closes that cell; above it only differences."""
    out = {}
    for key in sorted({k[1:] for k in result}):
        found = [v for k, v in result.items() if k[1:] == key and not v['report_only']]
        if not found:
            continue
        differences = min(v['differences'][0] for v in found), max(v['differences'][1] for v in found)
        if key[1] == ALPHA_BANDS[1]:
            out[key] = {'verdict': 'not checked', 'ratios': None, 'differences': differences}
            continue
        held = [v for v in found if v['verdict'] != 'nothing to compare']
        worst = worst_of([v['verdict'] for v in held])
        ratios = (min(v['range'][0] for v in held), max(v['range'][1] for v in held)) if worst == 'usable' else None
        out[key] = {'verdict': worst, 'ratios': ratios, 'differences': differences}
    return out


def axial_output(value, entry):
    """(least, most) of the axial force of the Ship from its calculated `value`: ratio or difference, whichever goes further out."""
    if entry['verdict'] not in ('usable', 'not checked'):
        raise ValueError(f"no axial force: {entry['verdict']}")
    ends = [value + d for d in entry['differences']] + [value * r for r in entry['ratios'] or (1.0,)]
    return min(ends), max(ends)
