"""Rehearsal of c107_belly_compare.py with made-up points at the conditions of the tests (rulings 62, 64, 65 and 76). No measurement is used.

    python3 tools/c107_belly_rehearsal.py
"""
import functools
import random

import c107_belly_compare as compare
import c107_plates as plates

SEEDS = 20
N1_SIGMA, OTHER_SIGMA = 0.02, 0.03   # C_N on the area of the report [assumed for the rehearsal]; no report states the accuracy
STATION_SIGMA = 0.01

CONDITIONS = (
    [('N1 tail', f'N1 tail {i}', m, a, N1_SIGMA) for i in (0, -20) for m in (0.3, 0.6, 0.9, 1.1) for a in (56.0, 60.0, 66.0, 74.0, 80.0, 86.0)]
    + [(f'N2 {place}', f'N2 {fin} {place}', m, a, OTHER_SIGMA) for fin in ('F2', 'F6', 'F7') for place in (0, 30, 45) for m in (0.6, 1.1, 1.96, 4.96) for a in (30.0, 40.0, 50.0, 60.0)]
    + [('N3 wings', f'N3 {w}', m, a, OTHER_SIGMA) for w in ('W6', 'W9') for m in (0.6, 0.9, 1.2, 1.96, 3.5, 4.96) for a in (30.0, 40.0, 50.0, 60.0) if w == 'W9' or m >= 1.2]
    + [('O', f'O {w}', m, a, OTHER_SIGMA) for w in ('W1', 'W3', 'W5') for m in (0.6, 0.9, 1.2, 2.0) for a in (30.0, 40.0, 50.0, 58.0)])

calculated = functools.lru_cache(maxsize=None)(compare.calculated)


def made_up(value, noise=None, station=0.0):
    """Points whose value is value(pair, index); noise: a random generator; station: shift of the centre of pressure beyond the range."""
    points = []
    for i, (group, panel, mach, alpha, sigma) in enumerate(CONDITIONS):
        pair, stations = calculated(panel, mach, alpha)
        point = {'group': group, 'panel': panel, 'mach': mach, 'alpha': alpha, 'sigma': sigma, 'value': value(pair, i) + (noise.gauss(0, sigma) if noise else 0.0)}
        if stations:
            point.update(station=(stations[1] + station if station > 0 else sum(stations) / 2) + (noise.gauss(0, STATION_SIGMA) if noise else 0.0))
        points.append(point)
    return points


def counts(points):
    result = compare.analyse(points)
    tally = {}
    for v in result.values():
        tally[v['verdict']] = tally.get(v['verdict'], 0) + 1
    return tally, result


def between(part):
    return lambda pair, i: pair[0] + part * (pair[1] - pair[0])


