"""Checks of the ascent formula and rehearsal of its comparison (C107 part 2d). No measured coefficient is used: the calculated ones,
changed on purpose, stand in for the measurements. The angles of attack and the reading errors below are ASSUMED for the rehearsal.

  python3 tools/c107_ascent_check.py        exit 0 when every check and every rehearsal case does what it must
"""
import json
import math
import os
import sys

import c107_ascent as ascent
import c107_ascent_formula as formula
import c107_ascent_shapes as shapes

ALPHAS = {'X': (0, 5, 10, 15), 'AB': (5, 10, 15), 'AC': tuple(range(-10, 11))}
USUAL_ALPHAS = (-4, -2, 0, 2, 4, 6, 8, 10, 12, 15)
READING, READING_ALPHA = 0.02, 0.05
PLANFORM_X = {1: 3.340, 2: 3.476, 3: 2.155, 4: 3.614, 5: 5.080, 6: 4.065, 7: 4.893}  # square inches, TM X-311 fig. 1(a); some digits are blurred
STORED = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../data/reference/c107/ascent/')
LATER = ('AD', 'AE', 'N')   # read after the first comparison
FAILED = []


def check(name, good, detail=''):
    print('ok  ' if good else 'FAIL', name, detail)
    if not good:
        FAILED.append(name)


def derivatives(shape):
    group = shape.split()[0]
    p = {'set': group, 'shape': shape, 'alpha': 0.0, 'reading': 0.005, 'alpha_reading': 0.0}
    b = shapes.SHAPES[shape]
    for mach in shapes.REYNOLDS[group]:
        known = [ascent.zero_angle({**p, 'mach': mach, 'item': item}) for item in ('CN slope', 'CP slope')]
        for item, value in zip(('CN slope', 'CP slope'), known):
            if value is not None:
                yield {**p, 'mach': mach, 'item': item, 'value': value}


def fake(change=lambda p: p, ends=formula.ENDS):
    """Readings that agree with the formula (mean of the chosen ends), each passed through `change`."""
    out = []
    names = [n for n in shapes.SHAPES if n != 'O'] + list(shapes.WINGS)
    for shape in names:
        group = shape.split()[0]
        if group in ('AA', 'AD', 'AE'):
            out += [change(p) for p in derivatives(shape)]
            continue
        for mach in shapes.REYNOLDS[group]:
            for alpha in ALPHAS.get(group, USUAL_ALPHAS):
                both = [ascent.total(shape, mach, alpha, end, formula.lifting_line_slope) for end in ends]
                p = {'set': group, 'shape': shape, 'mach': mach, 'alpha': alpha, 'reading': READING, 'alpha_reading': READING_ALPHA}
                out.append(change({**p, 'item': 'CN', 'value': sum(b[0] for b in both) / len(both)}))
                if both[0][1] is not None:
                    unit = shapes.reference(shape)[1] if group == 'AC' else 1.0  # its moments are on the body length
                    out.append(change({**p, 'item': 'Cm', 'reading': READING / unit, 'value': sum(b[1] for b in both) / len(both)}))
    return out


def scaled(chosen, factor, wings=False):
    """Loads of the chosen readings times `factor`; with `wings`, only the part the wings add."""
    def change(p):
        if not chosen(p):
            return p
        if p['item'] == 'CP slope':
            return p
        if not wings:
            return {**p, 'value': p['value'] * factor}
        added = sum(ascent.loads(p['shape'], p['mach'], p['alpha'], e)[0] for e in formula.ENDS) / 2
        return {**p, 'value': p['value'] + (factor - 1) * added}
    return change


def moved(chosen, shift):
    """Centre of pressure moved aft by `shift` body lengths."""
    def change(p):
        if p['item'] == 'CP slope' and chosen(p):
            return {**p, 'value': p['value'] + shift}
        if p['item'] != 'Cm' or not chosen(p):
            return p
        cn = sum(ascent.loads(p['shape'], p['mach'], p['alpha'], e)[0] for e in formula.ENDS) / 2
        return {**p, 'value': p['value'] - cn * shift * shapes.SHAPES[p['shape']]['length'] / shapes.reference(p['shape'])[1]}
    return change


