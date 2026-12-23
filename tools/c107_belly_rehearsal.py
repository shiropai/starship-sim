"""Rehearsal of c107_belly_compare.py with made-up points at the conditions of the tests (rulings 62, 64 and 65). No measurement is used.

    python3 tools/c107_belly_rehearsal.py
"""
import functools
import random

import c107_belly_compare as compare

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


def main():
    compare.calculated = calculated
    good = True

    def expect(name, holds, detail):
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
