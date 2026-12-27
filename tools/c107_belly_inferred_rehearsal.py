"""Rehearsal of the inferred flap range (section 4e of docs/findings/C107_2b_flap_method.md) with made-up points only. Neither the readings of N1 and
N4 nor the geometry of the Starship is used.

    python3 tools/c107_belly_inferred_rehearsal.py
"""
import functools

import c107_belly_compare as compare
import c107_belly_inferred as inferred
import c107_belly_inferred_run as widened_run
import c107_belly_models as models
import c107_belly_points as pointed

SHARES = (0.45, 0.70)            # made up: parts of the length
SIGMA = 0.02
SIZE = {'ship.diameter': 2.0, 'ship.height': 12.0}          # made up
ANY_RULING = min(p.name for p in inferred.RULINGS.glob('ruling-*.md'))     # some file that exists: made up like everything here
GOOD_RECORD = {'searched': {'製作端': 'a', '規格端': 'b', 'Gemini': 'c'}, 'supervisor_confirmed': ANY_RULING}
CONDITIONS = [(panel, mach, alpha) for panel in inferred.WIDENING['forward'] for mach in (0.3, 0.6, 0.9, 1.2) for alpha in (62.0, 75.0, 88.0)]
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

    by_of = lambda points, lines=lines_of, which='aft': inferred.widening(points, SHARES, which, lines_of=lines)
    out_of = lambda by, which='aft', found=PLAIN: inferred.flap(found, {**by, 'which': which}, SIZE, which, 0.6, 75.0)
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
    expect('an end of the force at 0, measured clearly below: no ratio, but the range widens', below['without ratio'] == below['points'] and out['C_N'][0] < PLAIN['C_N'][0] - 0.1, f"{below['without ratio']} points, {out['C_N']}")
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

    last = max(i for i, p in enumerate(inside) if p['panel'] == 'N4 F3')
    one = [{**p, 'station': p['station'] - 0.5} if i == last else p for i, p in enumerate(inside)]
    expect('a single point outside counts in full, no mean', by_of(one)['moment']['flap'][0] > 0.3, by_of(one)['moment']['flap'])
    wing = inside + [{**inside[0], 'panel': 'N1 wing', 'value': 99.0}, {**inside[0], 'mach': 1.46, 'value': 99.0}, {**inside[0], 'alpha': 59.0, 'value': 99.0}]
    expect('the wing of N1, Mach 1.46 and 59 deg are not used', by_of(wing) == by_of(inside))
    expect('a report without points is refused', refused(by_of, [p for p in inside if p['panel'] != 'N4 F3']))
    bare = [{k: v for k, v in p.items() if k != 'station'} if i % 2 else p for i, p in enumerate(ahead)]
    expect('points without a moment widen the force only', by_of(bare)['without moment'] == sum('station' not in p for p in bare if p['panel'] in inferred.WIDENING['aft']))

    leaning = [{**p, 'station': p['station'] - 0.4} if p['panel'] == 'N2 F6 30' else p for p in inside]
    expect('a leaning panel outside: the forward flap widens, the aft flap does not', by_of(leaning) == by_of(inside) and by_of(leaning, which='forward')['moment']['flap'][0] > by_of(inside, which='forward')['moment']['flap'][0] + 0.1)
    side = next(p for p in inside if p['panel'] == 'N4 F2')
    count = lambda mach, which: by_of(inside + [{**side, 'mach': mach}], which=which)['points'] - by_of(inside, which=which)['points']
    expect('N4 at Mach 1.46 and 1.96 counts for the forward flap only, 2.74 for neither', [count(m, w) for m in (1.46, 1.96, 2.74) for w in ('aft', 'forward')] == [0, 1, 0, 1, 0, 0])
    expect('the forward flap needs the leaning panels', refused(lambda: by_of([p for p in inside if p['panel'] != 'N2 F7 30'], which='forward')) and by_of([p for p in inside if p['panel'] != 'N2 F7 30'])['points'] > 0)
    expect('the widening of one flap is refused for the other', refused(inferred.flap, PLAIN, by_of(inside), SIZE, 'forward', 0.6, 75.0))

    fins = widened_run.centres()
    expect('N5: the trapezoids have the area and the centre of the drawn fins', all(abs(s['ahead']['trapezoid'] - s['ahead']['drawing']) < 1e-9 and abs(s['area'] - (s['chord'] + s['tip']) / 2 * s['span']) < 1e-9 for s in fins.values()),
           {n: (round(s['area'], 3), {k: round(v, 4) for k, v in s['ahead'].items()}) for n, s in fins.items()})
    expect('N5: exposed areas as printed in table III', abs(fins['S1V1']['area'] - 7.262) < 0.02 and abs(fins['S1V2']['area'] - 5.460) < 0.02 and abs(fins['V2']['area'] - 7.45) < 0.02)
    third = [{**p, 'station': p['station'] - 0.3} if p['panel'] == 'N5 S1V2 r3' else p for p in inside]
    expect('N5: one moment reference alone widens the moment of both flaps', all(by_of(third, which=w)['moment']['flap'][0] > by_of(inside, which=w)['moment']['flap'][0] + 0.1 for w in ('aft', 'forward')))
    expect('N5: a fin without any point is refused', all(refused(lambda: by_of([p for p in inside if not p['panel'].startswith(f'N5 {fin} ')], which=w)) for fin in ('V2', 'S1V1', 'S1V2') for w in ('aft', 'forward')))
    without = widened_run.groups('aft')['without N5']
    expect('listed beside: the group without N5 does not see it', inferred.widening(third, SHARES, 'aft', lines_of, without) == inferred.widening(inside, SHARES, 'aft', lines_of, without))

    curve = lambda config, coef, height, machs: [{'report': 'N5', 'page': 1, 'coef': coef, 'config': config, 'mach': m, 'alpha': a, 'value': height + a / 100, 'alpha_error': 0.1, 'error': 0.01} for m in machs for a in (60.0, 65.0, 70.0)]
    every, some = pointed.N5_MACHS, (0.8, 0.95, 1.1)
    made = [q for coef, up in (('CN', 1.0), ('CM', -1.0)) for config, height, machs in (('B1', 0.0, every), ('B1V2', up, some), ('B1S1', 0.2 * up, every), ('B1S1V1', 1.5 * up, every), ('B1S1V2', -0.5 * up, every)) for q in curve(config, coef, height, machs)]
    increments, _ = pointed.points(made)
    values = {p['panel']: p['value'] for p in increments}
    expect('N5: differences of the right pairs', [round(values[f'N5 {f} r0'], 3) for f in ('V2', 'S1V1', 'S1V2')] == [1.0, 1.3, -0.7])
    expect('N5: no difference where one configuration is missing, and it is listed', widened_run.missing(increments) == ['V2 Mach 0.9', 'V2 Mach 1.05'])
    expect('N5: station from each moment reference', all(abs(next(p['station'] for p in increments if p['panel'] == f'N5 V2 r{k}') - (c + ref) / 17.981) < 1e-3 for k, (c, ref) in enumerate(models.N5_REFERENCES)))
    expect('N5: points against the expected sign are listed and stay in', {p['panel'][:7] for p in widened_run.wrong_way(increments)} == {'N5 S1V2'} and sum(p['panel'] == 'N5 S1V2 r0' for p in increments) == 15)

    records = (None, {}, {'searched': GOOD_RECORD['searched']}, *({**GOOD_RECORD, 'supervisor_confirmed': v} for v in ('yes', True, '', 'ruling-that-does-not-exist.md', '../reviews/' + ANY_RULING)), {**GOOD_RECORD, 'searched': {'製作端': 'a', '規格端': 'b', 'Duet': 'c'}},
               {**GOOD_RECORD, 'searched': {'製作端': 'a', 'Gemini': 'c'}}, {**GOOD_RECORD, 'searched': {'製作端': 'a', '規格端': '', 'Gemini': 'c'}})
    expect('no Starship numbers without a complete search record', all(refused(inferred.starship, 'aft', 0.6, 75.0, 90.0, 'filled', by, r) for r in records))
    inferred.confirmed(inferred.search_record())            # on record since ruling 123
    inferred.confirmed(GOOD_RECORD)
    expect('outside the scope is refused with a good record too', all(refused(inferred.starship, *q, 'filled', by, GOOD_RECORD) for q in (
        ('aft', 1.46, 75.0, 90.0), ('forward', 1.96, 75.0, 90.0), ('aft', 0.6, 59.0, 90.0), ('aft', 0.6, 91.0, 90.0), ('aft', 0.6, 75.0, 30.0), ('aft', 0.0, 75.0, 90.0), ('wing', 0.6, 75.0, 90.0))))
    inferred.in_scope('forward', 1.9, 75.0, 90.0)
    expect('forward flap between Mach 1.46 and 1.96: in scope, refused without the record', refused(inferred.starship, 'forward', 1.7, 75.0, 90.0, 'filled', by, None))
    print('all as expected' if good else 'NOT as expected')
    return 0 if good else 1


if __name__ == '__main__':
    raise SystemExit(main())
