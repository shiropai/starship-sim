"""Checks of the damping formula and rehearsal of its comparison (C107 part 2e). No measurement is used: calculated values, changed on
purpose, stand in for them. Mach numbers, repeats, scatter and reading errors of the rehearsal are ASSUMED.

  python3 tools/c107_damping_check.py       exit 0 when every check and every rehearsal case does what it must
"""
import math
import sys

import numpy as np

import c107_damping as damping

LENGTH, NOSE = 124.0, 15.0
T = np.linspace(0, 1, 2001)
NOSES = {'ellipse': np.sqrt(1 - (1 - T)**2), 'cone': T, 'parabola': 2 * T - T**2}
SCATTER, READING = 0.05, 0.2
MACHS = {'ARL-TR-3169': (2.5,), 'ARL-TR-4929': (0.7, 0.9, 1.1, 1.3, 1.8, 2.5)}
FAILED = []


def check(name, good, detail=''):
    print('ok  ' if good else 'FAIL', name, detail)
    if not good:
        FAILED.append(name)


def near(a, b, tolerance):
    return abs(a - b) <= tolerance * abs(b)


def body(nose):
    return [(NOSE * t, 4.5 * r) for t, r in zip(T, NOSES[nose])] + [(LENGTH, 4.5)]


def volume_moment(profile, about):
    xs, rs = np.array(profile).T
    x = np.linspace(xs[0], xs[-1], 200001)
    y = math.pi * np.interp(x, xs, rs)**2 * (x - about)
    return float(np.sum((y[1:] + y[:-1]) / 2 * np.diff(x)))


def check_formula():
    base = math.pi * 4.5**2
    for nose in NOSES:
        profile = body(nose)
        for part in (0.4, 0.7):
            g = part * LENGTH
            turning = lambda x: x - g
            q_part, a_part, total = damping.closed_form(base, volume_moment(profile, g), LENGTH - g)
            turned = damping.slender_moment(profile, turning, about=g)
            check(f'{nose} {part}: C_mq part', near(turned, q_part, 1e-3), f'{turned:.0f} {q_part:.0f}')
            heave = damping.slender_moment(profile, lambda x: 0 * x, lambda x: 0 * x + 1, g)
            check(f'{nose} {part}: C_mad part', near(heave, a_part, 1e-3), f'{heave:.0f} {a_part:.0f}')
            both = damping.slender_moment(profile, turning, lambda x: 0 * x + 1, g)
            check(f'{nose} {part}: sum', near(both, total, 1e-3), f'{both / total:.6f}')
            old = damping.section_method_moment(profile, turning, g)
            check(f'{nose} {part}: section method is caught', not near(old, total, 0.2), f'ratio {old / total:.2f}')
    check('new centre of gravity', near(damping.slender_moment(body('cone'), lambda x: x - 80.0, lambda x: 0 * x + 1, 80.0), -base * (LENGTH - 80.0)**2, 1e-3))
    rod, half, c = [(0.0, 1.0), (20.0, 1.0)], 10.0, 1.2
    turned = damping.crossflow_moment(rod, lambda x: x - half, c, half)
    check('crossflow of a turning rod', near(turned, -c * half**4 / 2, 1e-5), f'{turned:.2f}')
    phi = lambda x: np.interp(x, [0, 60, 124], [1.0, -0.45, 0.77])
    xs, rs = np.array(body('cone')).T
    x = np.linspace(0, LENGTH, 400001)
    aw = math.pi * np.interp(x, xs, rs)**2 * phi(x)
    # Generalised damping of a mode: work of (d/dt + d/dx)[A w] with w = phi b' + V phi' b; the velocity terms are d(A phi)/dx + A phi'.
    work = float(np.sum((np.diff(aw) + (aw[1:] + aw[:-1]) / 2 / ((phi(x[1:]) + phi(x[:-1])) / 2) * np.diff(phi(x))) * (phi(x[1:]) + phi(x[:-1])) / 2))
    check('bending mode: A_b phi(L)^2', near(work, base * 0.77**2, 1e-3), f'{work / (base * 0.77**2):.6f}')
    check('TN D-1956 printed formula', near(damping.bending('basic')[0] * 1.763 * 0.214**2, 0.217**2 * 0.770**2, 1e-12))


def fake(change=lambda p: p['value'], spread=SCATTER):
    """Two shots per condition, `spread` either side of the calculated value; both reports hold the length 7 shots at Mach 2.5."""
    out = []
    for source, machs in MACHS.items():
        for length in damping.CENTRES if source == 'ARL-TR-3169' else (7,):
            for centre in 'FMR':
                for mach in machs:
                    for sign in (-1, 1):
                        p = {'set': 'P', 'source': source, 'figure': 'fake', 'length': length, 'centre': centre, 'mach': mach, 'reading': READING}
                        out.append({**p, 'value': change({**p, 'value': damping.spinner(length, centre) * (1 + sign * spread)})})
    for shape in ('basic', 'fins'):
        for mach in (0.7, 0.9, 1.1, 1.2, 1.6, 2.0, 2.87):
            p = {'set': 'Q', 'figure': 'fake', 'shape': shape, 'mach': mach, 'reading': 0.01}
            out.append({**p, 'value': change({**p, 'value': damping.bending(shape)[0]})})
    return out