def in_set(name):
    return lambda p: p['set'] == name


def stopped(result, start):
    return sorted({k.rsplit(' ', 1)[0] for k in result['new stops'] if k.startswith(start)})


def crossflow_ends():
    """Ruling 70: the high end below crossflow Mach 0.5 is a function of the Mach number alone."""
    machs = [0.05 * i for i in range(1, 10)]
    same = all(formula.drag(m, 5.0)[1] == formula.drag(m, 7.0)[1] for m in machs)
    check('high end the same at Reynolds numbers of 1e5 and 1e7', same, ', '.join(f'{formula.drag(m, 7.0)[1]:.3f}' for m in machs))
    check('high end never below the low end', all(formula.drag(m, q)[1] >= formula.drag(m, q)[0] - 1e-9 for m in machs + [0.6, 1.0, 2.0] for q in (4.5, 5.0, 6.0, 6.9)))
    for shape, mach in (('K N1C1', 0.9), ('K N1C1', 2.0)):
        ahead, behind = (formula.body_loads(shapes.SHAPES[shape], mach, a, 1e6) for a in (6.0, -6.0))
        check(f'negative angle mirrors the positive one, Mach {mach}', all(abs(ahead[e][0] + behind[e][0]) < 1e-2 * abs(ahead[e][0]) and abs(ahead[e][1] - behind[e][1]) < 1e-2 for e in formula.ENDS))


def formulas():
    for nose, printed in PLANFORM_X.items():
        mine = shapes.SHAPES[f'X {nose}+0']['plan']
        check(f'planform of TM X-311 nose {nose}', abs(mine / printed - 1) < 0.02, f'{mine:.3f} / printed {printed}')
    b = shapes.SHAPES['K N1C1']
    base_volume = b['base'] * (b['length'] - b['x_potential'])  # equation 2.13: the potential moment is volume - base (length - x)
    volume = sum(math.pi * ((r1 + r2) / 2)**2 * (x2 - x1) for (x1, r1), (x2, r2) in zip(shapes.ogive(3.0, n=2000), shapes.ogive(3.0, n=2000)[1:])) + math.pi / 4 * 7
    check('potential centre against the volume form of eq. 2.13', abs(base_volume / volume - 1) < 1e-3, f'{base_volume:.4f} {volume:.4f}')
    slope = formula.body_loads(b, 0.9, 0.01, 3.8e5)['low'][0] / math.radians(0.01)
    check('slender-body slope 2 per radian', abs(slope - 2) < 0.01, f'{slope:.4f}')
    for r, s in ((4.5, 6.6), (4.5, 8.3)):
        wing = {'radius': r, 'span': s - r, 'chord': 10.0, 'panels': 2 * (s - r) * 10.0}
        aspect = (2 * wing['span'])**2 / wing['panels']
        mine = (1 + r / s)**2 * formula.wing_slope(aspect, 0.8) * wing['panels'] / (math.pi * r**2)
        exact = 2 * (s**2 - r**2)**2 / (s * r)**2
        check(f'wing-body slope equals the added-mass form, s = {s}', abs(mine / exact - 1) < 1e-9, f'{mine:.3f}')
    r, s = 1.696, 3.27
    four = s**2 + r**4 / s**2 - 2 * r**2
    check('four fins carry as much as two', abs(four / ((s**2 - r**2)**2 / s**2) - 1) < 1e-9 and formula.many_fins(r, s, 8) > 1, f'eight / four = {formula.many_fins(r, s, 8):.3f}')
    check('many fins of free plates: limit 2^(1 - 4 / n) of a full circle', abs(formula.many_fins(1e-9, 1.0, 8) - 2**0.5) < 1e-6, f'{formula.many_fins(1e-9, 1.0, 8):.4f}')
    low = formula.lifting_line_slope(0.1, 0.5) / formula.wing_slope(0.1, 0.5)
    check('TN 3911 slope tends to pi A / 2', abs(low - 1) < 0.01, f'{low:.4f}')
    for m in (0.39999, 0.49999, 1.39999, 1.59999):
        a, c = formula.drag(m, 5.0), formula.drag(m + 2e-5, 5.0)
        check(f'crossflow drag without a jump at Mach {m + 1e-5:.1f}', max(abs(x - y) for x, y in zip(a, c)) < 0.01, f'{a} {c}')
    for name, (base, w) in shapes.WINGS.items():
        aspect = (2 * w['span'])**2 / w['panels']
        sweep = math.degrees(math.atan2(w['chord'] - (w['panels'] / w['span'] - w['chord']), 2 * w['span']))
        print(f'     {name}: exposed aspect ratio {aspect:.2f}; slope, frozen rule / TN 3911 at Mach 0.6 and 0.9:',
              ', '.join(f'{formula.wing_slope(aspect, m):.2f} / {formula.lifting_line_slope(aspect, m, sweep):.2f}' for m in (0.6, 0.9)))


