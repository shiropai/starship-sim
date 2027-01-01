"""Why cases of batch 1 of C136 missed (ruling 127, sections 1 and 5), from the flights of batch 4.

    python3 tools/c136_causes.py BATCH4.jsonl FORMAL_RUN.json OUT.json
    python3 tools/c136_causes.py --check          made-up flights

One cause for every case that missed in batch 1 or misses without the attitude error:
  A  attitude error: missed, and arrives when only that error is taken away;
  D  a good plan was thrown away: misses although everything is known;
  B  accelerometer bias: arrives when every sensor error is taken away;
  C  the coefficients are known too late: misses without any sensor error, arrives with everything known, and the
     target leaves what the true coefficients can still reach before the end.
What fits none of them is listed as `open`, and then no new batch may fly. The cases were seen before: this tells
causes apart, it is no evidence that a rule works. NOT REVIEWED, NOT VALIDATED.
"""
import json
import sys
from pathlib import Path

REACHED = Path(__file__).parent.parent / 'data/reports/c136_batch1_reached.json'
SETS = {'no_attitude': 'causes: no attitude error', 'no_sensors': 'causes: no sensor error', 'known': 'causes: everything known'}
AS_FLOWN, ORDERS = 'causes: as flown', 'causes: the same orders, half step'
MOST_MOVED = 0.1        # of the allowed distance: the limit of check 4


def ratio(row):
    r = row.get('result')
    return None if r is None else r['distance_m'] / r['allowed_m']


def cause(before, no_attitude, no_sensors, known, leaves):
    """Ratios of distance to allowed distance (None: the flight has an error); `leaves`: time or None."""
    if None in (no_attitude, no_sensors, known):
        return 'open'
    if no_attitude <= 1:
        return 'A' if before > 1 else None
    if known > 1:
        return 'D'
    if no_sensors <= 1:
        return 'B'
    return 'C' if leaves is not None else 'open'


def report(flights, reached, provenance):
    of = {(f['set'], f['number']): f['rows'] for f in flights}
    numbers = [c['number'] for c in reached]
    wanted = {(s, n) for s in SETS.values() for n in numbers} | {k for k in of if k[0] in (AS_FLOWN, ORDERS)}
    if set(of) != wanted or len(flights) != len(of):
        raise SystemExit(f'refused: not the flights of batch 4 ({len(of)}, {len(wanted)} wanted)')
    rows = []
    for c in reached:
        got = {k: of[s, c['number']] for k, s in SETS.items()}
        r = {k: ratio(v) for k, v in got.items()}
        before = c['distance_m'] / c['allowed_m']
        leaves = got['no_sensors'].get('range_left', {}).get('leaves_s')
        rows.append({'number': c['number'], 'batch_1': before, **r, 'leaves_s': leaves, 'cause': cause(before, r['no_attitude'], r['no_sensors'], r['known'], leaves)})
    repeated = [{'number': n, 'is_the_stored_flight': v['result']['distance_m'] == next(c['distance_m'] for c in reached if c['number'] == n)} for (s, n), v in of.items() if s == AS_FLOWN]
    orders = [{'number': n, 'moved_over_allowed': v['end_moves_over_allowed'], 'speed_changes_by': v['speed_changes_by'], 'same_step_is_the_flight': v['same_step_is_the_flight'],
               'cause': 'D' if v['same_step_is_the_flight'] and v['end_moves_over_allowed'] < MOST_MOVED else 'open'} for (s, n), v in of.items() if s == ORDERS]
    found = [r for r in rows if r['cause']]
    count = {k: sum(r['cause'] == k for r in found) for k in ('A', 'B', 'C', 'D', 'open')}
    done = count['open'] == 0 and all(r['is_the_stored_flight'] for r in repeated) and all(o['cause'] == 'D' for o in orders) and repeated and orders
    return {'provenance': provenance, 'label': 'not reviewed, not validated; tells causes apart, no evidence for any rule',
            'every_miss_has_a_cause': bool(done), 'counts': {'reached': len(rows), 'missed_in_batch_1': sum(r['batch_1'] > 1 for r in rows), **{k + '_misses': sum(r[k] is None or r[k] > 1 for r in rows) for k in SETS}, 'cause': count},
            'flown_again': repeated, 'half_step_with_the_same_orders': orders, 'ratios_of_distance_to_allowed': rows}


def check():
    assert cause(5, 0.5, 0.1, 0.0, None) == 'A' and cause(0.5, 0.5, 9, 9, None) is None
    assert cause(5, 2, 2, 1.5, 9.0) == 'D' and cause(0.5, 2, 0.9, 0.0, None) == 'B'
    assert cause(5, 2, 2, 0.0, 9.0) == 'C' and cause(5, 2, 2, 0.0, None) == 'open'
    assert cause(5, None, 2, 0.0, 9.0) == 'open' and cause(5, 1.0, 2, 0.0, 9.0) == 'A'
    reached = [{'number': n, 'distance_m': d, 'allowed_m': 2.0} for n, d in ((11, 8.0), (22, 1.0))]
    row = lambda d: {'result': {'distance_m': d, 'allowed_m': 2.0}, 'range_left': {'leaves_s': 3.0}}
    made = [{'set': s, 'number': n, 'rows': row(1.0)} for s in SETS.values() for n in (11, 22)]
    again = {'set': ORDERS, 'number': 231, 'rows': {'end_moves_over_allowed': 0.01, 'speed_changes_by': 0.0, 'same_step_is_the_flight': True}}
    good = [*made, {'set': AS_FLOWN, 'number': 11, 'rows': row(8.0)}, again]
    out = report(good, reached, {})
    assert out['every_miss_has_a_cause'] and out['counts']['cause'] == {'A': 1, 'B': 0, 'C': 0, 'D': 0, 'open': 0} and out['counts']['missed_in_batch_1'] == 1
    for bad in ({**again, 'rows': {**again['rows'], 'end_moves_over_allowed': 0.2}}, {**again, 'rows': {**again['rows'], 'same_step_is_the_flight': False}}):
        assert not report([*good[:-1], bad], reached, {})['every_miss_has_a_cause']
    assert not report([*made, {'set': AS_FLOWN, 'number': 11, 'rows': row(8.1)}, again], reached, {})['every_miss_has_a_cause']
    failed = [{**f, 'rows': {'error': 'x'}} if f['number'] == 22 and f['set'] == SETS['known'] else f for f in good]
    assert report(failed, reached, {})['counts']['cause']['open'] == 1
    for some in (good[1:], [*good, good[0]]):
        try:
            report(some, reached, {})
        except SystemExit:
            continue
        raise AssertionError('not refused')
    print('ok')


def main():
    if sys.argv[1:] == ['--check']:
        return check()
    batch, formal, target = sys.argv[1:]
    lines = Path(batch).read_text().splitlines()
    head, provenance = json.loads(lines[0]), json.loads(Path(formal).read_text())
    if head['commit'] != provenance['commit'] or head['batch'] != 4 or not provenance.get('run_id'):
        raise SystemExit('refused: the flights and the record of the run do not belong together')
    out = report([json.loads(x) for x in lines[1:]], json.loads(REACHED.read_text())['cases'], provenance)
    with open(target, 'x') as f:
        f.write(json.dumps(out, indent=1) + '\n')
    print(out['every_miss_has_a_cause'], out['counts'])


if __name__ == '__main__':
    main()
