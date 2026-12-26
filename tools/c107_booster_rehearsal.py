"""Rehearsal of c107_booster.py with made-up points at the Mach numbers and angles of the run lists. No measurement is used.

    python3 tools/c107_booster_rehearsal.py
"""
import math
import random

import c107_booster as booster
import c107_booster_shapes as shapes

SEEDS = 30
UNSTATED = 0.03                              # error given to W and X [assumed for the rehearsal; the reports state none]
LONG, SHORT = range(-10, 31, 2), range(-10, 11, 2)
RUNS = {'V': {**{m: LONG for m in (0.4, 0.6, 0.9, 1.2, 1.96, 3.48, 4.0, 4.45)}, 0.5: SHORT, 2.74: SHORT},      # PDF p. 30
        'W': {1.96: range(10, 31, 2), **{m: LONG for m in (2.74, 3.48, 4.0, 4.45, 4.96)}},                    # PDF pp. 30, 32, 33
        'X': {m: range(1, 37, 2) for m in (2.3, 2.7, 2.96, 3.48, 4.0, 4.63)}}                                 # PDF p. 26
FIN_RUNS = [('G1', 0.9, 0.0, range(-15, 16, 2)), *[('G2', m, d, range(-5, 31, 5)) for m in (0.5, 0.8, 1.2, 2.0) for d in (0.0, 10.0)],
            ('G3', 2.5, 0.0, range(0, 21, 2))]                                                               # steps of G2 and G3 [assumed]


def sigma(group, mach):
    stated = booster.balance(group, shapes.MODELS[group], mach)
    return stated[0] if stated else UNSTATED


def body_points(scale, noise=None, lean=0.5, shift=0.0):
    """cn = scale(group, index) times a value `lean` of the way between the two ends; shift: of its centre, body lengths."""
    sets = {}
    for group, runs in RUNS.items():
        model, points = shapes.MODELS[group], []
        for mach, angles in runs.items():
            for i, a in enumerate(angles):
                low, high = booster.body(model, mach, abs(a)).values()
                sign, s = (1 if a >= 0 else -1), scale(group, i)
                cn = sign * s * (low[0] + lean * (high[0] - low[0]))
                x = (low[1] + high[1]) / 2 + shift * model['length']
                cm = cn * (model['reference'] - x) / model['diameter']
                wobble = (lambda e: noise.gauss(0, e)) if noise else (lambda e: 0.0)
                points.append({'mach': mach, 'angle': float(a), 'cn': cn + wobble(sigma(group, mach)), 'cm': cm + wobble(sigma(group, mach))})
        sets[group] = points
    return sets


def fin_points(k, noise=None):
    points = {'G1': [], 'G2': [], 'G3': []}
    for i, (group, mach, d, angles) in enumerate(FIN_RUNS):
        error = shapes.FIN_FORCE_ERROR.get((group, mach), 0.0)
        for a in angles:
            cn = k(group, i) * booster.lattice(shapes.FINS[group], a, d)
            points[group].append({'mach': mach, 'alpha': float(a), 'deflection': d, 'cn': cn + (noise.gauss(0, error) if noise else 0.0)})
    return points


def all_stations(sets):
    found = {}
    for group, points in sets.items():
        found.update(booster.fin_station(group, points, True)[0])
    return found


def without_stated_error(work):
    saved, shapes.FIN_FORCE_ERROR = shapes.FIN_FORCE_ERROR, {}
    try:
        return work()
    finally:
        shapes.FIN_FORCE_ERROR = saved


