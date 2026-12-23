"""C107 part 2e: pitch damping of slender bodies in the ascent, and its comparison with sets P, Q and S
(docs/findings/C107_2e_damping_method.md; rulings 58 and 60). It measures the size of the model error; it is not a validation.

  python3 tools/c107_damping.py table                  the calculated values, before any measurement is read
  python3 tools/c107_damping.py report POINTS OUTPUT   the comparison; POINTS is a JSON list of readings:
      P {set, source, figure, length, centre: F|M|R, mach, value, reading}      C_mq + C_mad on q D / V, D and pi D^2 / 4
      Q {set, figure, shape: basic|fins, mach, value, reading}                  C_hdot of TN D-1956, equation 5
      S {set, figure, axis: pitch|yaw, centre: lift-off|max q, mach, alpha, value, reading}   on q l / (2 V), l and the wing area

Damping is negative in P and S and positive in Q. In the formulas: density 1, flow speed 1, x from the nose.
"""
import json
import math
import sys

import numpy as np

from c107_compare import FEWEST_POINTS, RATIO_STEP, USABLE, judge, outward, verdict

STATIONS = 20000
# ARL-TR-3169 table 1, calibres from the nose; 2-calibre ogive and cylinder, flat base.
CENTRES = {5: {'F': 2.5, 'M': 3.0, 'R': 3.5}, 7: {'F': 3.251, 'M': 4.037, 'R': 4.812}, 9: {'F': 4.0, 'M': 5.038, 'R': 5.885}}
NOSE = 2.0
SEGMENTS = {'P': ((0.7, 1.2), (1.2, 2.5)), 'Q': ((0.7, 1.2), (1.2, 2.87))}
EDGE = 0.03
SAME_MACH = 0.05
FIRST_SOURCE, SECOND_SOURCE = 'ARL-TR-3169', 'ARL-TR-4929'
REPRINT_LIMIT = 3.0
TOO_SCATTERED = 0.25   # ruling 66: such a segment is not judged
# TN D-1956: reference radius and radius of the aft cylinder [ft], integral below equation 5, deflection of the base read from figure 5
# (two readings: 0.766 and 0.774 basic, 0.833 and 0.834 with fins; the nose is 1).
SATURN = {'reference_radius': 0.214, 'base_radius': 0.217, 'basic': (1.763, 0.770), 'fins': (1.718, 0.8335)}
BASE_DEFLECTION_ERROR = 0.006
# TM X-3336: wing area [m2], orbiter length [m]; figures 2 and 3 in orbiter lengths: tank diameter, nose, end and the two moment centres.
SHUTTLE = {'area': 0.05623, 'length': 0.4916, 'tank': 0.251, 'nose': 0.240, 'end': 1.684, 'centres': {'lift-off': 1.07, 'max q': 1.04}}


def norm(*parts):
    return math.sqrt(sum(p * p for p in parts))


def slender_moment(profile, w, w_rate=lambda x: 0.0 * x, about=0.0):
    """Moment about `about` of the section force (d/dt + V d/dx)[A w], integrated over the stations. Positive w is crossflow towards +z."""
    xs, rs = np.array(profile, float).T
    x = np.unique(np.concatenate([np.linspace(xs[0], xs[-1], STATIONS + 1), xs]))
    area = math.pi * np.interp(x, xs, rs)**2
    middle, dx = (x[1:] + x[:-1]) / 2, np.diff(x)
    force = np.diff(area * w(x)) + (area[1:] + area[:-1]) / 2 * w_rate(middle) * dx
    return -float(np.sum(force * (middle - about))) - float(area[0] * w(x[:1])[0] * (x[0] - about))


def section_method_moment(profile, w, about):
    """The first version of the method (static formula with the local angle of attack); wrong, kept as the counterexample."""
    xs, rs = np.array(profile, float).T
    x = np.linspace(xs[0], xs[-1], STATIONS + 1)
    area = math.pi * np.interp(x, xs, rs)**2
    middle = (x[1:] + x[:-1]) / 2
    return -float(np.sum(np.diff(area) * w(middle) * (middle - about)))


def crossflow_moment(profile, w, coefficient, about):
    """Moment of the crossflow drag: every section has C 1/2 w |w| times its width."""
    xs, rs = np.array(profile, float).T
    x = np.linspace(xs[0], xs[-1], STATIONS + 1)
    middle, dx = (x[1:] + x[:-1]) / 2, np.diff(x)
    speed = w(middle)
    return -float(np.sum(coefficient * np.interp(middle, xs, rs) * speed * np.abs(speed) * (middle - about) * dx))


def closed_form(base_area, volume_moment, arm):
    """(C_mq part, C_mad part, sum) for unit pitch rate; `volume_moment` is the integral of A (x - x_g) dx, `arm` is L - x_g."""
    return -(arm**2 * base_area - volume_moment), -volume_moment, -arm**2 * base_area


