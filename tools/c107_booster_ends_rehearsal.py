"""Rehearsal of c107_booster_ends.py with made-up points at the Mach numbers and angles of the run lists. No measurement is used.

    python3 tools/c107_booster_ends_rehearsal.py
"""
import math
import random

import c107_booster as booster
import c107_booster_ends as ends
import c107_booster_shapes as shapes

SEEDS = 100
READING = 0.03                  # error given to the cylinders [assumed for the rehearsal]
RUNS = {'S': {m: (-10, -8, -6, -4, -2, 2, 4, 6, 8, 10, 12, 14, 18, 22, 26, 30) for m in (0.6, 0.9, 1.2, 1.96, 3.48)}, **{g: {m: (-5, -3, -1, 1, 3, 5, 7, 10, 15, 20, 25, 30) for m in (1.5, 1.9, 2.36, 2.86)} for g in ('C6', 'C8')}}


def points(factor=lambda g, m, i: 1.0, lean=0.5, centre=None, shift=0.0, noise=None):
    """C_N `lean` of the way between the ends times factor; centre: None for that of the same mixture, else x / length."""
    sets = {}
    for group, runs in RUNS.items():
        model, sets[group] = shapes.MODELS[group], []
        for mach, angles in runs.items():
            stated = booster.balance(group, model, mach) if group == 'S' else (READING, READING)
            for i, a in enumerate(angles):
                if a == 0:
                    continue
                low, high = ends.two_ends(model, mach, abs(a)).values()
                cn = low[0] + lean * (high[0] - low[0])
                x = (low[0] * low[1] * (1 - lean) + high[0] * high[1] * lean) / cn if centre is None else centre * model['length']
                x += shift * model['length']
                cn *= math.copysign(1, a) * factor(group, mach, i)
                cm = cn * (model['reference'] - x) / model['diameter']
                wobble = [noise.gauss(0, e) if noise else 0.0 for e in stated[:2]]
                sets[group].append({'mach': mach, 'angle': float(a), 'cn': cn + wobble[0], 'cm': cm + wobble[1], **({} if group == 'S' else {'sigma': READING})})
    return sets


