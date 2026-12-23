"""Rehearsal of c107_booster.py with made-up points at the Mach numbers and angles of the run lists. No measurement is used.

    python3 tools/c107_booster_rehearsal.py
"""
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
            ('G3', 2.5, 0.0, range(0, 21, 5))]                                                               # steps of G2 and G3 [assumed]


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

    sets = {g: [{'mach': 2.74, 'angle': 0.0, 'ca': -1.6 * shapes.MODELS[g]['area_ratio']}] for g in 'VWX'}
    low, middle, top = booster.axial(sets)[2.74]
    expect('skirt area left out: the upper end is about twice the main value', 1.8 < top / middle < 2.1, f'{top / middle:.2f}')

    for k in (0.5, 0.9, 1.1):
        for group, points in fin_points(lambda g, i: k).items():
            stations, broken = booster.fin_station(group, points, True)
            expect(f'{group}, k = {k}: comes back and does not stop', not broken and all(abs(low - k) < 1e-9 for low, _ in stations.values()), sorted(stations))
    for group, points in fin_points(lambda g, i: 5.0).items():
        expect(f'{group}, k = 5: stops', booster.fin_station(group, points, True)[1])
    # G2 is clear at 5 to 15 deg and Mach 1.2 only above k = 1.02 or so: 1.2 gives a station there, .9 does not
    for strong, both in ((1.2, True), (0.9, False)):
        stations = {}
        for group, points in fin_points(lambda g, i: {'G1': 0.4, 'G2': strong, 'G3': 0.7}[g]).items():
            stations.update(booster.fin_station(group, points, True)[0])
        low, high, measured = booster.fin_range(stations, 1.05, 10.0)
        wanted = measured and low <= 0.4 + 1e-9 and high >= strong if both else not measured and low == 0.0
        expect('fins that contradict each other: the range takes in both' if both else 'one side hidden by its error: 0 to the frame factor', wanted, f'{low:.2f} to {high:.2f}')
    false = 0
    for seed in range(SEEDS):
        false += sum(bool(booster.fin_station(g, p, True)[1]) for g, p in fin_points(lambda g, i: 1.0, noise=random.Random(seed)).items())
    expect('noise of the stated size: false stops of the fins', false == 0, f'{false} of {3 * SEEDS}')
    print('all as expected' if good else 'NOT as expected')
    return 0 if good else 1


if __name__ == '__main__':
    raise SystemExit(main())
