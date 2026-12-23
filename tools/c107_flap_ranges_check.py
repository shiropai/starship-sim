"""Checks of c107_flap_ranges.py on made-up data, before it reads any measurement (method section 8, ruling 56).

  python3 tools/c107_flap_ranges_check.py

From the frozen comparison only the CALCULATED (Newtonian) increments and the test conditions are used, to check the geometry.
"""
import math
import random

import c107_compare as compare
import c107_flap_ranges as fr

MACH = 6.8
TRUE = lambda t: 0.02 + 0.95 * math.sin(math.radians(t))**2  # the made-up c(theta), 0.02 on the leeward side
CURVED = lambda t: float(sum(w * TRUE(n) for w, n in zip(fr.weights(max(t, 0.0), list(fr.GRID)), fr.GRID)))


def point(first, second, value=None, error=0.004, factors=(-0.1, 0.1)):
    terms = tuple((t if t > 0 else None, f) for t, f in zip((first, second), factors))
    exact = sum(f * CURVED(t) for t, f in zip((first, second), factors))
    return {'terms': terms, 'value': exact if value is None else value, 'error': error, 'mach': MACH, 'exact': exact, 'calculated': exact}


def noisy(angles, seed, base=-5.0):
    draw = random.Random(seed)
    clean = [point(base, t) for t in angles]
    return [{**p, 'value': p['exact'] + draw.uniform(-1, 1) * p['error']} for p in clean]


def widths(table):
    return [math.inf if r is None else r[1] - r[0] for r in table]


ALL = [2.5 * i for i in range(1, 35)]


def check_leeward():
    expected = {(5.3, 15): .001, (5.3, 25): .008, (5.3, 35): .024, (5.3, 40): .039, (6.8, 15): .002, (6.8, 25): .008, (6.8, 35): .023,
                (6.8, 40): .036, (10.3, 15): .002, (10.3, 25): .009, (10.3, 35): .023, (10.3, 40): .035}
    found = {k: fr.leeward_edge(*k) for k in expected}
    print('leeward edge', {k: round(v, 4) for k, v in found.items()})
    assert all(abs(found[k] - v) <= 0.0011 for k, v in expected.items())
    assert max(found.values()) <= fr.LEEWARD_HIGH


def check_geometry():
    """With c = sin^2 the terms must give the panel program's own increments (no body in the shapes compared)."""
    worst, count = 0.0, 0
    for row in fr.frozen_items():
        if row['set'] == 'G':
            continue
        terms, _ = fr.terms(row, row['variant'])
        value = sum(f * math.sin(math.radians(t))**2 for t, f in terms if t is not None)
        worst, count = max(worst, abs(value - row['calculated']) / row['error']), count + 1
    print(f'geometry: {count} increments, largest difference {worst:.3f} of the error of the point')
    assert count > 300 and worst < 0.02


def check_truth_inside():
    for seed in range(10):
        many, few = noisy(ALL, seed), noisy(ALL[::5], seed)
        result = fr.piece({'one': many})
        for (low, high), t in zip(result['raw'], fr.GRID):
            assert low - 1e-6 <= CURVED(t) <= high + 1e-6, (seed, t, low, CURVED(t), high)
        assert sum(w > v for w, v in zip(widths(fr.piece({'one': few})['raw']), widths(result['raw']))) >= 8


def check_differences_only():
    """Without a leeward end no absolute value may come out."""
    result = fr.piece({'one': [point(t, t + 10) for t in range(20, 60, 2)]})
    assert all(r is None for t, r in zip(fr.GRID, result['range']) if t >= 15)


def check_wide_node_is_not_determined():
    """A node wider than 0 to Cp,max is listed but not used, however finite it is."""
    result = fr.piece({'one': [{**p, 'error': 0.06} for p in noisy(ALL, 2)]})
    wide = [i for i, r in enumerate(result['raw']) if 1.0 < r[1] - r[0] < math.inf]
    assert wide and all(result['range'][i] is None for i in wide)


def check_contradiction_widens():
    base = noisy(ALL, 1)
    against = base + [{**p, 'value': p['value'] * 1.5} for p in base[10:22]]
    calm, torn = fr.piece({'one': base}), fr.piece({'one': against})
    assert torn['relaxation'] > calm['relaxation'] + 1e-6
    a, b = widths(calm['raw'][3:11]), widths(torn['raw'][3:11])
    assert all(y > x for x, y in zip(a, b)), (a, b)
    # counterexample: with e in place of 2 e the same data give a narrower range, the fault ruling 56 found
    source = fr.rows(against, fr.GRID)
    e = torn['relaxation'] + 1e-6
    limits = [(fr.vacuum(MACH), fr.LEEWARD_HIGH)] + [(fr.vacuum(MACH), None)] * (len(fr.GRID) - 1)
    size = 0.1
    width = lambda k, i: sum(-fr.solve(s * fr.weights(fr.GRID[i], fr.GRID), source[0] / size, (source[1] - k * e) / size, (source[2] + k * e) / size, limits) for s in (1, -1))
    assert min(width(1, i) / width(2, i) for i in (4, 5, 6)) < 0.5


def reports(change=None):
    """Four made-up reports with one surface each; `change` alters the points of report H."""
    out = {(name, 'flap'): {'one': noisy(ALL, i)} for i, name in enumerate(fr.REPORTS)}
    if change:
        out['H', 'flap'] = {'one': [change(p) for p in out['H', 'flap']['one']]}
    return out