def near(a, b):
    """Equal up to the rounding of the stored file."""
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(near(a[k], b[k]) for k in a)
    if isinstance(a, (list, tuple)) and isinstance(b, (list, tuple)):
        return len(a) == len(b) and all(near(x, y) for x, y in zip(a, b))
    if isinstance(a, float) or isinstance(b, float):
        return a is not None and b is not None and abs(a - b) <= 6e-5 * max(1.0, abs(b))
    return a == b


def first_comparison():
    """The first formula still gives the stored comparison of 2026-12-23 (its readings only; no reading of a later set)."""
    with open(STORED + 'points.json') as f:
        points = [p for p in json.load(f) if p['set'] not in LATER]
    with open(STORED + 'comparison.json') as f:
        stored = json.load(f)
    formula.FIRST_VERSION = True
    try:
        again = json.loads(json.dumps(ascent.analyse(points)))
    finally:
        formula.FIRST_VERSION = False
    for part in ('verdicts', 'stops', 'sum flags', 'ranges', 'labels', 'averages', 'rows'):
        check(f'first comparison comes out again: {part}', near(again[part], stored[part]))


def ruling_73():
    """Ends too far apart, the round nose, and the second-order slope that enters nothing."""
    low = {'item': 'CN', 'value': 1.5, 'calculated': 1.0, 'kept': True, 'beyond': False, 'result': 1 / 1.5}
    high = {**low, 'calculated': 2.1, 'result': 2.1 / 1.5}
    one = ascent.against_both(low, high)
    check('between ends a factor 2.1 apart: not kept, listed as untested', not one['kept'] and one['untested'])
    one = ascent.against_both(low, {**high, 'calculated': 1.9})
    check('between ends a factor 1.9 apart: kept, no error', one['kept'] and one['result'] == 1.0)
    one = ascent.against_both({**low, 'value': 4.2, 'result': 1 / 4.2}, {**high, 'value': 4.2, 'result': 0.5})
    check('outside ends far apart: judged against the nearer end', one['kept'] and one['result'] == 0.5)
    shift = {'item': 'CP', 'value': 0.5, 'calculated': 0.44, 'kept': True, 'beyond': False, 'result': -0.06}
    one = ascent.against_both(shift, {**shift, 'calculated': 0.55, 'result': 0.05})
    check('centres 0.11 lengths apart: untested', one['untested'] and not one['kept'])
    rows = [{'set': 'K', 'shape': 'K N1C1', 'mach': 0.6, 'alpha': a, 'error': 0.0, **low} for a in (8, 10, 12)]
    found = ascent.between_verdicts({'low': rows, 'high': [{**r, 'calculated': 2.1} for r in rows]})
    check('a set of untested points does not pass', all('no ability' in v['verdict'] for v in found.values()), str({k: v['verdict'] for k, v in found.items()}))
    pointed = [{'set': 'K', 'shape': s, 'mach': 0.6, 'item': i, 'alpha': a, 'value': v} for s, i, a, v in
               (('K N1C1', 'CN', 8.0, 0.8), ('K N4C1', 'CN', 8.1, 0.891), ('K N1C1', 'CP', 8.0, 0.4), ('K N4C1', 'CP', 8.1, 0.3), ('K N4C1', 'CN', 12.0, 9.0))]
    change = ascent.bluntness(pointed)
    check('round nose: ratio of C_N / alpha 1.1 and shift -0.1 at the smallest common angle', abs(change['CN 0.3-0.8']['most'] - 1.1) < 1e-9 and abs(change['CP 0.3-0.8']['least'] + 0.1) < 1e-9)
    for limits, name in (((0.9, 1.2), 'CN'), ((-0.02, 0.03), 'CP')):
        wider = ascent.blunter(limits, change[f'{name} 0.3-0.8'], name == 'CP')
        check(f'round nose only widens: {name}', wider[0] <= limits[0] and wider[1] >= limits[1] and wider != limits, f'{limits} to {wider}')
    data = fake()
    before = ascent.analyse(data)['ranges']
    ascent.second_order(data)
    check('the second-order listing leaves the formula and the ranges as they were', ascent.analyse(data)['ranges'] == before)