def section_ratio(p):
    """Section method over the full result for the projectile (parabolic 2-calibre nose stands in for the ogive)."""
    g = damping.CENTRES[p['length']][p['centre']]
    profile = [(damping.NOSE * t, r / 2) for t, r in zip(T, NOSES['parabola'])] + [(p['length'], 0.5)]
    return damping.section_method_moment(profile, lambda x: x - g, g) / (-math.pi / 4 * (p['length'] - g)**2)


def rehearse():
    of = lambda name, f: lambda p: p['value'] * (f if p['set'] == name else 1.0)
    exact = damping.analyse(fake())
    check('same as the formula: no stop', not exact['stops'], str(exact['stops']))
    check('same as the formula: reprints agree', len(exact['reprints']) == 6 and all(c['agree'] for c in exact['reprints']))
    for f in (0.6, 1.6):
        got = damping.analyse(fake(of('P', f)))
        check(f'P times {f}: stop', not got['rigid body usable'] and 'P all' in got['stops'], got['stops'].get('P all', ''))
    for f in (0.5, 2.0):
        got = damping.analyse(fake(of('P', f)))
        check(f'q D / V mistaken for q D / 2V, times {f}: stop', 'P all' in got['stops'], got['stops'].get('P all', ''))
    got = damping.analyse(fake(of('P', -1.0)))
    check('opposite sign: not usable', got['stops'].get('P all', '').startswith('not usable'))
    got = damping.analyse(fake(of('Q', 0.6)))
    check('Q off, P good: P stays usable', got['rigid body usable'] and 'Q basic all' in got['stops'])
    half = lambda p: p['value'] * ({'F': 0.8, 'M': 1.0, 'R': 1.3}[p['centre']] if p['set'] == 'P' else 1.0)
    got, plain = damping.analyse(fake(half)), exact['groups']['P 1.2-2.5']['range']
    wide = got['groups']['P 1.2-2.5']['range']
    check('disagreement within the set widens the range', wide[0] < plain[0] and wide[1] > plain[1], f'{plain} -> {wide}')
    old = damping.analyse(fake(lambda p: p['value'] * (section_ratio(p) if p['set'] == 'P' else 1.0)))
    print('     section method:', {k: round(v['mean'], 2) for k, v in old['groups'].items() if k.startswith('P') and v['mean']})
    check('measurements that follow the section method: stop', not old['rigid body usable'], str(sorted(old['stops'])))
    check('  only the groups by centre of gravity see it: the errors average out in the others', not any(k in old['stops'] for k in ('P all', 'P 0.7-1.2', 'P 1.2-2.5')))
    one = damping.analyse(fake(lambda p: p['value'] + (5.0 if p['set'] == 'P' and p['source'] == 'ARL-TR-4929' and p['centre'] == 'M' else 0.0)))
    check('one reprint drawn wrong: stop', 'reprints' in one['stops'])
    twice = damping.analyse(fake())['groups']['P length 7']['points']
    check('shots printed twice count once', twice == 6 * 6, str(twice))
    loose = damping.analyse(fake(spread=0.14))  # two shots at +-0.14 have a standard deviation of 0.20
    rear = loose['groups']['P centre R']
    check('scatter of 20 %: the small values of the rear centre stay clear', rear['kept'] == rear['points'], f"{rear['kept']} of {rear['points']}, relative scatter {loose['relative scatter']['P 1.2-2.5']:.3f}")
    wild = damping.analyse(fake(spread=0.20))
    check('scatter above 25 %: not judged', wild['labels']['P 1.2-2.5'].startswith('scatter too large') and wild['groups']['P all']['kept'] == 0, wild['labels']['P 1.2-2.5'])
    check('set P is never called cross-checked', exact['labels']['P 1.2-2.5'] == 'no cross-check')
    s = lambda v, axis='pitch': {'set': 'S', 'axis': axis, 'centre': 'max q', 'mach': 1.2, 'alpha': 2, 'value': v, 'reading': 0.1}
    got = damping.negative_damping([s(0.9), s(-3.0), s(-1.0, 'yaw')])
    check('negative damping: largest positive coefficient only', got['yaw']['on arm^2'] is None and near(got['pitch']['on arm^2'], damping.kappa(1.0, 'max q')[0], 1e-12))
    got = damping.negative_damping([s(-0.04), s(-3.0)])
    check('a reading of -0.04 +- 0.1 can still be negative damping', near(got['pitch']['on arm^2'], damping.kappa(0.06, 'max q')[0], 1e-9))


if __name__ == '__main__':
    check_formula()
    rehearse()
    print('\n'.join(damping.table()))
    print('failed:', FAILED or 'none')
    sys.exit(bool(FAILED))
