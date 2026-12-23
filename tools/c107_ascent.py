"""C107 part 2d: comparison of the ascent formula with wind-tunnel sets K, L, M, V, W, X, O, AA, AB, AC and N (docs/findings/C107_2d_ascent_method.md,
sections 4 and 5; rulings 49 to 52, 58 to 64). It measures the size of the model error; it is not a validation.

  python3 tools/c107_ascent.py errors                 table of the reports' own errors, before any coefficient is read
  python3 tools/c107_ascent.py report POINTS OUTPUT   the comparison; POINTS is a JSON list of readings:
      {set, shape, mach, item: CN | Cm | CP, alpha, value, reading, alpha_reading, figure, reynolds (optional)}
      CP: distance from the nose, body lengths; items `CN slope` [1/rad] and `CP slope` are derivatives at zero angle printed as such (AA)

Set N (its figure 4 was seen early) can only widen a range and is run last. Every result is computed at both ends of the crossflow drag;
a set is usable only when it is at both.
"""
import json
import math
import sys

import numpy as np

import c107_ascent_formula as formula
import c107_ascent_shapes as shapes
import c107_shock_expansion as shock_expansion
from c107_compare import ERROR_MULTIPLE, FEWEST_POINTS, RATIO_STEP, SHIFT_STEP, USABLE, judge, outward, verdict

ALPHA_TOP, ALPHA_EDGE, SLOPE_TOP = 15.0, 0.5, 4.0
SEGMENTS = ((0.3, 0.8), (0.8, 1.2), (1.2, 2.86), (2.86, 5.05))  # set AA was measured at 5.05
LABEL_BANDS = {'0.4-1.2': lambda m: m <= 1.2, '1.2-1.5': lambda m: 1.2 <= m < 1.5, '1.5-2.86': lambda m: 1.5 <= m <= 2.86, '2.86-3.9': lambda m: 2.86 < m <= 3.9, '3.9-5.0': lambda m: m > 3.9}
MACH_EDGE = 0.01
NOTHING = 'no measurement to compare with; no other segment is borrowed'
INTERPOLATION = 0.25  # share of the step between two bare-body readings counted as error of the value between them
SEEN = 'N'
WIDE_RATIO, WIDE_SHIFT = 2.0, 0.10  # ends of one point further apart than this cannot test anything (ruling 73)
POINTED, BLUNT, SAME_ANGLE = 'K N1C1', 'K N4C1', 0.5  # same cylinder, two noses; nominal angles agree within this [deg]
SLOPE_ITEMS = {'CN slope': 'CN', 'CP slope': 'CP'}
WIDENS_ONLY = 'AE'              # near relative of N; never a cross-check
REPORT = {'K': 'KLO', 'L': 'KLO', 'O': 'KLO', 'M': 'M', 'V': 'VW', 'W': 'VW', 'X': 'X', 'AA': 'AA', 'AB': 'AB', 'AC': 'AC', 'AD': 'AD', 'AE': 'AE', 'N': 'N'}
SAME_SHAPE = 'AB'  # another test of the shape K N1C1: repeats the measurement, not an independent shape
NOT_INDEPENDENT = 'KLO'
HIGH_SEGMENT, LAST_WING_MACH = SEGMENTS[-1], 2.0  # wings above Mach 2.86: set O ends at 2.0, so its last Mach number goes with N (ruling 62)
SHIFTS = ('CP', 'CP slope')


def norm(*parts):
    return math.sqrt(sum(p * p for p in parts))


def within(mach, band):
    return band[0] - MACH_EDGE <= mach <= band[1] + MACH_EDGE


def body_name(shape):
    return shapes.WINGS[shape][0] if shape in shapes.WINGS else shape


def loads(shape, mach, alpha, end, slope=formula.lifting_line_slope, reynolds=None):
    """(C_N, C_m) of the bare body, or C_N added by the wings and None."""
    group = shape.split()[0]
    b = shapes.SHAPES[body_name(shape)]
    re = reynolds or shapes.REYNOLDS[group][mach]
    if shape in shapes.WINGS:
        return formula.wing_increment(b, shapes.WINGS[shape][1], mach, alpha, re, slope)[end], None
    cn, x = formula.body_loads(b, mach, alpha, re)[end]
    x_ref, unit = shapes.reference(shape)
    return cn, cn * (x_ref - x) / unit