def rehearsal():
    r = ascent.analyse(fake())
    check('perfect data: no stop', not r['new stops'], str(r['new stops'])[:200])
    print('     the old rule would stop:', sorted(r['stops']))
    for ends in (('low',), ('high',), ('low', 'low', 'high'), ('low', 'high', 'high')):
        found = ascent.analyse(fake(ends=ends))['new stops']
        check(f'data between the ends ({", ".join(ends)}): no stop', not found, str(found)[:200])
    print('     half the width of the crossflow drag band, seen as an error:', {k: v['final'] for k, v in r['ranges'].items()})
    exact = ascent.analyse(fake(ends=('low',)))['rows']['low']
    worst = {shift: max(abs(x['result'] - (0 if shift else 1)) for x in exact if x['kept'] and (x['item'] in ascent.SHIFTS) == shift) for shift in (True, False)}
    check('perfect data of one end: that end gives no error at every kept point', worst[True] < 1e-9 and worst[False] < 1e-3, f'{worst} (the body of set O is that of K at another Reynolds number)')
    for k, v in r['labels'].items():
        print('     label', k, v['label'], v['clear points'])
    base = r['ranges']
    for name in ('K', 'L', 'M', 'V', 'W', 'X', 'AA', 'AB', 'AC'):
        for factor in (0.6, 1.6):
            s = stopped(ascent.analyse(fake(scaled(in_set(name), factor))), name)
            check(f'set {name} measured x {factor}: stops', bool(s), ', '.join(s))
    r = ascent.analyse(fake(scaled(in_set('K'), 0.85)))
    check('set K x 0.85: no stop, range wider', not r['new stops'] and r['ranges']['CN 0.3-0.8']['without N'][1] > base['CN 0.3-0.8']['without N'][1], str(r['ranges']['CN 0.3-0.8']))
    r = ascent.analyse(fake(lambda p: scaled(in_set('K'), 1.3 if p['shape'] in ('K N1C1', 'K N3C1') else 0.8)(p)))
    check('shapes of set K disagree x 0.8 and x 1.3: range wider', r['ranges']['CN 0.3-0.8']['final'][0] <= 0.8 and r['ranges']['CN 0.3-0.8']['final'][1] >= 1.25, f"{r['ranges']['CN 0.3-0.8']} stops {stopped(r, 'K')}")
    r = ascent.analyse(fake(lambda p: scaled(in_set('M'), 1.3 if p['mach'] < 2 else 0.8)(p)))
    check('set M disagrees between Mach numbers: range wider', r['ranges']['CN 1.2-2.86']['final'][0] <= 0.8 and r['ranges']['CN 1.2-2.86']['final'][1] >= 1.25, str(r['ranges']['CN 1.2-2.86']))
    for name in ('K', 'L', 'M', 'V', 'W', 'X', 'AB', 'AC', 'N'):
        for shift in (0.05, -0.05):
            s = stopped(ascent.analyse(fake(moved(in_set(name), shift))), name)
            check(f'centre of set {name} moved by {shift}: stops', bool(s), ', '.join(s))
    r = ascent.analyse(fake(scaled(in_set('N'), 0.85)))
    check('set N x 0.85: widens', any(v['N'] == 'widened' for v in r['ranges'].values()) and not r['new stops'], str({k: v['N'] for k, v in r['ranges'].items() if v['N']}))
    check('set N x 0.85: the ranges without N stay', all(v['without N'] == base[k]['without N'] for k, v in r['ranges'].items()))
    check('set N x 0.6: stops', bool(stopped(ascent.analyse(fake(scaled(in_set('N'), 0.6))), 'N')))
    for factor in (0.6, 1.6):
        s = stopped(ascent.analyse(fake(scaled(lambda p: p['shape'].startswith('O'), factor, wings=True))), 'O')
        check(f'wings of set O x {factor}: stops', bool(s), ', '.join(s))
    s = stopped(ascent.analyse(fake(scaled(lambda p: p['shape'].startswith('O'), -1.0, wings=True))), 'O')
    check('wings of set O of opposite sign: stops', bool(s), ', '.join(s))
    bare = [{'alpha': a, 'value': v, 'reading': 0.05, 'alpha_reading': 0.1} for a, v in ((8.0, 0.4), (12.0, 0.8))]
    at = lambda alpha: ascent.bare_at(bare, {'alpha': alpha, 'alpha_reading': 0.1})
    check('body between two readings: linear, zero at zero angle, none beyond the last', abs(at(10.0)['value'] - 0.6) < 1e-12 and abs(at(4.0)['value'] - 0.2) < 1e-12
          and at(8.1) is bare[0] and at(13.0) is None and at(10.0)['reading'] > 0.1)
    s = stopped(ascent.analyse(fake(moved(in_set('AA'), 0.05))), 'AA')
    check('centre at zero angle of set AA moved by 0.05: stops', bool(s), ', '.join(s))
    flat = [x for x in r['rows']['low'] if x['shape'].startswith(shapes.REPORT_ONLY)]
    check('flat cylinders of set M and the frustum body are only reported', len(flat) > 0 and not any(x['kept'] for x in flat))
    check('segment 2.86-5.05 of the slope does not rest on Mach 2.86 alone', 'only at Mach' not in r['ranges']['CN slope 2.86-5.05'])
    without = ascent.analyse([p for p in fake() if p['set'] in 'KLM'])
    check('without set AA it would, and says so', without['ranges']['CN slope 2.86-5.05'].get('only at Mach') == 2.86, str(without['ranges']['CN slope 2.86-5.05']))
    check('Mach 3.9 to 5 is not called cross-checked', r['labels']['CN 3.9-5.0']['label'] != 'cross-checked', r['labels']['CN 3.9-5.0']['label'])
    for share in (1 / 3, 0.5, 1.0):
        noise = ascent.noise_only(fake(), share)
        print(f"     noise only, {share:.2f} of the printed error: {noise['draws that stop']} of {noise['draws']} draws stop;", noise['ranges'])
        if share < 1:
            check(f'noise of {share:.2f} of the printed error: no stop', noise['draws that stop'] == 0)
    s = stopped(ascent.analyse(fake(scaled(in_set('V'), 0.1))), 'V')
    check('set V nearly zero, below its own error: the points are kept and stop', bool(s), ', '.join(s))


if __name__ == '__main__':
    crossflow_ends()
    formulas()
    first_comparison()
    ruling_73()
    rehearsal()
    sys.exit(f'failed: {FAILED}' if FAILED else 0)