def ruling_76(expect):
    """One case for each change of ruling 76; every one of them fails with the program of commit 96eb7cf0."""
    def group(name, panel, values, pair, mach=0.9, alpha=66.0, stations=None):
        """Points with ends set by hand in place of the calculated ones."""
        real, compare.calculated = compare.calculated, lambda *_: (pair, (0.5, 0.6) if stations else None)
        try:
            points = [{'group': name, 'panel': panel, 'mach': mach, 'alpha': alpha, 'sigma': 0.03, 'value': v} for v in values]
            return compare.analyse([{**p, 'station': s} for p, s in zip(points, stations)] if stations else points)
        finally:
            compare.calculated = real

    of = lambda result: next(iter(result.values()))['verdict']
    near_zero = (0.01, 1.0)
    expect('1. clearly below a lower end too small for a ratio: wrong sign, unusable', of(group('N2 45', 'N2 F2 45', [0.5, 0.5, 0.5, -0.3], near_zero)) == 'unusable')
    expect('1. clearly outside a range round zero: stop', of(group('N2 45', 'N2 F2 45', [0.05, 0.05, -0.4], (-0.02, 0.1))) == 'stop')
    fore_and_aft = group('N1 tail', 'N1 tail 0', [0.9] * 4, (0.8, 1.0), stations=[0.44, 0.44, 0.66, 0.66])
    expect('2. centres of pressure .06 ahead and .06 behind do not cancel', of(fore_and_aft) == 'stop')
    usable = lambda name, panel, alpha: group(name, panel, [0.9] * 4, (0.8, 1.0), alpha=alpha)
    few = lambda name, panel, alpha: group(name, panel, [0.9] * 2, (0.8, 1.0), alpha=alpha)
    nothing = compare.consequences({**few('N1 tail', 'N1 tail 0', 66.0), **few('N2 45', 'N2 F2 45', 50.0)})
    expect('3. nothing to compare lets nothing through', not nothing['alpha 60 to 90'] and not nothing['flap 45 and 0'])
    low_only = compare.consequences(usable('N1 tail', 'N1 tail 0', 58.0))
    expect('3. N1 usable below 60 deg only does not let 60 to 90 deg through', not low_only['alpha 60 to 90'])
    both = compare.consequences({**usable('N1 tail', 'N1 tail 0', 66.0), **usable('N2 45', 'N2 F2 45', 50.0)})
    expect('3. usable ones do', both['alpha 60 to 90'] and both['flap 45 and 0'])
    stopped = compare.consequences({**usable('N1 tail', 'N1 tail 0', 66.0), **group('O', 'O W1', [0.5] * 4, (0.8, 1.0), alpha=40.0)})
    expect('4. O stops at Mach .9: no 30 to 60 deg from .8 to 1.2', stopped.get('no alpha 30 to 60 at Mach') == [(0.8, 1.2)] and stopped['alpha 60 to 90'])
    part = plates.plate(0.36, 1.01, 40.0)[0] / plates.plate(0.64, 1.01, 40.0)[0]
    slow = plates.low_speed(0.36, 40.0)[0] / plates.low_speed(0.64, 40.0)[0]
    expect('5. below the measured aspect ratios the low end shrinks as at low speed', part < 0.8 and abs(part - slow) < 1e-6, f'{part:.2f}')
    expect('5. the high end does not, nor does anything at 60 deg', plates.plate(0.36, 1.01, 40.0)[1] == plates.plate(0.64, 1.01, 40.0)[1] and plates.plate(0.36, 1.01, 60.0) == plates.plate(0.64, 1.01, 60.0))
    seen = compare.with_errors([{'group': 'N1 tail', 'reading': 0.005}, {'group': 'O', 'reading': 0.04}])
    expect('errors: the larger of reading and assumed', [p['sigma'] for p in seen] == [0.02, 0.04] and compare.with_errors(seen, assumed=False)[0]['sigma'] == 0.005)
    expect('ratios widen both ends, a negative one outward', compare.widened((-0.2, 1.0), (0.8, 1.25)) == (-0.25, 1.25) and compare.widened((0.4, 1.0), (0.8, 1.0)) == (0.4 * 0.8, 1.0))


def main():
    compare.calculated = calculated
    good = True

    def expect(name, holds, detail=''):
        nonlocal good
        good &= bool(holds)
        print('ok ' if holds else 'BAD', name, detail)

    for part in (0.0, 0.25, 0.5, 0.75, 1.0):
        tally, _ = counts(made_up(between(part)))
        expect(f'data {part:.2f} of the way between the ends never stop', set(tally) <= {'usable'}, tally)
    tally, _ = counts(made_up(lambda pair, i: random.Random(i).uniform(*pair)))
    expect('data anywhere between the ends never stop', set(tally) <= {'usable'}, tally)
    for name, change in (('0.6 of the lower end', lambda pair, i: 0.6 * min(pair, key=abs)), ('1.6 of the upper end', lambda pair, i: 1.6 * max(pair, key=abs))):
        tally, _ = counts(made_up(change))
        expect(f'{name} stops', 'usable' not in tally and tally.get('stop'), tally)
    tally, _ = counts(made_up(lambda pair, i: -pair[1]))
    expect('the wrong sign is unusable', set(tally) <= {'unusable'}, tally)
    tally, result = counts(made_up(lambda pair, i: 0.8 * pair[0] if i % 2 else 1.3 * pair[1]))
    widest = [v['range'] for v in result.values() if 'range' in v]
    expect('points that disagree widen the range', all(low < 0.81 and high > 1.29 for low, high in widest), tally)
    tally, result = counts(made_up(between(0.5), station=0.05))
    held = {k[0] for k, v in result.items() if v['verdict'] == 'stop'}
    expect('a centre of pressure 0.05 beyond the range stops', held == {'N1 tail', 'N2 0', 'N2 30', 'N2 45'}, sorted(held))
    ruling_76(expect)
    for part in (0.0, 0.5, 1.0):
        stops = total = 0
        for seed in range(SEEDS):
            tally, _ = counts(made_up(between(part), noise=random.Random(seed)))
            stops += sum(n for name, n in tally.items() if name in ('stop', 'unusable'))
            total += sum(tally.values())
        expect(f'noise at {part:.1f} of the way: false stops', stops <= 0.05 * total, f'{stops} of {total}')
    print('all as expected' if good else 'NOT as expected')
    return 0 if good else 1


if __name__ == '__main__':
    raise SystemExit(main())