def centre(shape, cn, cm):
    x_ref, unit = shapes.reference(shape)
    return (x_ref - cm / cn * unit) / shapes.SHAPES[shape]['length']


def centre_error(shape, cn, cm, cn_error, cm_error):
    _, unit = shapes.reference(shape)
    return norm(cm_error / cn, cm * cn_error / cn**2) * unit / shapes.SHAPES[shape]['length']


def fit(alphas, values):
    """Least-squares slope per radian and its standard error from the scatter."""
    x, y = np.radians(alphas), np.array(values)
    dx = x - x.mean()
    slope = float(dx @ y / (dx @ dx))
    rest = y - y.mean() - slope * dx
    return slope, math.sqrt(float(rest @ rest) / max(len(x) - 2, 1) / float(dx @ dx)), dx / float(dx @ dx)


def alpha_error(p):
    slow = shapes.ALPHA_ERROR_SLOW if p['mach'] < 0.8 else {}
    return slow.get(p['set'], shapes.ALPHA_ERROR.get(p['set'], 0.0))


def point_error(p, end, n_error, slope_rule):
    """Error of one reading: balance, reading and angle of attack times the calculated slope."""
    k = 0 if p['item'] == 'CN' else 1
    balance = shapes.balance_error(p['set'], p['mach'], n_error)[k]
    step = 0.5
    at = lambda a: total(p['shape'], p['mach'], a, end, slope_rule, p.get('reynolds'))[k]
    steepness = (at(p['alpha'] + step) - at(p['alpha'] - step)) / (2 * step)
    return norm(balance, p['reading'], norm(alpha_error(p), p['alpha_reading']) * steepness)


def total(shape, mach, alpha, end, slope_rule, reynolds=None):
    """Loads of the shape as it was measured, wings with their body."""
    if shape not in shapes.WINGS:
        return loads(shape, mach, alpha, end, reynolds=reynolds)
    added, _ = loads(shape, mach, alpha, end, slope_rule)
    b = shapes.SHAPES[body_name(shape)]
    return added + formula.body_loads(b, mach, alpha, shapes.REYNOLDS[shape.split()[0]][mach])[end][0], None


def calculated(p, end):
    return loads(p['shape'], p['mach'], p['alpha'], end, reynolds=p.get('reynolds'))


def row(p, item, value, calculated, error):
    kind = 'CP' if item in SHIFTS else item
    listed = p['shape'].startswith(shapes.REPORT_ONLY)
    return {'set': p['set'], 'shape': p['shape'], 'mach': p['mach'], 'item': item, 'alpha': p['alpha'], 'value': value, 'calculated': calculated,
            'error': error, **judge({'item': kind, 'value': value}, calculated, error, False), **({'kept': False} if listed else {})}


def partner(points, p):
    """The other coefficient, or the body without wings, at the same angle within both reading errors."""
    best = min(points, key=lambda q: abs(q['alpha'] - p['alpha']), default=None)
    return best if best and abs(best['alpha'] - p['alpha']) <= max(p['alpha_reading'] + best['alpha_reading'], 0.05) else None


def bare_at(points, p):
    """Body without wings at the angle of a winged reading: its own point if there is one, else linear between the two neighbours, zero at zero
    angle by symmetry. A quarter of the step between the neighbours is added to the error; beyond the last neighbour there is no value."""
    same = partner(points, p)
    if same:
        return same
    alpha = p['alpha']
    known = sorted(points, key=lambda q: q['alpha'])
    above = next((q for q in known if q['alpha'] > alpha), None)
    if above is None or alpha < 0:
        return None
    below = next((q for q in reversed(known) if 0 < q['alpha'] < alpha), {**above, 'alpha': 0.0, 'value': 0.0, 'reading': 0.0})
    share = (alpha - below['alpha']) / (above['alpha'] - below['alpha'])
    value = below['value'] + share * (above['value'] - below['value'])
    return {**above, 'alpha': alpha, 'value': value, 'reading': norm(max(above['reading'], below['reading']), INTERPOLATION * (above['value'] - below['value']))}