def ruling_77(expect):
    """One case or more for each change of ruling 77; every one of them fails with the program of commit 59e0c064."""
    high_k = [{'mach': 2.5, 'alpha': float(a), 'cn': 1.25 * booster.lattice(shapes.FINS['G3'], a)} for a in (5, 10, 15, 20)]
    expect('77.1 G3 with k = 1.25 is below its frame factor of 1.30 and does not stop', not booster.fin_station('G3', high_k, True)[1])
    low, high, measured = booster.fin_range(all_stations(fin_points(lambda g, i: 1.0)), 0.65, 25.0)
    expect('77.2 G2 at Mach .5 to .8 and 15 to 30 deg says something for k = 1', measured and 0.05 < low < 1 < high, f'{low:.2f} to {high:.2f}')
    few = all_stations(fin_points(lambda g, i: 1.0))
    expect('77.2 and nothing at 0 to 5 deg', (0.5, (0.0, 5.0)) not in few and booster.fin_range(few, 0.65, 3.0)[2] is False and (0.8, (15.0, 30.0)) in few)
    uneven = without_stated_error(lambda: all_stations(fin_points(lambda g, i: {'G1': 0.8, 'G3': 0.5}.get(g, 0.4 + 0.1 * i))))
    at, beside = booster.fin_range(uneven, 2.0, 10.0), [booster.fin_range(uneven, m, 10.0) for m in (1.9999, 2.0001)]
    expect('77.3 at a station the range is that of both sections', at[2] and abs(at[0] - min(b[0] for b in beside)) < 1e-3 and abs(at[1] - max(b[1] for b in beside)) < 1e-3, [tuple(round(v, 2) for v in r[:2]) for r in (at, *beside)])
    even = without_stated_error(lambda: all_stations(fin_points(lambda g, i: 1.0)))
    low = booster.fin_range(even, 0.65, 10.0)[0]
    parts = booster.frame_factor(shapes.BOOSTER_FINS['main'], 0.65) / booster.frame_factor(shapes.FINS['G2'], 0.8)
    expect('77.4 k = 1 on G2 may be only its part of the frame factor on the booster', abs(low - parts) < 1e-6, f'{low:.2f}, {parts:.2f}')
    high = booster.fin_range(even, 2.4, 10.0)[1]
    only_g3 = {key: v for key, v in even.items() if key[0] == 2.5}
    top = next(iter(only_g3.values()))
    expect('77.5 G3 with an unknown outline: the most k is 1 / .85', abs((top['k'][1] if isinstance(top, dict) else top[1]) - 441 / 375) < 1e-6, f'{high:.2f}')
    ends = booster.axial({'V': [{'mach': 0.5, 'angle': 0.0, 'ca': -2.0}]})[0.5]
    expect('77.6 the balance error widens C_A', ends[0] < 2.0 / shapes.V['area_ratio'] - 0.09 and ends[2] > 2.19, [round(e, 2) for e in ends])
    rng, both, one = random.Random(77), [], []
    for _ in range(400):
        noisy = lambda angles: [{'mach': m, 'angle': float(a), 'cn': 0.06 * a + rng.gauss(0, UNSTATED)} for m in (2.3, 2.7, 2.96, 3.48, 4.0, 4.63) for a in angles]
        both += booster.errors_of('W', noisy(LONG)).values()
        one += booster.errors_of('X', noisy(range(1, 37, 2))).values()
    root = math.sqrt(sum(e * e for e in both) / len(both)) / UNSTATED
    expect('77.7 noise seen on both sides is not underestimated', 1.0 <= root < 1.25, f'{root:.2f} of the true error')
    tiny = sum(e < UNSTATED / 4 for e in one) / len(one)
    expect('77.7 one side only: hardly ever below a quarter of the true error', tiny < 0.01, f'{100 * tiny:.1f} %')
    results = getattr(booster, 'body_results', lambda sets: {})(body_points(lambda g, i: 1.25))
    expect('10.3 both forms are judged and the range takes in both', results and all(v['both'][0] <= min(v['range'][0], v['printed']['range'][0]) and v['both'][1] >= max(v['range'][1], v['printed']['range'][1]) for v in results.values() if 'range' in v and 'range' in v['printed']) and any(v['both'] != v['range'] for v in results.values() if 'range' in v))
    support = lambda factor: getattr(booster, 'body_support', lambda r: {})(getattr(booster, 'body_results', lambda s: {})(body_points(factor)))
    stopped = support(lambda g, i: 0.65 if g == 'W' else 1.0)
    expect('10.3 a Mach band where one report stops carries no measurement', stopped and stopped[1.2, 5.0] == booster.UNSUPPORTED and stopped[0.0, 0.8] != booster.UNSUPPORTED)


