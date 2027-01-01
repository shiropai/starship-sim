"""Batch 5 of C136 flown again after the repair of the border of the tables, against the
flights of before (ruling 153, section 5). For comparison only: batch 5 stays judged by the
flights of before, and number 192 of batch 6 is listed, not judged.

    python3 tools/c136_repair_compare.py join DIRECTORY OUT.jsonl COMMIT     every share, or nothing
    python3 tools/c136_repair_compare.py compare OLD.jsonl NEW.jsonl OUT.json
    python3 tools/c136_repair_compare.py --check                             made-up flights

A flight that never met the border and whose guidance never looked beyond half the Earth
(ruling 155, section 5 item 4) is the same bit for bit, or the program is wrong: the
comparison is refused. What could have been reached is worked out after the
flight and was repaired as well (C136_place_method.md, section 14): it is compared apart,
with every verdict that is another one now.
"""
import json
import math
import sys
import tempfile
from pathlib import Path

from c136_shards import LABEL, Refused, join, need, refuses, seal

ONLY_FOR = '修正後比較用：第五批的判定不變'
BATCH, FLIGHTS = 7, 1161
STUCK = ('new: no fix from 81.4 to 21.3 km', 192)
USUAL = 5.05
# worked out after the flight: what it could have reached
BEYOND = 'cycles_looking_beyond_half_the_earth'
REACH = {BEYOND, 'reach_m', 'gap_m', 'within_reach', 'reach_without_reversals_m', 'within_reach_without_reversals', 'reach_flown_m', 'reach_flown_without_trim_m', 'gap_flown_m', 'within_reach_flown', 'steady_flights', 'steady_flights_flown'}
LARGEST = 5


def read(path):
    lines = [json.loads(x) for x in Path(path).read_text().splitlines()]
    return lines[0], {(r['set'], r['number']): r['rows'] for r in lines[1:]}


def peak(row, name):
    return row['along'][name]


def moved(a, b):
    """Distance between two ends of a flight [m]."""
    return math.dist(a, b)


def arrived(row):
    return row['result']['distance_m'] < row['result']['allowed_m']


def change(old, new):
    """What another program made of a flight: place of the end, largest acceleration and dynamic pressure."""
    a, b = old['result'], new['result']
    of = lambda name: peak(new, name) - peak(old, name)
    return {'end_moves_m': moved(a['end_position_m'], b['end_position_m']), 'distance_m': [a['distance_m'], b['distance_m']], 'allowed_m': [a['allowed_m'], b['allowed_m']],
            'arrives': [arrived(old), arrived(new)], 'within_reach': [a['within_reach_flown'], b['within_reach_flown']],
            'peak_acceleration_changes_by_m_s2': of('peak_aerodynamic_acceleration_m_s2'), 'peak_dynamic_pressure_changes_by_Pa': of('peak_dynamic_pressure_Pa')}


def borders(row):
    """The flight with the two other borders against the usual one; None where it met none."""
    all_ = row['border']['other_borders']
    if all_ is None:
        return None
    usual = next(x for x in all_ if x['back_above'] == USUAL)
    out = []
    for x in all_:
        if x is usual:
            continue
        if 'error' in x or 'error' in usual:
            out.append({'back_above': x['back_above'], 'error': [usual.get('error'), x.get('error')]})
            continue
        out.append({'back_above': x['back_above'], 'end_moves_m': moved(x['end_position_m'], usual['end_position_m']),
                    'peak_heat_flux_changes_by_W_m2': x['peak_barrel_heat_flux_W_m2'] - usual['peak_barrel_heat_flux_W_m2'],
                    'peak_acceleration_changes_by_m_s2': x['peak_aerodynamic_acceleration_m_s2'] - usual['peak_aerodynamic_acceleration_m_s2']})
    return out


def reach(old, new, both):
    """The flights whose verdict on what could be reached is another one now."""
    of = lambda row: row['result']['within_reach_flown']
    other = [k for k in both if of(old[k]) != of(new[k])]
    return {'same_verdict': len(both) - len(other), 'another_verdict': [{'set': k[0], 'number': k[1], 'before': of(old[k]), 'after': of(new[k]), 'arrives_after': arrived(new[k])} for k in other]}