def body_rows(series, end, n_error):
    """C_N, centre of pressure and both slopes of one shape at one Mach number."""
    cn, cm, cp = (sorted(series.get(k, []), key=lambda p: p['alpha']) for k in ('CN', 'Cm', 'CP'))
    err = lambda p: point_error(p, end, n_error, formula.lifting_line_slope)
    calc = lambda p, k: calculated(p, end)[k]
    usable = lambda p: -ALPHA_EDGE <= p['alpha'] <= ALPHA_TOP + ALPHA_EDGE
    out = [row(p, 'CN', p['value'], calc(p, 0), err(p)) for p in cn if usable(p)]
    for p in (p for p in cn if usable(p) and p['alpha'] > ALPHA_EDGE and p['value'] > 0):
        other = partner(cm, p)
        if other:
            out.append(row(p, 'CP', centre(p['shape'], p['value'], other['value']), centre(p['shape'], calc(p, 0), calc(p, 1)),
                           centre_error(p['shape'], p['value'], other['value'], err(p), err(other))))
    for p in (p for p in cp if usable(p) and p['alpha'] > ALPHA_EDGE):
        cn_calc, _ = calculated(p, end)
        balance = shapes.balance_error(p['set'], p['mach'], n_error)[1] * shapes.reference(p['shape'])[1] / shapes.SHAPES[p['shape']]['length'] / cn_calc
        out.append(row(p, 'CP', p['value'], centre(p['shape'], *calculated(p, end)), norm(balance, p['reading'])))
    return out + slope_rows(cn, cm, end, n_error) + derivative_rows(series, n_error)


def wing_slope_at_zero(p, end, slope_rule):
    step = 0.1  # deg
    return loads(p['shape'], p['mach'], step, end, slope_rule)[0] / math.radians(step)


def zero_angle(p):
    """Limit of the formula at zero angle, where only the potential term is left: the slope per radian or the centre [body lengths]."""
    b = shapes.SHAPES[body_name(p['shape'])]
    slope, x = formula.at_zero(b, p['mach'])
    if p['shape'] in shapes.WINGS:
        slope += wing_slope_at_zero(p, 'low', formula.lifting_line_slope)
    return slope if p['item'] == 'CN slope' else x / b['length']


def derivative_rows(series, n_error=0.020):
    """Derivatives at zero angle printed in the report (sets AA, AD, AE, N)."""
    out = []
    for p in series.get('CN slope', []) + series.get('CP slope', []):
        force_error, centre_d = shapes.derivative_error(p['set'], p['mach'], n_error)
        if p['item'] == 'CN slope':
            out.append(row({**p, 'alpha': 0.0}, 'CN slope', p['value'], zero_angle(p), norm(force_error, p['reading'])))
        else:
            out.append(row({**p, 'alpha': 0.0}, 'CP slope', p['value'], zero_angle(p), norm(centre_d / shapes.SHAPES[p['shape']]['length'], p['reading'])))
    return out


def fitted(points, k, end, n_error, value=lambda p: p['value'], calc=None):
    """Measured slope, calculated slope at the same angles, error (larger of balance and reading carried over, and scatter)."""
    calc = calc or (lambda p: calculated(p, end)[k])
    alphas = [p['alpha'] for p in points]
    slope, scatter, weights = fit(alphas, [value(p) for p in points])
    carried = norm(*(w * point_error(p, end, n_error, formula.lifting_line_slope) for w, p in zip(weights, points)))
    return slope, fit(alphas, [calc(p) for p in points])[0], max(scatter, carried)


def small(points):
    chosen = [p for p in points if abs(p['alpha']) <= SLOPE_TOP + ALPHA_EDGE]
    return chosen if len(chosen) >= FEWEST_POINTS else []


