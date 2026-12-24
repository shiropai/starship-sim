"""Rehearsal of the inferred flap range (section 4e of docs/findings/C107_2b_flap_method.md) with made-up points only. Neither the readings of N1 and
N4 nor the geometry of the Starship is used.

    python3 tools/c107_belly_inferred_rehearsal.py
"""
import functools

import c107_belly_compare as compare
import c107_belly_inferred as inferred

SHARES = (0.45, 0.70)            # made up: parts of the length
SIGMA = 0.02
SIZE = {'ship.diameter': 2.0, 'ship.height': 12.0}          # made up
ANY_RULING = min(p.name for p in inferred.RULINGS.glob('ruling-*.md'))     # some file that exists: made up like everything here
GOOD_RECORD = {'searched': {'製作端': 'a', '規格端': 'b', 'Gemini': 'c'}, 'supervisor_confirmed': ANY_RULING}
CONDITIONS = [(panel, mach, alpha) for panel in inferred.WIDENING for mach in (0.3, 0.6, 0.9, 1.2) for alpha in (62.0, 75.0, 88.0)]
PLAIN = {'C_N': (1.0, 4.0), 'C_Y': (-0.5, 0.5), 10.0: (-9.0, 3.0)}
lines_of = functools.lru_cache(maxsize=None)(inferred.model_lines)


def refused(function, *given):
    try:
        function(*given)
    except ValueError:
        return True
    return False


def point(panel, mach, alpha, force=lambda pair: sum(pair) / 2, station=None):
    """A point whose force and place [from the nose, body lengths] are chosen from one calculated variant unless given."""
    _, model = compare.PANELS[panel]
    lines = lines_of(panel, mach, alpha)
    pair = min(f for f, _ in lines), max(f for f, _ in lines)
    value = force(pair)
    nearest = min(lines, key=lambda l: abs(l[0] - value))
    return {'panel': panel, 'mach': mach, 'alpha': alpha, 'sigma': SIGMA, 'value': value / model['area'],
            'station': -nearest[1] / nearest[0] / model['length'] if station is None else station}


def variant_points(which):
    """Points that are exactly one of the calculated variants."""
    points = []
    for c in CONDITIONS:
        force, zero = sorted(lines_of(*c))[which]
        _, model = compare.PANELS[c[0]]
        points.append({'panel': c[0], 'mach': c[1], 'alpha': c[2], 'sigma': SIGMA, 'value': force / model['area'], 'station': -zero / force / model['length']})
    return points


