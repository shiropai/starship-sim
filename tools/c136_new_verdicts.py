"""Verdicts of batch 5 of C136 (ruling 127, sections 2, 5 and 6) and the counts of batch 6.

    python3 tools/c136_new_verdicts.py BATCH5.jsonl [BATCH6.jsonl]     prints JSON
    python3 tools/c136_new_verdicts.py --check                         made-up flights

The table and the opposite truths are judged each on its own. Every line holds only where GNSS is received below 81 km.
"""
import json
import sys

from c136_closed_verdicts import ENOUGH, FAILED, PASSED, TOO_FEW, WRONG_REACH, errors, made_up, over, read, same_end

PREMISE = '收得到 GNSS 的前提下（高度 81 公里以下）'
JUDGED = ('new: table', 'new: opposite')
# of the table, flown before with everything known (rulings 119 to 121): the counts without them stand beside the verdict (ruling 129, section 4)
SEEN = {5, 60, 159, 412, 467, 566, 819, 874, 973, 1226, 1281, 1380, 1633, 1688, 1787}


def within(rows, field):
    return sorted(n for n, r in rows.items() if 'error' not in r and r['result'][field] == 'yes')


def arrives(rows):
    """Reachable by the new way of judging and arrived; the old counts beside it. A case that only the old way can reach
    needs every fixed bank to end outside, or the way of judging is wrong."""
    new, old, wrong = within(rows, 'within_reach_flown'), within(rows, 'within_reach'), errors(rows)
    lost = {n: rows[n]['result'].get('steady_flights_flown', {}) for n in old if n not in new}
    unproven = [n for n, s in lost.items() if s.get('one_arrives') is not False]
    missed = over(rows, new)
    verdict = WRONG_REACH if unproven else FAILED if wrong or missed else PASSED if len(new) >= ENOUGH else TOO_FEW
    return {'verdict': verdict, 'premise': PREMISE, 'new': {'reachable': len(new), 'missed': len(missed)}, 'old': {'reachable': len(old), 'missed': len(over(rows, old))},
            'missed': missed, 'errors': wrong, 'only_the_old_way': lost, 'not_proven': unproven}


def verdicts(sets, reported):
    out = {}
    for name in JUDGED:
        out[name] = {'arrives': arrives(sets[name]), '4 half step': same_end(sets[name], sets[f'{name}, half step'])}
    unseen = arrives({n: r for n, r in sets['new: table'].items() if n not in SEEN})
    out['new: table']['without the 15 flown before'] = {k: unseen[k] for k in ('new', 'old', 'missed', 'errors')}
    out['both'] = PASSED if all(part['verdict'] == PASSED for name in JUDGED for part in (out[name]['arrives'], out[name]['4 half step'])) else 'not passed'
    out['report only'] = {name: {k: v for k, v in arrives(rows).items() if k not in ('verdict', 'premise')} for name, rows in reported.items()}
    return out


def flight(distance, flown='yes', old='yes', **more):
    r = made_up(distance)
    r['result'].update(within_reach=old, within_reach_flown=flown, **more)
    return r


def check():
    many = {n: flight(50.0) for n in range(ENOUGH)}
    assert arrives(many)['verdict'] == PASSED
    assert arrives({n: many[n] for n in range(ENOUGH - 1)})['verdict'] == TOO_FEW
    far = made_up(50.0)['result']['allowed_m'] * 2
    assert arrives({**many, 200: flight(far)})['verdict'] == FAILED and arrives({**many, 200: {'error': 'x'}})['verdict'] == FAILED
    # not reachable any more: only with proof
    assert arrives({**many, 200: flight(far, flown='no', steady_flights_flown={'one_arrives': False})})['verdict'] == PASSED
    for steady in ({'one_arrives': True}, {}):
        assert arrives({**many, 200: flight(far, flown='no', steady_flights_flown=steady)})['verdict'] == WRONG_REACH
    few = {**many, 200: {'error': 'x'}}
    out = verdicts({k: many for name in JUDGED for k in (name, f'{name}, half step')}, {'new: no outage': many})
    assert out['both'] == PASSED and out['new: table']['without the 15 flown before']['new']['reachable'] == ENOUGH - sum(n < ENOUGH for n in SEEN)
    assert verdicts({k: few if k == 'new: opposite' else many for name in JUDGED for k in (name, f'{name}, half step')}, {})['both'] != PASSED
    assert out['new: table']['4 half step']['verdict'] == PASSED and out['report only']['new: no outage']['new'] == {'reachable': ENOUGH, 'missed': 0}
    print('ok')


def main():
    if sys.argv[1:] == ['--check']:
        return check()
    (head, sets), reported = read(sys.argv[1]), {}
    if len(sys.argv) > 2:
        other, reported = read(sys.argv[2])
        if other['commit'] != head['commit']:
            raise SystemExit('refused: batches of different programs')
    print(json.dumps({'commit': head['commit'], **verdicts(sets, reported)}, ensure_ascii=False, indent=1))


if __name__ == '__main__':
    main()