def damping_sum(arm, base_area, area, diameter):
    """C_mq + C_mad on q D / V: moment / (1/2 rho V^2 S D) for q D / V = 1. Independent of the nose shape and of the Mach number."""
    return -2 * base_area * arm**2 / (area * diameter**2)


def spinner(length, centre):
    return damping_sum(length - CENTRES[length][centre], math.pi / 4, math.pi / 4, 1.0)


def bending(shape):
    """C_hdot: generalised damping rho V pi r_b^2 H(L)^2 over rho V pi r_r^2 times the printed integral, and its error."""
    integral, deflection = SATURN[shape]
    value = (SATURN['base_radius'] / SATURN['reference_radius'])**2 * deflection**2 / integral
    return value, value * 2 * BASE_DEFLECTION_ERROR / deflection


def kappa(value, centre):
    """Damping of the shuttle stack over rho V A l^2, A the tank only, for l from the moment centre to the tank end and for the tank
    length. Positive value: negative damping."""
    s = SHUTTLE
    tank_area = math.pi / 4 * (s['tank'] * s['length'])**2
    base = s['end'] - s['centres'][centre]
    scale = value * s['area'] / (4 * tank_area)
    return scale / base**2, scale / (s['end'] - s['nose'])**2


def same_condition(points):
    """Lists of readings of one length, centre and Mach number (within SAME_MACH of the first of the list)."""
    groups = []
    for p in sorted(points, key=lambda p: (p.get('length', 0), p.get('centre', ''), p.get('shape', ''), p['mach'])):
        same = lambda q: all(p.get(k) == q.get(k) for k in ('length', 'centre', 'shape')) and p['mach'] - q['mach'] <= SAME_MACH
        if groups and same(groups[-1][0]):
            groups[-1].append(p)
        else:
            groups.append([p])
    return groups


def scatter(points):
    """Pooled standard deviation of repeated conditions, each value over the mean of its condition (ruling 66: the calculated values run
    from -4.5 to -50, so one absolute figure would hide the small ones); None when nothing was repeated."""
    groups = [g for g in same_condition(points) if len(g) > 1]
    freedom = sum(len(g) - 1 for g in groups)
    if not freedom:
        return None
    return math.sqrt(sum((p['value'] / (sum(q['value'] for q in g) / len(g)) - 1)**2 for g in groups for p in g) / freedom)


def segment_of(p):
    """The first segment that holds the point, so that a Mach number on the border counts once."""
    return next((s for s in SEGMENTS[p['set']] if s[0] - EDGE <= p['mach'] <= s[1] + EDGE), None)


def reprints(points):
    """The same shots in both reports (length 7, Mach 2.5): the second report only checks the reading of the first."""
    p_all = [p for p in points if p['set'] == 'P']
    first = [p for p in p_all if p['source'] == FIRST_SOURCE]
    twice = lambda p: p['source'] == SECOND_SOURCE and any(q['length'] == p['length'] and abs(q['mach'] - p['mach']) <= SAME_MACH for q in first)
    second = [p for p in p_all if twice(p)]
    checks = []
    for p in second:
        near = min((q for q in first if q['length'] == p['length'] and q['centre'] == p['centre']), key=lambda q: abs(q['value'] - p['value']), default=None)
        limit = REPRINT_LIMIT * norm(p['reading'], near['reading']) if near else 0.0
        checks.append({'centre': p['centre'], 'second': p['value'], 'first': near and near['value'], 'agree': bool(near) and abs(near['value'] - p['value']) <= limit})
    return [p for p in p_all if not twice(p)], checks


def rows_of(points):
    out = []
    for segment in {segment_of(p) for p in points} - {None}:
        inside = [p for p in points if segment_of(p) == segment]
        spread = scatter(inside)
        means = {id(p): sum(q['value'] for q in g) / len(g) for g in same_condition(inside) for p in g}
        for p in inside:
            calculated, own = (spinner(p['length'], p['centre']), 0.0) if p['set'] == 'P' else bending(p['shape'])
            error = norm(p['reading'], (spread or 0.0) * abs(means[id(p)]), own)
            report_only = p.get('shape') == 'fins' or (spread or 0.0) >= TOO_SCATTERED
            out.append({**p, 'item': 'damping', 'segment': segment, 'calculated': calculated, 'error': error, 'scatter': spread,
                        **judge({'item': 'damping', 'value': p['value'], 'report_only': report_only}, calculated, error, False)})
    return out


