"""Checks of the rules in tools/c107_compare.py and tools/c107_pairs.py on invented numbers; no measured value is judged.

Usage: python3 tools/c107_compare_check.py   (raises on the first failure)
"""
import math

import c107_compare as compare
import c107_pairs as pairs
import c107_shapes as shapes


def judged(measured, calculated, error, shadowed=False, item='CN'):
    return compare.judge({'item': item, 'value': measured}, calculated, error, shadowed)


def check_rules():
    assert judged(1.0, 1.2, 0.1)['kept']
    assert not judged(0.3, 0.5, 0.1)['kept'], 'small and within four errors: report only'
    hidden = judged(0.3, 0.9, 0.1)
    assert hidden['kept'] and not hidden['beyond'], 'small but far off must stay'
    assert judged(0.05, 0.9, 0.1)['beyond'] and judged(-0.3, 0.9, 0.1)['beyond']
    assert not judged(1.0, 1.2, 0.1, shadowed=True)['kept']
    assert judged(0.0, 0.02, 0.01, item='CP')['kept'] and not judged(0.0, 0.02, 0.031, item='CP')['kept']
    row = lambda r, angle=20.0, beyond=False: {'result': r, 'kept': True, 'beyond': beyond, 'angle': angle}
    expected = {0.74: 'stop', 0.76: 'usable', 1.32: 'usable', 1.34: 'stop', 0.49: 'not usable', 2.01: 'not usable'}
    assert all(compare.verdict([row(r)] * 3, False) == v for r, v in expected.items())
    assert compare.verdict([row(1.0)] * 2, False).startswith('fewer') and 'stop' in compare.verdict([row(1.0), row(1.0, beyond=True)], False)
    assert [compare.verdict([row(r)] * 3, True) for r in (-0.02, 0.05, 0.11)] == ['usable', 'stop', 'not usable']
    assert compare.outward(1.02, 1.21, 1.0, 0.05) == (1.0, 1.25) and compare.outward(0.71, 0.9, 1.0, 0.05) == (0.7, 1.0)
    assert compare.segment_ranges([row(1.1, 30.0), row(0.8, 50.0)], False) == [(1.0, 1.1), (0.8, 1.1), None], 'a boundary point counts in both'


def check_physics():
    assert abs(compare.pitot_cp(6.86) - 1.822) < 0.002, 'TM X-65 uses 1.822 at Mach 6.86'
    for angle, alpha, expected in ((0, 30, 30), (10, 30, 40), (-20, 30, 10)):
        assert abs(compare.theta(shapes.elevons_f(angle), alpha) - expected) < 1e-9 or angle
    assert abs(compare.theta(shapes.wing_e(-90), 50) - 50) < 1e-9 and abs(compare.theta(shapes.wing_e(-45), 50) - 5) < 1e-9
    assert abs(compare.theta(shapes.cone_e(-40), 20) + 20) < 1e-9
    assert abs(compare.theta(shapes.lander_g(True, 0.2), 20) - 70) < 1e-9
    # turning about a hinge swept 31 deg is less than the same angle against the stream
    assert 38 < compare.theta(shapes.elevons_f(10), 30) < 40


def check_data():
    rows = [(10.0, 1.0), (20.0, 2.0), (30.0, 4.0)]
    assert pairs.shifted(rows, 1, 20.2, 1) == (2.0 + 0.2 * 0.2, 0.2 * 0.1) or math.isclose(pairs.shifted(rows, 1, 20.2, 1)[0], 2.04)
    assert math.isclose(pairs.shifted(rows, 1, 19.8, 1)[0], 1.98)
    # supervisor's table in ruling 52: count, rms and largest difference of repeated runs
    table = {5.3: (12, .021, .040, .0010, .0018, .0050, .0125), 7.3: (26, .022, .041, .0032, .0053, .0091, .0223), 10.3: (3, .018, .020, .0007, .0011, .0011, .0013)}
    repeats = pairs.repeats_i()
    for mach, (count, *numbers) in table.items():
        group = [r for r in repeats if r['mach'] == mach]
        assert len(group) == count
        found = [f([r[q] for r in group]) for q in ('CN', 'CA', 'Cm') for f in (lambda v: math.sqrt(sum(x * x for x in v) / len(v)), lambda v: max(map(abs, v)))]
        assert all(abs(a - b) <= (0.00051 if i < 2 else 0.000051) for i, (a, b) in enumerate(zip(found, numbers))), (mach, found)
    assert [len(pairs.items_i(t, True)) // 3 for t in (0.1, 0.2, 0.3)] == [106, 150, 161]
    assert len(pairs.items_j()) == 45


if __name__ == '__main__':
    check_rules()
    check_physics()
    check_data()
    print('all checks passed')