def compare(old_path, new_path, flights=FLIGHTS):
    (old_head, old), (head, new) = read(old_path), read(new_path)
    need(head['batch'] == BATCH and head['only_for'] == ONLY_FOR and old_head['batch'] == 5, 'not batch 5 and the flights for the comparison')
    need(all(old_head[k] == head[k] for k in ('rustc', 'inertia_sha256', 'check_cases_sha256')), 'another compiler or other tables')
    need(len(new) == flights and set(new) == set(old) | {STUCK} and STUCK not in old, 'not the same flights')
    name = lambda k: {'set': k[0], 'number': k[1]}
    flight = lambda row: {**{k: v for k, v in row.items() if k != 'border'}, 'result': {k: v for k, v in row['result'].items() if k not in REACH}}
    plain = lambda row: json.dumps(flight(row), sort_keys=True)
    met = lambda k: new[k]['border']['below_at_mach_5_or_more']
    looked = lambda k: new[k]['result'][BEYOND]
    ok = [k for k in sorted(old) if 'error' not in old[k] and 'error' not in new[k]]
    same = [k for k in ok if plain(old[k]) == plain(new[k])]
    other = [k for k in ok if k not in set(same)]
    wrong = [k for k in other if met(k) == 0 and looked(k) == 0]
    need(not wrong, f'{len(wrong)} flights differ, never met the border and never looked beyond half the Earth, stop: {wrong[:5]}')
    with_borders = [{**name(k), 'borders': b} for k in sorted(new) if (b := borders(new[k])) is not None]
    sizes = [x for r in with_borders for x in r['borders'] if 'error' not in x]
    most = lambda key: max((abs(x[key]) for x in sizes), default=None)
    parts = [r['border']['most_parts_of_a_step'] for r in new.values()]
    return {
        'label': LABEL, 'only_for': ONLY_FOR, 'generator': 'tools/c136_repair_compare.py',
        'before': {'commit': old_head['commit'], 'flights': len(old)}, 'after': {'commit': head['commit'], 'flights': len(new)},
        'same_bit_for_bit': len(same), 'met_no_border': sum(met(k) == 0 for k in new), 'met_the_border_and_same': sum(met(k) > 0 for k in same),
        'looked_beyond_half_the_earth': sum(looked(k) > 0 for k in ok),
        'changed': [{**name(k), 'below_at_mach_5_or_more': met(k), BEYOND: looked(k), **change(old[k], new[k])} for k in other],
        'reach': reach(old, new, ok),
        'an_error_in_one_of_them': [{**name(k), 'before': old[k].get('error'), 'after': new[k].get('error'), 'arrives_after': None if 'error' in new[k] else arrived(new[k])} for k in sorted(old) if 'error' in old[k] or 'error' in new[k]],
        'number_192': {**name(STUCK), **{k: new[STUCK].get(k) for k in ('result', 'error', 'border')}},
        'most_parts_of_a_step': {str(n): parts.count(n) for n in sorted(set(parts))},
        'other_borders_against_5_05': {
            'flights': len(with_borders), 'largest': {k: most(k) for k in ('end_moves_m', 'peak_heat_flux_changes_by_W_m2', 'peak_acceleration_changes_by_m_s2')},
            'moved_most': sorted((r for r in with_borders if all('error' not in x for x in r['borders'])), key=lambda r: -max(x['end_moves_m'] for x in r['borders']))[:LARGEST],
            'with_an_error': [r for r in with_borders if any('error' in x for x in r['borders'])]},
    }