def summary(rows):
    kept = [r for r in rows if r['kept']]
    measured = sum(r['value'] for r in rows)
    ratio = sum(r['calculated'] for r in rows) / measured if measured else None
    opposite = sum(r['result'] < 0 for r in kept)
    return {'points': len(rows), 'kept': len(kept), 'mean': sum(r['result'] for r in kept) / len(kept) if kept else None,
            'verdict': 'not usable: opposite sign' if opposite else verdict(rows, False), 'opposite sign': opposite,
            'sum_ratio': ratio, 'sum_flag': ratio is not None and not USABLE[0] <= ratio <= USABLE[1],
            'range': outward(min(r['result'] for r in kept), max(r['result'] for r in kept), 1.0, RATIO_STEP) if kept else None}


def groups_of(rows):
    """Every segment and the whole set, and every centre of gravity and every length (ruling 66), because an error that follows the
    centre of gravity can average out."""
    named = {}
    for r in rows:
        band = f"{r['segment'][0]}-{r['segment'][1]}"
        keys = ['all', band] + ([f"centre {r['centre']}", f"length {r['length']}"] if r['set'] == 'P' else [])
        for k in keys:
            named.setdefault(f"{r['set']} {r.get('shape', '')} {k}".replace('  ', ' '), []).append(r)
    return {k: summary(v) for k, v in sorted(named.items())}


def negative_damping(points):
    """The largest negative damping that set S allows, value plus reading error (ruling 66), as kappa on the arm and on the length; None
    when even that is not negative."""
    out = {}
    for axis in ('pitch', 'yaw'):
        bad = [(p, kappa(p['value'] + p['reading'], p['centre'])) for p in points if p['set'] == 'S' and p['axis'] == axis and p['value'] + p['reading'] > 0]
        out[axis] = {name: max(k[i] for _, k in bad) if bad else None for i, name in enumerate(('on arm^2', 'on length^2'))}
    return out


def labels(rows):
    """One report and one family of shapes: nothing in set P is an independent check of the rest (ruling 66)."""
    out = {}
    for name, segments in SEGMENTS.items():
        for s in segments:
            inside = [r for r in rows if r['set'] == name and r['segment'] == s and r.get('shape') != 'fins']
            loose = any((r['scatter'] or 0.0) >= TOO_SCATTERED for r in inside)
            enough = sum(r['kept'] for r in inside) >= FEWEST_POINTS
            out[f'{name} {s[0]}-{s[1]}'] = 'scatter too large, no measurement to compare with' if loose else 'no cross-check' if enough else 'no measurement to compare with'
    return out


def analyse(points):
    kept, checks = reprints(points)
    found = groups_of(rows_of(kept)) | groups_of(rows_of([p for p in points if p['set'] == 'Q']))
    rows = rows_of(kept) + rows_of([p for p in points if p['set'] == 'Q'])
    failed = lambda v: 'stop' in v['verdict'] or v['verdict'].startswith('not usable')
    listed = lambda k, v: (' centre ' in k or ' length ' in k) and v['kept'] < FEWEST_POINTS  # ruling 66: too few points, only listed
    stops = {k: v['verdict'] for k, v in found.items() if failed(v) and not listed(k, v)}
    if not all(c['agree'] for c in checks):
        stops['reprints'] = 'the two reports differ by more than 3 reading errors: stop'
    return {'groups': found, 'stops': stops, 'rigid body usable': not any(k.startswith(('P', 'reprints')) for k in stops),
            'sum flags': [k for k, v in found.items() if v['sum_flag']], 'reprints': checks, 'negative damping': negative_damping(points),
            'labels': labels(rows), 'relative scatter': {f"{r['set']} {r['segment'][0]}-{r['segment'][1]}": r['scatter'] for r in rows}, 'rows': rows}


def table():
    for length, centres in CENTRES.items():
        yield f'P length {length}: ' + ', '.join(f'{c} {spinner(length, c):.2f}' for c in centres)
    for shape in ('basic', 'fins'):
        yield 'Q {}: {:.3f} +- {:.3f}'.format(shape, *bending(shape)) + (' (body only; the fins are not calculated)' if shape == 'fins' else '')
    for centre in SHUTTLE['centres']:
        yield 'S kappa for a coefficient of +1, {}: {:.4f} on arm^2, {:.4f} on length^2'.format(centre, *kappa(1.0, centre))


def report(source, output):
    with open(source) as f:
        points = json.load(f)
    result = {'note': 'Model error of the damping formula, not a validation. Ratios are calculated / measured. Set P is read from reprints [second hand].', **analyse(points)}
    with open(output, 'w') as f:
        json.dump(result, f, indent=1)
        f.write('\n')
    print(json.dumps({k: v for k, v in result.items() if k != 'rows'}, indent=1))


if __name__ == '__main__':
    if sys.argv[1] == 'table':
        print('\n'.join(table()))
    else:
        report(*sys.argv[2:4])
