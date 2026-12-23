"""Checks of the full-stack table of C107 part 2d (ruling 74, section 2). They catch errors of the program; they are not a validation.

Pass: every line `ok`; exits 1 otherwise. Every kept reading of the comparison bodies must lie inside the limits that the program for the
Starship gives that same body, each end of the crossflow drag with its own ratios; two readings of set W by the absolute error.
"""
import json
import math
import os
import sys

import c107_ascent as ascent
import c107_ascent_limits as limits
import c107_ascent_starship as starship

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
TINY = 1e-9
failed = []


def check(name, holds, note=''):
    print(f'{"ok " if holds else "BAD"} {name}{": " if note else ""}{note}')
    if not holds:
        failed.append(name)


def outside(table, rows_by_end, swap=False):
    """Kept readings that the limits do not contain."""
    found, count = [], 0
    for end, rows in rows_by_end.items():
        for r in (r for r in rows if r['kept']):
            kind = next(k for k, items in limits.POINTWISE.items() if r['item'] in items)
            alpha = 0.0 if r['item'] in ('CN slope', 'CP slope') else r['alpha']
            low, high, _, _ = limits.at(table, end, kind, r['mach'], alpha)
            if swap:
                low, high = 1 / high, 1 / low
            if limits.is_offset(r):
                ends = limits.coefficient(r['calculated'], (1.0, 1.0), limits.ZERO_OFFSET)
            elif kind == 'CP':
                ends = limits.centre(r['calculated'], (low, high))
            else:
                ends = limits.coefficient(r['calculated'], (low, high))
            count += 1
            if not ends[0] - TINY <= r['value'] <= ends[1] + TINY:
                found.append((end, r['shape'], r['mach'], r['item'], r['alpha']))
    return found, count


def main():
    with open(os.path.join(ROOT, 'data/reference/c107/ascent/comparison_final.json')) as f:
        c = json.load(f)
    table = limits.limits_table(c['rows'], c['bluntness'])

    lost, count = outside(table, c['rows'])
    check('every kept reading lies inside the limits of its own body', not lost and count > 1000, f'{count} readings, outside: {lost[:3]}')
    without = [r for rows in c['rows'].values() for r in rows if limits.is_offset(r)]
    check('two readings at each end are held by the absolute error', len(without) == 4, str([(r['alpha'], round(abs(r['value'] - r['calculated']), 3)) for r in without[:2]]))
    check('a division the wrong way round is caught', len(outside(table, c['rows'], swap=True)[0]) > 100)
    crossed = {'low': table['high'], 'high': table['low']}
    check('ratios of the wrong end are caught', len(outside(crossed, c['rows'])[0]) > 0)

    for name, published in c['ranges'].items():
        item, band = name.rsplit(' ', 1)
        segment = tuple(float(v) for v in band.split('-'))
        if not published['final']:
            continue
        both = [table[e][item][segment]['without the round nose'] for e in limits.ENDS]
        together = [min(b[0] for b in both), max(b[1] for b in both)]
        if name == 'CN 1.2-2.86':
            check(f'{name}: the two readings of set W no longer set the end', together[0] > 0.4, f'{both}')
            continue
        check(f'{name}: both ends together give the published range', all(abs(a - b) < 1e-6 for a, b in zip(together, published['final'])), f'{both}')

    inside = [limits.at(table, 'low', 'CN', m, 7.5)[:2] for m in (1.19, 1.2, 1.21)]
    check('a boundary Mach number takes the outer of both segments', inside[1][0] == min(i[0] for i in inside) and inside[1][1] == max(i[1] for i in inside), str(inside))
    zero, middle, large = (limits.at(table, 'low', 'CN', 1.0, a)[:2] for a in (0.0, 3.0, 5.0))
    check('below 5 deg both ranges count', middle == (min(zero[0], large[0]), max(zero[1], large[1])), str((zero, middle, large)))
    try:
        limits.at(table, 'low', 'CN', 6.0, 5.0)
        check('no range beyond the last segment', False)
    except ValueError:
        check('no range beyond the last segment', True)

    for nose, (length, tip) in starship.NOSES.items():
        points = starship.blunted_ogive(length, tip, 4.5)
        slopes = [(b[1] - a[1]) / (b[0] - a[0]) for a, b in zip(points, points[1:])]
        smooth = max(abs(math.atan(a) - math.atan(b)) for a, b in zip(slopes, slopes[1:]))
        check(f'nose {nose}: one smooth curve to the barrel', smooth < 0.05 and abs(slopes[-1]) < 0.01 and points[-1] == (length, 4.5), f'largest turn {smooth:.4f} rad')
    b = starship.stack('one')
    check('slope at zero angle is that of slender bodies', abs(starship.body_entry(b, table, 1.0, 0.0)['low']['C_N'] - 2.0) < 1e-6)
    # 2 (s^2 - r^2)^2 / (s R)^2 by hand: r = 4.38, s = 6.48 on the nose, r = 4.5, s = 8.3 on the barrel
    for which, expected in (('forward', 1.224), ('aft', 3.39)):
        case = next(starship.flap_cases(which))
        slender = 2 * starship.open_mass(case['radius'], case['span']) / b['area']
        share = starship.flap_calculated(which, 0.8, 0.0, 90.0, 'pitch')['filled']['low'][1] / slender
        check(f'{which} flaps straight out', abs(slender - expected) < 0.01 and 0.90 <= share <= 1.0, f'slender {slender:.3f} per radian, wing formula over it {share:.3f}')
    check('in the downwash of the forward flaps', starship.in_downwash(1.23, 3.39) == 3.39 - 1.23 and starship.in_downwash(1.0, 0.4) == 0.0)
    return 1 if failed else 0


if __name__ == '__main__':
    sys.exit(main())