def slope_rows(cn, cm, end, n_error):
    forces, moments = small(cn), small(cm)
    if not forces:
        return []
    p = {**forces[0], 'alpha': 0.0}
    force = fitted(forces, 0, end, n_error)
    out = [row(p, 'CN slope', *force)]
    if moments and force[0] > 0:
        moment = fitted(moments, 1, end, n_error)
        out.append(row(p, 'CP slope', centre(p['shape'], force[0], moment[0]), centre(p['shape'], force[1], moment[1]),
                       centre_error(p['shape'], force[0], moment[0], force[2], moment[2])))
    return out


def wing_rows(winged, bare, end, n_error, slope_rule):
    """C_N added by the wings and its slope; both readings carry their own error."""
    pairs = [(p, bare_at(bare, p)) for p in sorted(winged, key=lambda p: p['alpha'])]
    pairs = [(p, q) for p, q in pairs if q]
    calc = lambda p: loads(p['shape'], p['mach'], p['alpha'], end, slope_rule)[0]
    both = lambda p, q: norm(point_error(p, end, n_error, slope_rule), point_error(q, end, n_error, slope_rule))
    out = [row(p, 'wing CN', p['value'] - q['value'], calc(p), both(p, q)) for p, q in pairs if -ALPHA_EDGE <= p['alpha'] <= ALPHA_TOP + ALPHA_EDGE]
    near = [(p, q) for p, q in pairs if abs(p['alpha']) <= SLOPE_TOP + ALPHA_EDGE]
    if len(near) >= FEWEST_POINTS:
        alphas = [p['alpha'] for p, _ in near]
        slope, scatter, weights = fit(alphas, [p['value'] - q['value'] for p, q in near])
        carried = norm(*(w * both(p, q) for w, (p, q) in zip(weights, near)))
        out.append(row({**near[0][0], 'alpha': 0.0}, 'wing CN slope', slope, fit(alphas, [calc(p) for p, _ in near])[0], max(scatter, carried)))
    return out


def printed_wing_slopes(winged, bare, end, n_error, slope_rule):
    """Slope added by the fins where the report prints slopes only (set N): with fins minus without."""
    out = []
    for p in winged:
        for q in bare:
            calc = wing_slope_at_zero(p, end, slope_rule)
            balance = shapes.derivative_error(p['set'], p['mach'], n_error)[0]
            out.append(row({**p, 'alpha': 0.0}, 'wing CN slope', p['value'] - q['value'], calc, norm(balance, balance, p['reading'], q['reading'])))
    return out


def rows_at(points, end, n_error=0.020, slope_rule=formula.lifting_line_slope):
    series = {}
    for p in points:
        series.setdefault((p['set'], p['shape'], p['mach'], p.get('reynolds')), {}).setdefault(p['item'], []).append(p)
    out = []
    for (name, shape, mach, re), items in series.items():
        if shape in shapes.WINGS:
            bare = next((s['CN'] for s in (series.get((name, body_name(shape), mach, re)), series.get(('K', 'K N1C1', mach, re)) if name == 'O' else None) if s and 'CN' in s), [])
            out += wing_rows(items.get('CN', []), bare, end, n_error, slope_rule)
            own_body = series.get((name, body_name(shape), mach, re), {})
            out += printed_wing_slopes(items.get('CN slope', []), own_body.get('CN slope', []), end, n_error, slope_rule)
        elif name != 'O':  # the body of O is that of K and serves only for the difference
            out += body_rows(items, end, n_error)
    return out


def summary(rows):
    shift = rows[0]['item'] in SHIFTS
    kept = [r for r in rows if r['kept']]
    measured = sum(r['value'] for r in rows)
    total_ratio = None if shift or not measured else sum(r['calculated'] for r in rows) / measured
    return {'points': len(rows), 'kept': len(kept), 'mean': sum(r['result'] for r in kept) / len(kept) if kept else None, 'verdict': verdict(rows, shift),
            'sum_ratio': total_ratio, 'sum_flag': total_ratio is not None and not USABLE[0] <= total_ratio <= USABLE[1]}