def main():
    good, bands = True, booster.BODY_BANDS

    def expect(name, holds, detail=''):
        nonlocal good
        good &= bool(holds)
        print('ok ' if holds else 'BAD', name, detail)

    def outcome(sets):
        return ends.released(ends.judged(sets), ends.by_mach(sets), ends.slopes(sets))
    verdicts = lambda sets: {v['verdict'] for v in ends.judged(sets).values()}
    nothing = {b: booster.UNSUPPORTED for b in bands}
    for lean in (0.0, 0.5, 1.0):
        expect(f'{lean:.1f} of the way between the ends: given out unchanged', all(r != booster.UNSUPPORTED and max(abs(v - 1) for v in r) < 1e-9 for r in outcome(points(lean=lean)).values()))
    expect('0.6 of the low end stops', outcome(points(lambda *_: 0.6, lean=0.0)) == nothing)
    expect('1.6 times the high end stops', outcome(points(lambda *_: 1.6, lean=1.0)) == nothing)
    expect('the wrong sign stops', outcome(points(lambda *_: -1.0)) == nothing)
    expect('0.85 of the low end widens the range', all(abs(r[0] - 0.85) < 0.02 for r in outcome(points(lambda *_: 0.85, lean=0.0)).values()), outcome(points(lambda *_: 0.85, lean=0.0)))
    for lean in (0.0, 0.5, 1.0):
        expect(f'force right ({lean:.1f}), all of it at the engine end: stops', outcome(points(lean=lean, centre=0.0)) == nothing, verdicts(points(lean=lean, centre=0.0)))
        expect(f'force right ({lean:.1f}), acting at 0.7 of the length: stops', outcome(points(lean=lean, centre=0.7)) == nothing)
    slow = outcome(points(lambda g, m, i: 0.6 if m == 0.9 else 1.0, lean=0.0))
    expect('Mach 0.9 alone stops: its band is withheld, although Mach 1.2 fits, and no other', slow[0.8, 1.2] == booster.UNSUPPORTED and slow[0.0, 0.8] != booster.UNSUPPORTED and slow[1.2, 5.0] != booster.UNSUPPORTED, slow)
    one = outcome(points(lambda g, m, i: 0.6 if g == 'C6' else 1.0, lean=0.0))
    expect('one of three reports stops: its band is withheld', one[1.2, 5.0] == booster.UNSUPPORTED and one[0.0, 0.8] != booster.UNSUPPORTED)
    seen_only = {('V', b): {'verdict': 'usable', 'range': (0.9, 1.1)} for b in bands}
    expect('seen data alone never release a band', ends.released(seen_only) == nothing)
    expect('no points: nothing', ends.released({}) == nothing)
    stops = total = 0
    for lean in (0.0, 0.5, 1.0):
        for seed in range(SEEDS):
            found = outcome(points(lean=lean, noise=random.Random(seed)))
            stops, total = stops + sum(v == booster.UNSUPPORTED for v in found.values()), total + len(bands)
    expect('noise of the stated size: false stops', stops <= 0.05 * total, f'{stops} of {total}')
    small = lambda sign: {g: [{**p, 'cn': sign * p['cn'], 'cm': sign * p['cm']} if abs(p['angle']) <= ends.SLOPE_WITHIN else p for p in sets] for g, sets in points().items()}
    says = lambda sets: {k: v['verdict'] for k, v in ends.slopes(sets).items()}
    turned = says(small(-1))
    expect('slope near the axis with the wrong sign stops, although the rest fits', all(v == 'stop' for v in turned.values()) and outcome(small(-1)) == nothing, turned)
    for lean in (0.0, 0.5, 1.0):
        found = says(points(lean=lean))
        expect(f'slope {lean:.1f} of the way between the ends does not stop', len(found) == 13 and 'stop' not in found.values(), sorted(set(found.values())))
    expect('points on one side of the axis: no slope', not ends.slopes({g: [p for p in v if p['angle'] > 0] for g, v in points().items()}))
    curves = [[(a, 0.1 * a + 0.02 * s) for a in (-5, 0, 5, 10)] for s in (1, -1)]
    expect('the error of the cylinders is what is left on the axis', abs(ends.cylinder_errors(curves, 0.0) - 0.02) < 1e-9 and ends.cylinder_errors(curves, 0.02) > 0.028)
    ranges, shifts = {b: (0.9, 1.1) for b in bands}, {b: 0.02 for b in bands}

    def refused(*given):
        try:
            ends.superheavy(given[0], shifts, *given[1:])
        except ValueError:
            return True
        return False
    expect('Super Heavy: refused below Mach 0.6, above 3.48, beyond 30 deg and where a band is withheld',
           refused(ranges, 1e7, 0.5, 10.0) and refused(ranges, 1e7, 3.6, 10.0) and refused(ranges, 1e7, 0.9, 31.0) and refused(slow, 1e7, 0.9, 10.0) and not refused(ranges, 1e7, 0.6, 10.0))
    says = {m: ends.standing(m) for m in (0.6, 1.2, 1.21, 1.5, 1.89, 1.9, 3.48)}
    expect('Mach above 1.2 and below 1.9 is report only, the rest at most unverified', [m for m, v in says.items() if v['report_only']] == [1.21, 1.5, 1.89] and all(v['label'] for v in says.values()))
    eight = ends.superheavy({b: (1.0, 1.0) for b in bands}, {b: 0.0 for b in bands}, 1e7, 0.6, 10.0)
    length, station = shapes.BOOSTER['length'], 0.3
    moments = [cn * (x / length - station) for cn, x in eight.values()]
    expect('Super Heavy at Mach 0.6, 10 deg about 0.3 of its length: the moments of ruling 84', abs(min(moments) + 0.081) < 0.001 and abs(max(moments) - 0.048) < 0.001, [round(min(moments), 3), round(max(moments), 3)])
    print('how far apart the ends are (C_N, and centre from the engine end / length), points clear of 4 errors:')
    for group, sets in points().items():
        model = shapes.MODELS[group]
        for mach in RUNS[group]:
            sigma = booster.errors_of(group, sets)[mach]
            cells = []
            for a in (5, 10, 20, 30):
                low, high = ends.two_ends(model, mach, a).values()
                cells.append(f'{a}: {low[0]:.2f}..{high[0]:.2f} at {low[1] / model["length"]:.2f}..{high[1] / model["length"]:.2f}{"" if low[0] > 4 * sigma else " (low end not clear)"}')
            print(group, mach, f'error {sigma:.2f};', '; '.join(cells))
    print('all as expected' if good else 'NOT as expected')
    return 0 if good else 1


if __name__ == '__main__':
    raise SystemExit(main())
