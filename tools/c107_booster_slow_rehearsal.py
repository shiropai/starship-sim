"""Checks of c107_booster_slow before its table is written: python3 -B tools/c107_booster_slow_rehearsal.py"""
import json

import c107_booster_ends as last
import c107_booster_shapes as shapes
import c107_booster_slow as slow

LENGTH, SAME = shapes.BOOSTER['length'], 1e-9
BANDS = {'0.0-0.8': (0.0, 0.8), '0.8-1.2': (0.8, 1.2), '1.2-5.0': (1.2, 5.0)}


def refused(function, *given):
    try:
        function(*given)
    except ValueError:
        return True
    return False


def reach(cases, about):
    """Least and most C_N, and least and most moment about a station."""
    force, moment = [c[0] for c in cases.values()], [c[0] * (c[1] - about) for c in cases.values()]
    return min(force), max(force), min(moment), max(moment)


def holds(outer, inner):
    return all(o[0] <= i[0] + SAME and i[1] <= o[1] + SAME and o[2] <= i[2] + SAME and i[3] <= o[3] + SAME for o, i in ((reach(outer, x), reach(inner, x)) for x in (0.0, 20.0, 36.0, 72.0)))


def main():
    good = True

    def expect(name, true, detail=''):
        nonlocal good
        good &= bool(true)
        print('ok ' if true else 'BAD', name, detail)

    stored = json.loads((slow.FOLDER / 'ends_result.json').read_text())
    ranges, shifts = {BANDS[k]: v for k, v in stored['released'].items()}, {BANDS[k]: v for k, v in stored['largest shift'].items()}
    at_top = lambda re, a: last.superheavy(ranges, shifts, re / shapes.BOOSTER_DIAMETER, 0.6, a)
    expect('at Mach 0.6 it holds the table above at every Reynolds number', all(holds(slow.shallow(0.6 - 1e-9, a), at_top(re, a)) for a in (2.0, 10.0, 20.0, 30.0) for re in (1e5, 1e6, 1e7, 1e8, 1e9)))
    expect('Mach 0.6 itself is left to that table', refused(slow.shallow, 0.6, 10.0) and not refused(at_top, 1e7, 10.0))
    expect('at 30 deg the limits hold the eight cases', all(holds(slow.steep(m, 30.0), slow.shallow(m, 30.0)) for m in (0.0, 0.2, 0.4)))
    expect('no seam at Mach 0.4', holds(slow.shallow(0.4, 20.0), slow.shallow(0.4 + 1e-9, 20.0)) or abs(slow.sides(0.4, 20.0)[0][1] - slow.sides(0.4 + 1e-9, 20.0)[0][1]) < 1e-6)
    near = lambda a, b: all(abs(x - y) < 0.02 for x, y in zip(reach(a, 36.0)[:2], reach(b, 36.0)[:2]))
    expect('the force is continuous at 90 deg', near(slow.steep(0.2, 89.99), slow.steep(0.2, 90.01)) and abs(slow.steep(0.2, 90.0)['none', 'whole axial force'][2]) < SAME)
    expect('beyond 90 deg the other end face, same limit, opposite push', all(
        abs(slow.steep(0.2, a)[k][0] - slow.steep(0.2, 180 - a)[k][0]) < SAME and abs(slow.steep(0.2, a)[k][2] + slow.steep(0.2, 180 - a)[k][2]) < SAME for a in (35.0, 60.0, 80.0) for k in slow.steep(0.2, a)))
    expect('finite at 90 and at 180 deg', 0 < slow.steep(0.0, 90.0)['whole at the nose end', 'no axial force'][0] < 30 and slow.steep(0.0, 180.0)['none', 'whole axial force'][2] < 0)
    expect('any force up to the limit anywhere on the body is inside', all(holds(slow.steep(0.2, 60.0), {0: (part * slow.steep(0.2, 60.0)['whole at the nose end', 'no axial force'][0], x)}) for part in (0.0, 0.3, 1.0) for x in (0.0, 30.0, LENGTH)))
    expect('nothing at 0 deg', all(abs(c[0]) < SAME for c in slow.shallow(0.2, 0.0).values()))
    expect('refused: 30 deg and more between Mach 0.4 and 0.6, below 0, beyond 180', all(refused(f, *q) for f, q in (
        (slow.steep, (0.45, 40.0)), (slow.standing, (0.45, 40.0)), (slow.shallow, (0.2, 31.0)), (slow.steep, (0.2, 29.0)), (slow.steep, (0.2, 181.0)), (slow.shallow, (-0.1, 5.0)))))
    expect('the side force is as large as the most crossflow, both ways', slow.side_sensitivity(0.2, 60.0)[1] == -slow.side_sensitivity(0.2, 60.0)[0] == slow.crossflow_limit(0.2, 60.0))
    expect('every answer has its label', slow.standing(0.2, 20.0)['label'] == slow.LABEL and slow.standing(0.2, 60.0)['label'] == slow.STEEP_LABEL)
    print('all as expected' if good else 'NOT as expected')
    return 0 if good else 1


if __name__ == '__main__':
    raise SystemExit(main())