def main():
    good = True

    def expect(name, holds, detail=''):
        nonlocal good
        good &= bool(holds)
        print('ok ' if holds else 'BAD', name, detail)

    by_of = lambda points, lines=lines_of: inferred.widening(points, SHARES, lines_of=lines)
    out_of = lambda by, which='aft', found=PLAIN: inferred.flap(found, by, SIZE, which, 0.6, 75.0)
    holds = lambda outer, inner: outer[0] <= inner[0] + 1e-9 and outer[1] >= inner[1] - 1e-9

    same = lambda a, b: all(abs(x - y) < 1e-6 for x, y in zip(a, b))

    for name, which in (('least', 0), ('largest', -1), ('middle', len(lines_of(*CONDITIONS[0])) // 2)):
        out = out_of(by_of(variant_points(which)))
        expect(f'the variant with the {name} force: nothing changes', all(same(out[k], PLAIN[k]) for k in PLAIN))

    inside = variant_points(-1)
    ahead = [{**p, 'station': p['station'] - 0.3} for p in inside]
    out = out_of(by_of(ahead))
    expect('force within, moment outside (nose up): the force stays, the upper moment widens', same(out['C_N'], PLAIN['C_N']) and out[10.0][1] > PLAIN[10.0][1] + 0.1, out[10.0])
    behind = out_of(by_of([{**p, 'station': p['station'] + 0.3} for p in inside]))
    expect('the same nose down: the lower moment widens', same(behind['C_N'], PLAIN['C_N']) and behind[10.0][0] < PLAIN[10.0][0] - 0.1, behind[10.0])

    up_only = {**by_of(inside), 'moment': {'flap': (0.2, 0.0), 'body': (0.0, 0.0)}}
    forward, aft = out_of(up_only, 'forward')[10.0], out_of(up_only, 'aft')[10.0]
    expect('forward flap: one direction measured widens both ends alike', abs((PLAIN[10.0][0] - forward[0]) - (forward[1] - PLAIN[10.0][1])) < 1e-9 and forward[0] < PLAIN[10.0][0])
    expect('aft flap: only its own direction', aft[0] == PLAIN[10.0][0] and aft[1] == forward[1])

    zero_low = lambda *c: ((0.0, 0.0), (0.4, -0.2))                                      # calculated force 0 to 0.4 sq in
    below = by_of([{**p, 'value': -0.5} for p in inside], zero_low)
    out = out_of(below)
    expect('an end of the force at 0, measured clearly below: no ratio, but the range widens', below['without ratio'] == len(inside) and out['C_N'][0] < PLAIN['C_N'][0] - 0.1, f"{below['without ratio']} points, {out['C_N']}")
    expect('without the excess that case would widen nothing', compare.widened(PLAIN['C_N'], below['ratios']) == PLAIN['C_N'])

    peak = inferred.largest_excess(0.0, 1.0, [(1.0, 0.0), (-1.0, 1.0)], (0.0, 1.0))     # gap 1 - max(x, 1 - x): 0 at both ends, 0.5 in the middle
    expect('largest excess half way between two places is found', abs(peak - 0.5) < 1e-6, f'{peak:.4f}')
    lopsided = inferred.largest_excess(0.0, 1.0, [(1.0, 0.0), (-3.0, 1.01)], (0.0, 1.0))
    expect('and between two places of the dense row', abs(lopsided - (1 - 1.01 / 4)) < 1e-6, f'{lopsided:.6f}')

    by = by_of(ahead)
    out = out_of(by)
    arm = [m / f for f in PLAIN['C_N'] for m in PLAIN[10.0]]
    expect('least force with the largest moment is in the range, though one force times one place cannot give it', out[10.0][1] / out['C_N'][0] > max(arm[2:]) and out['C_N'][0] <= PLAIN['C_N'][0])
    both = [{**p, 'value': p['value'] * 1.5, 'station': p['station'] + 0.2} for p in inside] + ahead
    for pair in ((-2.0, 1.0), (-3.0, -1.0), (0.0, 2.0), (0.0, 0.0)):
        out = out_of(by_of(both), found={'C_N': pair, 'C_Y': pair, 10.0: pair})
        expect(f'ends {pair}: the old range stays inside', all(holds(v, pair) for v in out.values()))
    expect('1.5 of the upper end: ratio 1.5', abs(by_of(both)['ratios'][1] - 1.5) < 1e-6)

    one = inside[:-1] + [{**inside[-1], 'station': inside[-1]['station'] - 0.5}]
    expect('a single point outside counts in full, no mean', by_of(one)['moment']['flap'][0] > 0.3, by_of(one)['moment']['flap'])
    wing = inside + [{**inside[0], 'panel': 'N1 wing', 'value': 99.0}, {**inside[0], 'mach': 1.46, 'value': 99.0}, {**inside[0], 'alpha': 59.0, 'value': 99.0}]
    expect('the wing of N1, Mach 1.46 and 59 deg are not used', by_of(wing) == by_of(inside))
    expect('a report without points is refused', refused(by_of, [p for p in inside if p['panel'] != 'N4 F3']))
    bare = [{k: v for k, v in p.items() if k != 'station'} if i % 2 else p for i, p in enumerate(ahead)]
    expect('points without a moment widen the force only', by_of(bare)['without moment'] == len(bare) // 2)

    records = (None, {}, {'searched': GOOD_RECORD['searched']}, *({**GOOD_RECORD, 'supervisor_confirmed': v} for v in ('yes', True, '', 'ruling-that-does-not-exist.md', '../reviews/' + ANY_RULING)), {**GOOD_RECORD, 'searched': {'製作端': 'a', '規格端': 'b', 'Duet': 'c'}},
               {**GOOD_RECORD, 'searched': {'製作端': 'a', 'Gemini': 'c'}}, {**GOOD_RECORD, 'searched': {'製作端': 'a', '規格端': '', 'Gemini': 'c'}})
    expect('no Starship numbers without a complete search record', all(refused(inferred.starship, 'aft', 0.6, 75.0, 90.0, 'filled', by, r) for r in records))
    expect('there is no record now', inferred.search_record() is None)
    inferred.confirmed(GOOD_RECORD)
    expect('outside the scope is refused with a good record too', all(refused(inferred.starship, *q, 'filled', by, GOOD_RECORD) for q in (
        ('aft', 1.46, 75.0, 90.0), ('aft', 0.6, 59.0, 90.0), ('aft', 0.6, 91.0, 90.0), ('aft', 0.6, 75.0, 30.0), ('aft', 0.0, 75.0, 90.0), ('wing', 0.6, 75.0, 90.0))))
    print('all as expected' if good else 'NOT as expected')
    return 0 if good else 1


if __name__ == '__main__':
    raise SystemExit(main())
