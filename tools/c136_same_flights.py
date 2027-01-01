"""The seen flights of C136 (tests/support/entry_closed_same.rs) before and after a change of
the program that must not change the guidance (review 2027-01-02-h, section 1).

    python3 tools/c136_same_flights.py join DIRECTORY OUT.jsonl COMMIT      every share, or nothing
    python3 tools/c136_same_flights.py compare BEFORE.jsonl AFTER.jsonl OUT.json
    python3 tools/c136_same_flights.py --check                              made-up flights

`compare` is for other mathematical functions: the ends may move and every move is listed,
but what could be reached, whether it arrived and the words of an error stay as they were
for every flight, or nothing is written. Where the program must stay the same bit for bit:
`c136_shards.py same`.
"""
import json
import math
import sys
import tempfile
from pathlib import Path

from c136_shards import LABEL, Refused, join, need, refuses

BATCH, FLIGHTS = 8, 102
REACH = ('within_reach_flown', 'within_reach', 'within_reach_without_reversals')


def read(path):
    head, *rows = [json.loads(x) for x in Path(path).read_text().splitlines()]
    need(head.get('batch') == BATCH and head['label'] == LABEL, f'{path}: not these flights')
    return head, {(r['set'], r['number']): r['rows'] for r in rows}


def says(row):
    """What has to stay: the words of the error, or the marks and whether it arrived."""
    if 'error' in row:
        return row['error']
    r = row['result']
    return [*(r[k] for k in REACH), r['distance_m'] < r['allowed_m']]


def compare(before, after):
    (a, old), (b, new) = read(before), read(after)
    need(old.keys() == new.keys() and len(old) == FLIGHTS, 'not the same flights')
    need(a['commit'] != b['commit'], 'one program against itself')
    need(all(a[k] == b[k] for k in ('rustc', 'inertia_sha256', 'check_cases_sha256')), 'another compiler or other tables')
    other = [(k, says(old[k]), says(new[k])) for k in old if says(old[k]) != says(new[k])]
    need(not other, f'{len(other)} of {len(old)} say something else: {other}')
    pairs = [(k, old[k]['result'], new[k]['result']) for k in old if 'result' in old[k]]
    moves = [{'set': k[0], 'number': k[1], 'end_moves_m': math.dist(x['end_position_m'], y['end_position_m']), 'distance_m': [x['distance_m'], y['distance_m']], 'allowed_m': y['allowed_m']} for k, x, y in pairs]
    return {'before': a['commit'], 'after': b['commit'], 'flights': len(old), 'errors_with_the_same_words': len(old) - len(pairs),
            'same_bit_for_bit': sum(old[k] == new[k] for k in old), 'moves': sorted(moves, key=lambda m: -m['end_moves_m'])}


def check():
    row = lambda x, **more: {'result': {'end_position_m': [x, 0.0, 0.0], 'distance_m': x, 'allowed_m': 1e3, **{k: 'yes' for k in REACH}, **more}}
    good = {n: row(float(n)) for n in range(1, FLIGHTS)} | {0: {'error': 'mach'}}
    with tempfile.TemporaryDirectory() as tmp:
        def write(name, rows, commit, **more):
            head = {'commit': commit, 'label': LABEL, 'batch': BATCH, 'rustc': 'r', 'inertia_sha256': 'i', 'check_cases_sha256': 'c', **more}
            path = Path(tmp, name)
            path.write_text(''.join(json.dumps(x) + '\n' for x in [head, *({'set': 's', 'number': n, 'rows': r} for n, r in rows.items())]))
            return path
        before = write('before', good, 'a')
        found = compare(before, write('after', good | {5: row(8.0)}, 'b'))
        assert (found['same_bit_for_bit'], found['errors_with_the_same_words'], found['moves'][0]['number'], found['moves'][0]['end_moves_m']) == (FLIGHTS - 1, 1, 5, 3.0)
        for rows in ({5: row(2e3)}, {5: row(5.0, within_reach='border')}, {5: {'error': 'mach'}}, {0: {'error': 'cd'}}, {0: row(0.0)}, {FLIGHTS: row(1.0)}):
            refuses(compare, before, write('bad', good | rows, 'b'))
        for more in ({'rustc': 'other'}, {'batch': 7}):
            refuses(compare, before, write('bad', good, 'b', **more))
        refuses(compare, before, write('bad', good, 'a'))
        Path(tmp, 'shares').mkdir()
        refuses(join, Path(tmp, 'shares'), Path(tmp, 'x'), 'a', {BATCH: FLIGHTS})
    print('ok')


def main(args):
    match args:
        case ['--check']:
            check()
        case ['join', directory, out, commit]:
            join(directory, out, commit, {BATCH: FLIGHTS})
        case ['compare', before, after, out]:
            found = compare(before, after)
            with open(out, 'x') as f:
                f.write(json.dumps(found, ensure_ascii=False, indent=1) + '\n')
        case _:
            raise SystemExit(__doc__)


if __name__ == '__main__':
    try:
        main(sys.argv[1:])
    except Refused as e:
        raise SystemExit(f'refused: {e}') from None