def check():
    commit = 'a' * 40
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        common = {'label': LABEL, 'rustc': 'r', 'inertia_sha256': 'i', 'check_cases_sha256': 'c', 'every': 1}
        end = lambda x: {'end_position_m': [x, 0.0, 0.0], 'distance_m': x, 'allowed_m': 10.0, 'within_reach_flown': 'yes'}
        row = lambda x: {'result': end(x), 'along': {'peak_aerodynamic_acceleration_m_s2': 20.0 + x, 'peak_dynamic_pressure_Pa': 5e3}}
        one = lambda b, x: {'back_above': b, **end(x), 'peak_barrel_heat_flux_W_m2': 1e5 + x, 'peak_aerodynamic_acceleration_m_s2': 20.0 - x}
        border = lambda met: {'border': {'below_at_mach_5_or_more': met, 'most_parts_of_a_step': 3 if met else 1, 'other_borders': [one(5.025, 1.0), one(5.05, 3.0), one(5.1, 7.0)] if met else None}}
        judged = lambda r, verdict: {**r, 'result': {**r['result'], 'within_reach_flown': verdict}}
        before = {('s', 0): row(1.0), ('s', 1): row(2.0), ('s', 2): {'error': 'cp_max'}, ('s', 3): row(4.0)}
        looked = lambda r, cycles: {**r, 'result': {**r['result'], BEYOND: cycles}}
        after = {('s', 0): {**judged(row(1.0), 'border'), **border(0)}, ('s', 1): {**row(12.0), **border(5)}, ('s', 2): {**row(3.0), **border(0)}, ('s', 3): {**row(4.0), **border(2)}, STUCK: {**row(5.0), **border(9)}}
        after = {k: looked(r, 0) for k, r in after.items()}

        def write(name, head, rows):
            (tmp / name).write_text(''.join(json.dumps(x) + '\n' for x in [{**common, 'commit': commit, **head}, *({'set': s, 'number': n, 'seconds': 0, 'rows': r} for (s, n), r in rows.items())]))
            return tmp / name
        new_head = {'batch': BATCH, 'only_for': ONLY_FOR}
        old, new = write('old', {'batch': 5}, before), write('new', new_head, after)
        out = compare(old, new, 5)
        assert (out['same_bit_for_bit'], out['met_no_border'], out['met_the_border_and_same'], out['most_parts_of_a_step']) == (2, 2, 1, {'1': 2, '3': 3})
        assert [(c['number'], c['end_moves_m'], c['arrives'], c['peak_acceleration_changes_by_m_s2']) for c in out['changed']] == [(1, 10.0, [True, False], 10.0)]
        assert out['reach'] == {'same_verdict': 2, 'another_verdict': [{'set': 's', 'number': 0, 'before': 'yes', 'after': 'border', 'arrives_after': True}]}
        assert [(e['number'], e['before'], e['after'], e['arrives_after']) for e in out['an_error_in_one_of_them']] == [(2, 'cp_max', None, True)]
        assert out['number_192']['result']['distance_m'] == 5.0
        others = out['other_borders_against_5_05']
        assert others['flights'] == 3 and others['largest'] == {'end_moves_m': 4.0, 'peak_heat_flux_changes_by_W_m2': 4.0, 'peak_acceleration_changes_by_m_s2': 4.0}
        # the same flight bent: allowed only where the guidance looked beyond half the Earth
        bent = {**row(1.5), **border(0)}
        found = compare(old, write('beyond', new_head, {**after, ('s', 0): looked(bent, 4)}), 5)
        assert found['looked_beyond_half_the_earth'] == 1 and [(c['number'], c[BEYOND]) for c in found['changed']] == [(0, 4), (1, 0)]
        # a flight that met neither has to be the same; one that is missing, or another compiler, is refused
        refuses(compare, old, write('bent', new_head, {**after, ('s', 0): looked(bent, 0)}), 5)
        refuses(compare, old, write('short', new_head, {k: v for k, v in after.items() if k != ('s', 3)}), 4)
        refuses(compare, old, write('compiler', {**new_head, 'rustc': 'q'}, after), 5)
        refuses(compare, old, write('batch', {'batch': 5}, after), 5)
        (tmp / 'shares').mkdir()
        rows = list(after.items())
        for i in range(2):
            mine = rows[i::2]
            raw = write(f'raw{i}', {**new_head, 'share': i, 'shares': 2, 'flights_of_all_shares': 5, 'flights': len(mine)}, dict(mine))
            seal(raw, tmp / 'shares' / f'{i}.jsonl', commit)
        join(tmp / 'shares', tmp / 'joined', commit, {BATCH: 5})
        assert compare(old, tmp / 'joined', 5) == out
    print('ok')


def main(args):
    if args == ['--check']:
        return check()
    if len(args) == 4 and args[0] == 'join':
        return join(*args[1:], {BATCH: FLIGHTS})
    if len(args) == 4 and args[0] == 'compare':
        with open(args[3], 'x') as f:
            f.write(json.dumps(compare(*args[1:3]), ensure_ascii=False, indent=1) + '\n')
        return None
    raise SystemExit(__doc__)


if __name__ == '__main__':
    try:
        main(sys.argv[1:])
    except Refused as e:
        raise SystemExit(f'refused: {e}') from None