def main():
    good = True

    def expect(name, holds, detail=''):
        nonlocal good
        good &= bool(holds)
        print('ok ' if holds else 'BAD', name, detail)

    def tally(result):
        return {name: sum(v['verdict'] == name for v in result.values()) for name in ('usable', 'stop', 'unusable', 'nothing to compare')}

    for lean in (0.0, 0.5, 1.0):
        found = tally(booster.body_verdicts(body_points(lambda g, i: 1.0, lean=lean)))
        expect(f'body data {lean:.1f} of the way between the ends never stop', not found['stop'] and not found['unusable'], found)
    for factor, allowed in ((0.8, ('usable',)), (1.25, ('usable',)), (0.65, ('stop',)), (1.6, ('stop',)), (0.4, ('unusable',)), (2.3, ('unusable',))):
        result = booster.body_verdicts(body_points(lambda g, i: factor))
        seen = {v['verdict'] for v in result.values()} - {'nothing to compare'}
        expect(f'every body point times {factor}', seen == set(allowed), tally(result))
    result = booster.body_verdicts(body_points(lambda g, i: 0.8 if i % 2 else 1.25))
    expect('points of one group that disagree widen its range', all(v['range'][0] < 0.85 and v['range'][1] > 1.2 for v in result.values() if 'range' in v), tally(result))
    apart = {'V': 1.0, 'W': 0.65, 'X': 1.6}
    result = booster.body_verdicts(body_points(lambda g, i: apart[g]))
    expect('three reports that contradict each other: only V stays usable', all((v['verdict'] == 'usable') == (key[0] == 'V') for key, v in result.items()), tally(result))
    for shift, worst in ((0.02, 'usable'), (0.06, 'stop'), (0.15, 'unusable')):
        result = booster.body_verdicts(body_points(lambda g, i: 1.0, shift=shift))
        expect(f'centre of pressure {shift} body lengths away', {v['verdict'] for v in result.values()} == {worst}, tally(result))
    stops = groups = 0
    for seed in range(SEEDS):
        found = tally(booster.body_verdicts(body_points(lambda g, i: 1.0, noise=random.Random(seed))))
        stops, groups = stops + found['stop'] + found['unusable'], groups + sum(found.values())
    expect('noise of the stated size: false stops', stops <= 0.05 * groups, f'{stops} of {groups}')

    sets = {g: [{'mach': 2.74, 'angle': 0.0, 'ca': -1.6 * shapes.MODELS[g]['area_ratio']}] for g in 'WX'}
    low, middle, top = booster.axial(sets)[2.74]
    expect('skirt area left out: the upper end is about twice the main value', 1.8 < top / middle < 2.1, f'{top / middle:.2f}')

    for k in (0.5, 0.9, 1.1):
        for group, points in fin_points(lambda g, i: k).items():
            cells, broken, _ = booster.fin_station(group, points, True)
            holds = all(c['k'][0] <= k <= c['k'][1] for c in cells.values())
            expect(f'{group}, k = {k}: lies in every cell and does not stop', cells and not broken and holds, sorted(cells))
    for group, points in fin_points(lambda g, i: 5.0).items():
        expect(f'{group}, k = 5: stops', booster.fin_station(group, points, True)[1])
    stations = all_stations(fin_points(lambda g, i: {'G1': 0.4, 'G2': 1.2, 'G3': 0.7}[g]))
    low, high, measured = booster.fin_range(stations, 1.05, 10.0)
    expect('fins that contradict each other: the range takes in both', measured and low <= 0.4 and high >= 1.2, f'{low:.2f} to {high:.2f}')
    false = 0
    for seed in range(SEEDS):
        false += sum(bool(booster.fin_station(g, p, True)[1]) for g, p in fin_points(lambda g, i: 1.0, noise=random.Random(seed)).items())
    expect('noise of the stated size: false stops of the fins', false == 0, f'{false} of {3 * SEEDS}')
    ruling_77(expect)
    print('all as expected' if good else 'NOT as expected')
    return 0 if good else 1


if __name__ == '__main__':
    raise SystemExit(main())
