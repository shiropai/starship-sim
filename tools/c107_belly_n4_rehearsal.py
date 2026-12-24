"""Rehearsal of the last comparison of part 2b (set N4, ruling 78) with made-up points at the conditions of the test. No coefficient of N4 is used.

    python3 tools/c107_belly_n4_rehearsal.py
"""
import functools
import random

import c107_belly_compare as compare
import c107_belly_models as models

SEEDS = 20
SIGMA, STATION_SIGMA = 0.03, 0.01      # C_N on the area of the report [assumed: the report leaves the accuracy blank]
CONDITIONS = [(f'N4 {fin}', m, float(a)) for fin in ('F2', 'F3') for m in (0.6, 0.9, 1.2, 1.46, 2.74, 4.96) for a in range(50, 91, 4)]
STEEP = compare.ALPHA_BANDS[1]


def made_up(value, noise=None, station=0.0):
    points = []
    for i, (panel, mach, alpha) in enumerate(CONDITIONS):
        pair, stations = compare.calculated(panel, mach, alpha)
        shaken = (lambda s: noise.gauss(0, s)) if noise else (lambda s: 0.0)
        points.append({'group': 'N4', 'panel': panel, 'mach': mach, 'alpha': alpha, 'sigma': SIGMA, 'value': value(pair, i) + shaken(SIGMA),
                       'station': (stations[1] + station if station > 0 else stations[0] + station if station < 0 else sum(stations) / 2) + shaken(STATION_SIGMA)})
    return points


def outcome(points):
    result = compare.analyse(points)
    return result, compare.steep_output(result)


def main():
    compare.calculated = functools.lru_cache(maxsize=None)(compare.calculated)
    bands, good = compare.MACH_BANDS, True
    everything = {bands[0]: 'report only', **{b: 'output' for b in bands[1:]}}

    def expect(name, holds, detail=''):
        nonlocal good
        good &= bool(holds)
        print('ok ' if holds else 'BAD', name, detail)

    for name, span in (('F2', 1.055), ('F3', 0.703)):
        case, angle = models.n4_fin(name)
        area = (case['chord'] + case['tip']) / 2 * case['span']
        sheet = {'F2': 0.0059, 'F3': 0.00392}[name] * 144
        expect(f'{name}: the area of the sheet, flap angle 60 deg', abs(area - sheet) < 0.01 * sheet and abs(angle - 60.0) < 1e-9 and case['span'] == span, f'{area:.3f} sq in')
    middle = lambda part: lambda pair, i: pair[0] + part * (pair[1] - pair[0])
    for part in (0.0, 0.5, 1.0):
        expect(f'data {part:.1f} of the way between the ends are given out', outcome(made_up(middle(part)))[1] == everything)
    nothing = {b: 'nothing' for b in bands}
    for name, change in (('0.6 of the lower end', lambda pair, i: 0.6 * pair[0]), ('1.6 of the upper end', lambda pair, i: 1.6 * pair[1]), ('the wrong sign', lambda pair, i: -pair[1])):
        expect(f'{name}: nothing is given out', outcome(made_up(change))[1] == nothing)
    for shift in (0.05, -0.05):
        expect(f'force right, point of attack {shift:+.2f} outside: nothing is given out', outcome(made_up(middle(0.5), station=shift))[1] == nothing)
    one = [{**p, 'value': 0.6 * compare.calculated(p['panel'], p['mach'], p['alpha'])[0][0]} if p['mach'] == 4.96 else p for p in made_up(middle(0.5))]
    expect('one Mach band stops: only that band is taken away', outcome(one)[1] == {**everything, bands[4]: 'nothing'})
    slow = [{**p, 'value': 0.6 * compare.calculated(p['panel'], p['mach'], p['alpha'])[0][0]} if p['mach'] == 0.6 else p for p in made_up(middle(0.5))]
    expect('Mach .6 stops: nothing below Mach .5 either', outcome(slow)[1] == {**everything, bands[0]: 'nothing', bands[1]: 'nothing'})
    expect('no points: nothing is given out', compare.steep_output({}) == nothing)
    low_only = [p for p in made_up(middle(0.5)) if p['alpha'] <= 60.0]
    expect('points at 50 to 60 deg only: nothing is given out', outcome(low_only)[1] == nothing)
    expect('N4 never frees the flap angles 45 and 0', not compare.consequences(outcome(made_up(middle(0.5)))[0])['flap 45 and 0'])
    ends = compare.steep_ends
    expect('the ratios widen and never narrow', ends((1.0, 2.0), 1.46, (0.9, 1.1)) == (0.9, 2.2) and ends((1.0, 2.0), 4.96, (1.1,)) == (1.0, 2.2) and ends((-1.0, 2.0), 2.0, (0.5, 1.2))[0] == -1.2)
    both = {60.0: (1.0, 3.0), 90.0: (0.8, 2.5)}
    expect('between 60 and 90 deg the least and the most of both', compare.steep_pair(both, 75.0) == (0.8, 3.0) and compare.steep_pair(both, 60.0) == both[60.0])

    def refused(function, *given):
        try:
            function(*given)
        except ValueError:
            return True
        return False
    expect('45, 0, 59.9 and 95 deg are refused', all(refused(compare.steep_pair, both, a) for a in (45.0, 0.0, 59.9, 95.0)))
    expect('Mach 0.6, 1.2, 1.45 and 5 are refused', all(refused(ends, (1.0, 2.0), m, ()) for m in (0.6, 1.2, 1.45, 5.0)))
    allowed = lambda points: {a: outcome(points)[1] for a in compare.STEEP_ANGLES}
    expect('N4 stops: neither 60 nor 90 deg is given out', all(v == nothing for v in allowed(made_up(lambda pair, i: 0.6 * pair[0])).values()))
    for part in (0.0, 0.5, 1.0):
        stops = sum(v == 'nothing' for seed in range(SEEDS) for v in outcome(made_up(middle(part), random.Random(seed)))[1].values())
        expect(f'noise at {part:.1f} of the way: false stops', stops <= 0.05 * SEEDS * len(bands), f'{stops} of {SEEDS * len(bands)}')
    for panel in ('N4 F2', 'N4 F3'):
        for mach in (0.6, 0.9, 1.2, 1.46, 2.74, 4.96):
            rows = [(a, *compare.calculated(panel, mach, a)) for a in (62.0, 75.0, 88.0)]
            print(panel, mach, ' '.join(f'{a:.0f}: {p[0]:.2f}..{p[1]:.2f} at {s[0]:.2f}..{s[1]:.2f};' for a, p, s in rows))
    print('all as expected' if good else 'NOT as expected')
    return 0 if good else 1


if __name__ == '__main__':
    raise SystemExit(main())