def verdicts(by_end):
    """Every set and item, over all Mach numbers and in each segment, at both ends."""
    out = {}
    for end, rows in by_end.items():
        for band in (None, *SEGMENTS):
            groups = {}
            for r in rows:
                if band is None or within(r['mach'], band):
                    groups.setdefault((r['set'], r['item']), []).append(r)
            for (name, item), chosen in sorted(groups.items()):
                out[f"{name} {item} {'all' if band is None else f'{band[0]}-{band[1]}'} {end}"] = summary(chosen)
    return out


def stopping(found):
    return {k: v['verdict'] for k, v in found.items() if 'stop' in v['verdict'] or v['verdict'] == 'not usable'}


def against_both(low, high):
    """One reading against both ends (ruling 73, section 3): between them it does not count against the formula, but it is no test either when
    they are far apart; outside them it is judged against the nearer end, however far apart they are."""
    a, b, value = low['calculated'], high['calculated'], low['value']
    shift = low['item'] in SHIFTS
    wide = abs(a - b) > WIDE_SHIFT if shift else min(abs(a), abs(b)) * WIDE_RATIO < max(abs(a), abs(b)) or a * b < 0
    slack = 1e-9 * max(abs(a), abs(b))
    if min(a, b) - slack <= value <= max(a, b) + slack:
        return {**low, 'where': 'between, too wide' if wide else 'between', 'result': 0.0 if shift else 1.0, 'kept': low['kept'] and high['kept'] and not wide, 'beyond': False,
                'untested': low['kept'] and high['kept'] and wide}
    nearer = min(low, high, key=lambda r: abs(r['calculated'] - value))
    return {**nearer, 'where': 'outside', 'untested': False}


def between_verdicts(by_end):
    """The rule of ruling 73 for every set and item, over all Mach numbers and in each segment."""
    joined = [against_both(a, b) for a, b in zip(*(by_end[e] for e in formula.ENDS), strict=True)]
    out = {}
    for band in (None, *SEGMENTS):
        groups = {}
        for r in joined:
            if band is None or within(r['mach'], band):
                groups.setdefault((r['set'], r['item']), []).append(r)
        for (name, item), chosen in sorted(groups.items()):
            kept, untested = [r for r in chosen if r['kept']], sum(r['untested'] for r in chosen)
            outside = [r['result'] for r in kept if r['where'] == 'outside']
            says = verdict(chosen, item in SHIFTS)
            if untested and len(kept) < FEWEST_POINTS and 'stop' not in says:
                says = 'the ends are too far apart: no ability to test'
            out[f"{name} {item} {'all' if band is None else f'{band[0]}-{band[1]}'}"] = {
                'points': len(chosen), 'kept': len(kept), 'between': sum(r['where'] == 'between' for r in kept), 'too wide to test': untested, 'outside': len(outside),
                'mean': sum(r['result'] for r in kept) / len(kept) if kept else None, 'mean outside': sum(outside) / len(outside) if outside else None, 'verdict': says}
    return out


def bluntness(points):
    """What the round nose of set K changes against the pointed one, at the smallest angle both have (ruling 73, section 1.5): per segment the
    extremes of the ratio of C_N / alpha and of the shift of the centre [body lengths]. Above Mach 2.0 there is no such measurement."""
    pick = lambda shape, item, mach: [p for p in points if p['shape'] == shape and p['item'] == item and p['mach'] == mach and p['alpha'] > ALPHA_EDGE]
    found = {'CN': {}, 'CP': {}}
    for mach in shapes.K_RE:
        for item in found:
            pairs = [(b, min(pick(POINTED, item, mach), key=lambda p: abs(p['alpha'] - b['alpha']), default=None)) for b in sorted(pick(BLUNT, item, mach), key=lambda p: p['alpha'])]
            pair = next(((b, p) for b, p in pairs if p and abs(b['alpha'] - p['alpha']) <= SAME_ANGLE), None)
            if pair:
                b, p = pair
                found[item][mach] = b['value'] / b['alpha'] / (p['value'] / p['alpha']) if item == 'CN' else b['value'] - p['value']
    out = {}
    for item, values in found.items():
        for band in SEGMENTS:
            own = {m: v for m, v in values.items() if within(m, band)}
            borrowed = not own and band == HIGH_SEGMENT
            own = own or ({m: v for m, v in values.items() if within(m, SEGMENTS[-2])} if borrowed else {})
            if own:
                out[f'{item} {band[0]}-{band[1]}'] = {'least': min(own.values()), 'most': max(own.values()), 'at Mach': {f'{m:g}': round(v, 4) for m, v in own.items()},
                                                      **({'note': 'no measurement of a round nose here; taken from the segment before'} if borrowed else {})}
    return out


