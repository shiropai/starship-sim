"""Rehearsal of c107_belly_body_range with made-up points, then its check on the real ones: python3 -B tools/c107_belly_body_range_rehearsal.py"""
import json
import math

import c107_belly_body as body
import c107_belly_body_range as ranged
import c107_belly_body_rehearsal as made

LOW, HIGH = body.ALPHA_BANDS


def with_axial(points, more=0.0):
    return [{**p, 'ca_zero': 0.8, 'ca': 0.8 * math.cos(math.radians(p['alpha']))**2 + more, 'sigma_ca': 0.02, 'sigma_ca_small': 0.01} if p['group'] == 'V' else p for p in points]


def refused(function, *given):
    try:
        function(*given)
    except ValueError:
        return True
    return False


def main():
    good = True

    def expect(name, holds, detail=''):
        nonlocal good
        good &= bool(holds)
        print('ok ' if holds else 'BAD', name, detail)

    near = lambda a, b: all(abs(x - y) < 1e-6 for x, y in zip(a, b))
    plain = ranged.limits_of(with_axial(made.everything()))
    expect('points on the formula: nothing widens', all(near(c['ratios'], (1, 1)) and abs(c['shift']) < 1e-9 and near(c['axial'], (0, 0)) for c in plain.values()))
    moved = with_axial([{**p, 'cn': p['cn'] * 0.6, 'x': p['x'] - 0.2} if i == 3 else p for i, p in enumerate(made.points('X'))] + [p for g in made.MACHS if g != 'X' for p in made.points(g)], 0.3)
    cells = ranged.limits_of(moved)
    hit = body.cell(made.points('X')[3])
    pair, _ = body.calculated(made.SHAPE['X'], 2.37, 65.0, made.RE['X'])
    expect('one point of one report sets the range of its whole cell and of no other', cells[hit]['ratios'][0] < 0.61 * pair[1] / pair[0] and all(near(c['ratios'], (1, 1)) for k, c in cells.items() if k != hit), cells[hit])
    expect('the shift goes both ways', cells[hit]['shift'] > 0.15 and near(ranged.widened((1.0, 2.0), (0.4, 0.5), {'ratios': (1, 1), 'shift': 0.1})[1], (0.3, 0.6)))
    expect('axial: difference, not ratio', all(near(c['axial'], (0.3, 0.3)) for c in cells.values()))
    expect('ends times ratios, outward only', near(ranged.widened((1.0, 2.0), (0.4, 0.5), {'ratios': (0.8, 1.2), 'shift': 0.0})[0], (0.8, 2.4)))

    edge = ranged.limits_at(cells, 2.86, 62.5)
    expect('at the Mach number between two bands the wider one counts', near(edge['ratios'], cells[hit]['ratios']) and near(ranged.limits_at(cells, 2.0, 60.0)['ratios'], cells[hit]['ratios']))
    expect('below Mach 0.4 the range of Mach 0 to 0.8', near(ranged.limits_at(plain, 0.2, 75.0)['ratios'], plain[body.MACH_BANDS[0], HIGH]['ratios']))
    expect('outside refuses', all(refused(ranged.limits_at, plain, m, a) for m, a in ((0.1, 75.0), (5.1, 75.0), (1.0, 29.0), (1.0, 91.0))))
    expect('flags', [ranged.flags(*q) for q in ((0.3, 45.0), (0.3, 75.0), (0.4, 75.0), (1.2, 45.0), (1.2, 60.0), (1.2, 62.5), (1.35, 45.0))]
           == [['report_only', 'no_measurement'], ['no_measurement'], [], ['report_only'], ['report_only'], [], []])
    expect('own points lie in their own range', not ranged.outside_own_range(cells, moved))
    broken = {k: {**c, 'ratios': (1.0, 1.0)} for k, c in cells.items()}
    expect('a program that loses a ratio is found', len(ranged.outside_own_range(broken, moved)) == 1)
    expect('and one that loses a shift, or an axial difference', len(ranged.outside_own_range({k: {**c, 'shift': 0.0} for k, c in cells.items()}, moved)) == 1
           and len(ranged.outside_own_range({k: {**c, 'axial': (0.0, 0.0)} for k, c in cells.items()}, moved)) == len(made.points('V')))
    expect('a cell without points refuses', refused(ranged.limits_of, [p for p in moved if p['mach'] < 2.86]))

    real, table = json.loads((ranged.readings.FOLDER / 'points.json').read_text()), ranged.limits()
    outside = ranged.outside_own_range(table, real)
    expect('real points: every one in the range of its own shape', not outside, f'{len(real)} points')
    print('all as expected' if good else 'NOT as expected')
    return 0 if good else 1


if __name__ == '__main__':
    raise SystemExit(main())