def check_faults_are_caught():
    good = fr.analyse(reports(), {})
    print('made-up reports: widening', round(good['widening'], 4), 'stop', good['stop'])
    assert not good['stop'] and good['widening'] < 0.02
    for (t, r) in zip(fr.GRID[1:12], good['final'][1:12]):
        assert r[0] <= CURVED(t) <= r[1]
    swap = lambda p: {**p, 'terms': tuple((t, -f) for t, f in p['terms'])}
    faults = {'angles swapped': swap, 'area 2 times': lambda p: {**p, 'terms': tuple((t, 2 * f) for t, f in p['terms'])},
              'lever sign': lambda p: {**p, 'value': -p['value']}, 'offset': lambda p: {**p, 'value': p['value'] + 0.02}}
    for name, change in faults.items():
        bad = fr.analyse(reports(change), {})
        print(f'  {name}: widening {bad["widening"]:.3f}, stop conditions {len(bad["stop"])}')
        assert bad['stop'] or bad['widening'] > 5 * good['widening'] + 0.05, name


def check_not_checkable():
    """A report whose angles nobody else determines counts as not checkable, never as held."""
    data = {(n, 'flap'): {'one': noisy([t for t in ALL if t < 28], i)} for i, n in enumerate(('F', 'H'))}
    data['E', 'flap'] = {'one': noisy(ALL, 5)}
    result = fr.analyse(data, {})
    t = result['left_out']['E']
    assert t['not_checkable'] > 10 and t['held'] + t['not_checkable'] <= t['points']
    assert any(s.startswith('2') for s in result['stop']) and any(s.startswith('5') for s in result['stop'])


def check_66_degrees_ends_the_checked_range():
    """A look-up at 63 deg uses 60 and 66 deg only (ruling 56, additions 2 and 3)."""
    marked = [(float(t), float(t)) for t in fr.GRID]
    assert all(abs(fr.at(marked, t)[0] - t) < 1e-9 for t in (0, 3, 15, 37.5, 63, 66, 70, 80, 85, 90))
    for node, needed in ((60, True), (66, True), (75, False), (52.5, False), (82.5, False)):
        holed = [None if t == node else r for t, r in zip(fr.GRID, marked)]
        assert (fr.at(holed, 63) is None) == needed, node
    for line in fr.LINES:
        used = [n for n, w in zip(line, fr.weights(63.0, line)) if w > 0]
        assert used == [60.0, 66.0]
    assert set(fr.LINES[0]) <= set(fr.GRID)


def check_never_held_stops():
    """A clear increment between two leeward angles fits no widening and must stop the run."""
    data = reports()
    data['F', 'flap'] = {'one': data['F', 'flap']['one'] + [point(-20, -5, value=0.05, error=0.004)]}
    result = fr.analyse(data, {})
    assert result['left_out']['F']['clear_never_held'] == 1 and any(s.startswith('6') for s in result['stop'])


def check_forces_only_widen():
    base = fr.analyse(reports(), {})
    odd = {('F', 'flap'): {'one': [point(-5, 40, value=0.09)]}}
    assert fr.analyse(reports(), odd)['widening'] > base['widening'] + 0.05


def changed(data, others=None):
    return fr.analyse_changed(data, others or {}, {k: fr.piece(v) for k, v in data.items()}, fr.allowed_nodes(data))


def check_changed_rules():
    """Uninformative surfaces set nothing, and the measured value does not decide who may set a node."""
    data = {(n, 'flap'): {'one': noisy([t for t in ALL if low <= t <= high], i)} for i, (n, low, high) in enumerate((('F', 10, 58), ('I', 20, 60), ('E', 1, 85)))}
    noise = [{**p, 'error': 0.2} for p in noisy(ALL, 9)]
    data['H', 'flap'] = {'one': noise}
    allowed = fr.allowed_nodes(data)
    assert ('H', 'flap') not in allowed and allowed['I', 'flap'][-1] == 60.0, allowed
    loud = {**data, ('H', 'flap'): {'one': [{**p, 'value': 9.0} for p in noise]}}
    assert fr.allowed_nodes(loud) == allowed
    edges = {('I', 'flap'): {'one': [p for p in data['I', 'flap']['one'] if p['terms'][1][0] > 37]}, ('F', 'flap'): data['F', 'flap']}
    assert fr.allowed_nodes(edges)['I', 'flap'][0] == 37.5  # the nearest node, not the one below
    result = changed(data)
    assert not result['stop'], result['stop']
    assert result['left_out']['I']['clear_checked_without_extension'] <= result['left_out']['I']['clear_checked_once_per_point']
    few = {**data, ('I', 'flap'): {'one': data['I', 'flap']['one'][:2]}}
    assert any(s.startswith('5') for s in changed(few)['stop'])


def check_end_tolerance():
    table = [None if t > 60 else (0.0, 1.0) for t in fr.GRID]
    assert fr.at(table, 60.4, fr.END_TOLERANCE) == (0.0, 1.0)
    assert fr.at(table, 60.6, fr.END_TOLERANCE) is None and fr.at(table, 60.4) is None


def check_lookup():
    final = changed(reports())
    alone = {**final, 'reports_per_node': [1] * 13}
    assert fr.lookup(alone, 40, 20)['report_only'] is True
    assert fr.lookup(final, 40, 20)['report_only'] is False and fr.lookup(final, 70, 20)['report_only'] is True
    assert fr.lookup(final, -10, 20) == {'low': fr.vacuum(20), 'high': 0.04, 'report_only': False, 'leeward': True}
    assert fr.lookup({**final, 'final': [(-1.0, 1.0)] * 13}, 5, 10)['low'] == fr.vacuum(10)
    for bad in (lambda: fr.lookup(final, 86, 20), lambda: fr.lookup({**final, 'final': [None] * 13}, 40, 20), fr.hinge_moment):
        try:
            bad()
        except ValueError:
            continue
        raise AssertionError('no error')


if __name__ == '__main__':
    for name, check in list(globals().items()):
        if name.startswith('check_'):
            check()
            print('ok', name)