def blunter(limits, change, shift):
    """Range at zero angle of pointed noses made valid for a round one; it can only widen."""
    if not limits or not change:
        return limits
    low, high = limits
    ends = (low - change['most'], high - change['least']) if shift else (low / change['most'], high / change['least'])
    return outward(min(low, ends[0]), max(high, ends[1]), 0.0 if shift else 1.0, SHIFT_STEP if shift else RATIO_STEP)


def edges(rows, final, shift):
    """The reading behind each end of a range, before the outward rounding; cones of 30 deg and more are flagged (ruling 70)."""
    if not final:
        return None
    name = lambda r: {'set': r['set'], 'shape': r['shape'], 'mach': r['mach'], 'alpha': r['alpha'], 'result': round(r['result'], 4),
                      **({'flag': 'cone of 30 to 40 deg'} if r['set'] == 'AD' and float(r['shape'].split()[1].split('+')[0]) >= 30 else {})}
    neutral = 0.0 if shift else 1.0
    low, high = min(rows, key=lambda r: r['result']), max(rows, key=lambda r: r['result'])
    return {'low': name(low) if low['result'] < neutral else 'exact agreement', 'high': name(high) if high['result'] > neutral else 'exact agreement'}


def ranges(by_end, blunt=None):
    """Per item and segment: outermost kept point of the sets not seen early, then what N adds."""
    out = {}
    everything = [r for rows in by_end.values() for r in rows if r['kept']]
    for item in dict.fromkeys(r['item'] for rows in by_end.values() for r in rows):
        shift = item in SHIFTS
        for band in SEGMENTS:
            inside = [r for r in everything if r['item'] == item and within(r['mach'], band)]
            if item.startswith('wing') and band == HIGH_SEGMENT:
                inside += [r for r in everything if r['item'] == item and r['set'] != SEEN and r['mach'] == LAST_WING_MACH]
            distinct = lambda rows: len({(r['shape'], r['mach'], r['alpha']) for r in rows})
            fresh, seen = [r for r in inside if r['set'] != SEEN], [r for r in inside if r['set'] == SEEN]
            limits = lambda rows: outward(min(r['result'] for r in rows), max(r['result'] for r in rows), 0.0 if shift else 1.0, SHIFT_STEP if shift else RATIO_STEP)
            first = limits(fresh) if distinct(fresh) >= FEWEST_POINTS else None
            final = limits(fresh + seen) if first and seen else first
            says = None if not seen else 'no unseen set to widen' if not first else 'no contradiction' if final == first else 'widened'
            machs = {r['mach'] for r in fresh}
            change = (blunt or {}).get(f'{SLOPE_ITEMS.get(item)} {band[0]}-{band[1]}')
            edge = next((e for e in band if machs and all(abs(m - e) <= MACH_EDGE for m in machs)), None)
            out[f'{item} {band[0]}-{band[1]}'] = {'without N': first, 'final': final, 'N': says, 'points': distinct(fresh), **({'only at Mach': edge} if edge else {}), **({'note': NOTHING} if not final and not formula.FIRST_VERSION else {}),
                                                   **({} if formula.FIRST_VERSION else {'set by': edges(fresh + seen, final, shift)}),
                                                   **({'with a round nose': blunter(final, change, shift)} if final and change and not formula.FIRST_VERSION else {})}
    return out


def labels(by_end):
    """How far each band is cross-checked by independent bodies with at least three clear points (ruling 62)."""
    out = {}
    rows = [r for r in by_end[formula.ENDS[0]] if r['kept'] and r['set'] not in (SEEN, WIDENS_ONLY)]
    for item in dict.fromkeys(r['item'] for r in by_end[formula.ENDS[0]]):
        for name, holds in LABEL_BANDS.items():
            count = {}
            for r in rows:
                if r['item'] == item and holds(r['mach']):
                    count[REPORT[r['set']]] = count.get(REPORT[r['set']], 0) + 1
            have = {k for k, n in count.items() if n >= FEWEST_POINTS}
            free = have - {NOT_INDEPENDENT, SAME_SHAPE}
            text = 'cross-checked' if len(free) >= 2 else 'no fully independent cross-check' if len(have) >= 2 else 'no cross-check' if have else 'no measurement to compare with'
            if item.startswith('wing') and not have and name == '2.86-5.0':
                text = f'no cross-check (set O at Mach {LAST_WING_MACH:g} and N)'
            out[f'{item} {name}'] = {'label': text, 'clear points': count}
    return out


def averages(by_end):
    """Mean result of every shape and Mach number, so that a disagreement inside a set shows (ruling 64)."""
    out = {}
    for end, rows in by_end.items():
        groups = {}
        for r in rows:
            if r['kept']:
                groups.setdefault(f"{r['shape']} {r['item']} M {r['mach']:g}", []).append(r['result'])
        for k, v in groups.items():
            out.setdefault(k, {})[end] = round(sum(v) / len(v), 4)
    return out


def error_of_reading(p, end, n_error=0.020):
    """Standard deviation of the noise put on one reading: the printed bound (or none) with the reading errors."""
    if p['item'] in ('CN slope', 'CP slope'):
        force_error, centre_d = shapes.derivative_error(p['set'], p['mach'], n_error)
        return norm(p['reading'], force_error if p['item'] == 'CN slope' else centre_d / shapes.SHAPES[p['shape']]['length'])
    if p['item'] == 'CP':
        return p['reading']
    return point_error(p, end, n_error, formula.lifting_line_slope)


def noise_only(points, share=0.5, runs=6, seed=64):
    """Ranges that errors of measurement alone would give: calculated values with normal noise of `share` times the printed error, at the
    angles, Mach numbers and shapes of `points` (ruling 64, section 2.4). Outermost of `runs` draws, and how many of them stop."""
    rng = np.random.default_rng(seed)
    clean = []
    for p in points:
        if p['item'] in ('CN slope', 'CP slope'):
            value = zero_angle(p)
        elif p['item'] == 'CP':
            value = centre(p['shape'], *calculated(p, 'low'))
        else:
            value = total(p['shape'], p['mach'], p['alpha'], 'low', formula.lifting_line_slope, p.get('reynolds'))[0 if p['item'] == 'CN' else 1]
        clean.append(({**p, 'value': value}, share * error_of_reading(p, 'low')))
    found, stops = {}, 0
    for _ in range(runs):
        noisy = [{**p, 'value': p['value'] + float(rng.normal(0.0, sigma))} for p, sigma in clean]
        rows = {end: rows_at(noisy, end) for end in formula.ENDS}
        stops += bool(stopping(between_verdicts(rows)))
        for k, v in ranges(rows).items():
            if v['final']:
                old = found.get(k, v['final'])
                found[k] = (min(old[0], v['final'][0]), max(old[1], v['final'][1]))
    return {'share of the printed error': share, 'draws': runs, 'draws that stop': stops, 'ranges': found}


def second_order(points, **options):
    """Pointed bodies from Mach 1.5 against the second-order slope: only reported, in no range (ruling 73). Also the readings it has no value for."""
    def has_value(p):
        try:
            formula.at_zero(shapes.SHAPES[p['shape']], p['mach'])
            return True
        except ValueError:  # no supersonic flow on the nose
            return False
    chosen = [p for p in points if p['shape'] not in shapes.WINGS and p['mach'] >= shock_expansion.LOWEST_MACH - MACH_EDGE and shapes.SHAPES[p['shape']]['pointed']]
    with formula.second_order_slope():
        usable = [p for p in chosen if has_value(p)]
        by_end = {end: rows_at(usable, end, **options) for end in formula.ENDS}
    return {'verdicts': verdicts(by_end), 'between the ends': between_verdicts(by_end), 'averages': averages(by_end),
            'no value': sorted({f"{p['shape']} M {p['mach']:g}" for p in chosen if p not in usable})}


def analyse(points, **options):
    by_end = {end: rows_at(points, end, **options) for end in formula.ENDS}
    found, new = verdicts(by_end), between_verdicts(by_end)
    old_stops, stops = stopping(found), stopping(new)
    released = [k for k in old_stops if k.rsplit(' ', 1)[0] not in stops]
    return {'verdicts': found, 'stops': old_stops, 'between the ends': new, 'new stops': stops, 'stopped by the old rule only': released,
            'sum flags': [k for k, v in found.items() if v['sum_flag']], 'ranges': ranges(by_end, bluntness(points)), 'bluntness': bluntness(points),
            'labels': labels(by_end), 'averages': averages(by_end), 'rows': by_end}


def error_table():
    """Lines of the table for the supervisor: what the balance alone allows, from calculated coefficients only."""
    first = {'K': 'K N2C1', 'L': 'L N7C1C3', 'M': 'M ogive 5+6', 'V': 'V clean', 'W': 'W clean', 'X': 'X 4+3', 'AB': 'AB O/C', 'AC': 'AC body 1', 'N': 'N 0 fins'}
    yield 'set | Mach | balance C_N, C_m | C_N at 4, 8, 15 deg | clear from [deg] | slope: value, error with 5 points | centre at 15 deg: error / length'
    for name, shape in first.items():
        for mach in shapes.REYNOLDS[name]:
            e_n, e_m = shapes.balance_error(name, mach)
            cn = {a: loads(shape, mach, a, 'low') for a in (*range(1, 16),)}
            clear = next((a for a in cn if cn[a][0] >= ERROR_MULTIPLE * e_n), None)
            alphas = [-4, -2, 0, 2, 4]
            slope, _, w = fit(alphas, [loads(shape, mach, a, 'low')[0] for a in alphas])
            none = name in shapes.NO_STATEMENT
            yield ' | '.join([name, f'{mach:g}', 'none printed' if none else f'{e_n:.3f}, {e_m:.3f}', ', '.join(f'{cn[a][0]:.2f}' for a in (4, 8, 15)),
                              '-' if none else str(clear or 'never'), f"{slope:.2f}, {'-' if none else f'{norm(*(w * e_n)):.2f}'}",
                              '-' if none else f'{centre_error(shape, *cn[15], e_n, e_m):.3f}'])


def report(source, output):
    with open(source) as f:
        points = json.load(f)
    result = {'note': 'Model error of the ascent formula, not a validation. Ratios are calculated / measured; centres are calculated - measured in body lengths.',
              **analyse(points), 'second-order slope, only reported': second_order(points), 'listed only': {'N balance error 0.20': analyse(points, n_error=0.20)['ranges'],
                                                 'wings with slope pi A / 2': {k: v for k, v in analyse(points, slope_rule=formula.wing_slope)['verdicts'].items() if 'wing' in k}},
              'without the cones of 10, 33 and 40 deg of AD, reference only, narrows nothing': analyse([p for p in points if p['set'] != 'AD' or p['shape'].startswith('AD 20')])['ranges'],
              'noise only': [noise_only(points, share) for share in (1 / 3, 0.5, 1.0)]}
    with open(output, 'w') as f:
        json.dump(result, f, indent=1)
        f.write('\n')
    print(json.dumps({k: result[k] for k in ('new stops', 'stopped by the old rule only', 'sum flags', 'ranges', 'bluntness', 'labels', 'noise only')}, indent=1))


if __name__ == '__main__':
    if sys.argv[1] == 'errors':
        print('\n'.join(error_table()))
    else:
        report(*sys.argv[2:4])
