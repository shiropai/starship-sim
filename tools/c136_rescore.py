"""What the flights of batches 5 and 6 of C136 could have reached, scored again from the
stored distances (ruling 155, sections 1 and 4). The program that flew them took an end
more than half way around the Earth for one behind the start.

    python3 tools/c136_rescore.py extract BATCH5.jsonl OUT.json      the few numbers needed, for the repository
    python3 tools/c136_rescore.py counts FILE...                     prints JSON: old and new scores side by side
    python3 tools/c136_rescore.py write BATCH.jsonl OUT.jsonl        the batch with the new scores, for c136_new_verdicts.py
    python3 tools/c136_rescore.py to-fly BATCH.jsonl                 set and number of the flights to be flown again and of the controls, nothing else
    python3 tools/c136_rescore.py flown-again BATCH.jsonl DIRECTORY OUT.jsonl
                                                                     the batch with the flights of DIRECTORY (one file each) in their places
    python3 tools/c136_rescore.py --check                            made-up flights

Two things are changed and no others: a distance below zero gets once around the Earth,
and the two ends are put in order again. Target, distance and allowed distance stay.
First the old scores are made from the stored distances: where one is not the stored one,
or an end lies beyond 35,000 km, the tool stops (ruling 155, section 4 item 3).

With the trim the nearest and farthest of three flights were stored. Where an end had turned
negative the true ends lie outside of both; the flight without the trim is a single one and
comes back whole, so the nearer and the farther of the two are taken (review 2027-01-02-d,
section 2). Whatever the target then still lies before is listed.

Flown again (the same review, sections 3 and 4), with only the judging after the flight
changed: the flights that stopped without a value of cp_max, and those whose score with the
attitude errors is not the score without them. From every list with such a flight one
control goes along. A flight that had a result has to be the stored one bit for bit, but
for the five numbers of that judging (JUDGING). A flight that did not finish stands in the
head of a batch (`c136_shards.py gather`); it counts as an error with its words (rulings 152
and 153).
"""
import copy
import json
import math
import sys
import tempfile
from collections import Counter
from pathlib import Path

from c136_closed_verdicts import over, same_end
from c136_new_verdicts import DENSITIES, OLD_WAY, SEEN, SEEN_MORE, density
from c136_shards import LABEL, opened, refuses, seal

AROUND, FARTHEST = 2.0 * math.pi * 6_378_137.0, 35e6
SAME = 1e-3
NO_VALUE, UNFINISHED, CONTROLS, MOST_AGAIN = 'NonFiniteResult("cp_max")', 'not finished', 3, 150
WITH, WITHOUT = ('reach_m', 'within_reach'), ('reach_without_reversals_m', 'within_reach_without_reversals')
FLOWN, PLAIN = 'reach_flown_m', 'reach_flown_without_trim_m'
JUDGING = (FLOWN, PLAIN, 'gap_flown_m', 'within_reach_flown', 'steady_flights_flown')
NO_TRIM = 'new: without the trim'
GENERATOR = 'tools/c136_rescore.py'
GROUPS = {
    'table': ('new: table', 'new: more of the product'),
    'opposite': ('new: opposite', 'new: more opposite of the product'),
    'changing': ('new: changes with Mach', 'new: changes with the angle'),
}
SINGLE = ('new: table', 'new: opposite', 'new: changes with Mach', 'new: changes with the angle')


class Stop(Exception):
    pass


def need(good, why):
    if not good:
        raise Stop(why)


def read(path):
    """The head and the flights [{set, number, rows}], of a joined batch or of an extract."""
    text = open(path).read()
    if text.startswith('{\n'):
        whole = json.loads(text)
        return whole['batch'], whole['flights']
    lines = [json.loads(x) for x in text.splitlines()]
    return lines[0], lines[1:] + not_finished(lines[0], lines[1:])


def not_finished(head, flights):
    """The flights the head lists as unfinished, as errors. A number is the same Ship and programme in every list."""
    case = {f['number']: f['rows']['case']['alpha_belly_deg'] for f in flights}
    left = head.get('unfinished', [])
    need(all(x['number'] in case for x in left), 'an unfinished flight whose programme no other list has')
    return [{'set': x['set'], 'number': x['number'], 'rows': {'case': {'alpha_belly_deg': case[x['number']]}, 'error': f"{UNFINISHED}: {x.get('why') or x.get('review')}"}} for x in left]


def gap(ends, target):
    return max(ends[0] - target, target - ends[1], 0.0)


def label(gaps):
    return {2: 'yes', 1: 'border', 0: 'no'}[sum(g == 0.0 for g in gaps)]


def results(flights):
    return [(f, f['rows']['result']) for f in flights if 'result' in f['rows']]


def target_of(flights):
    """The one distance of the target that explains every stored gap [m]."""
    either = [(ends[0] - g, ends[1] + g) for _, r in results(flights)
              for ends, g in ((r['reach_m']['guidance'], r['gap_m']['guidance']), (r['reach_m']['truth'], r['gap_m']['truth']), (r[FLOWN], r['gap_flown_m'])) if g > 0.0]
    need(either, 'no gap to find the target from')
    target = Counter(round(x, 3) for pair in either for x in pair).most_common(1)[0][0]
    need(all(min(abs(x - target) for x in pair) < SAME for pair in either), 'more than one target')
    return target


def scores(r, target):
    """The three labels from the distances in `r`."""
    of = lambda key: [gap(r[key][who], target) for who in ('guidance', 'truth')]
    return {WITH[1]: label(of(WITH[0])), WITHOUT[1]: label(of(WITHOUT[0])), 'within_reach_flown': label([of(WITH[0])[0], gap(r[FLOWN], target)])}


def ahead(ends):
    out = sorted(x + AROUND if x < 0.0 else x for x in ends)
    need(out[1] <= FARTHEST, f'an end at {out[1] / 1e3:.0f} km')
    return out


def again(r, target):
    """The result `r` with the two changes, every other number as it was."""
    old = scores(r, target)
    need(all(r[k] == v for k, v in old.items()), f'the old scores are not the stored ones: {old}')
    new = copy.deepcopy(r)
    for key in (WITH[0], WITHOUT[0]):
        new[key] = {who: ahead(ends) for who, ends in r[key].items()}
    new[PLAIN] = ahead(r[PLAIN])
    three = ahead(r[FLOWN])
    new[FLOWN] = [min(three[0], new[PLAIN][0]), max(three[1], new[PLAIN][1])]
    new['gap_m'] = {who: gap(new[WITH[0]][who], target) for who in r['gap_m']}
    new['gap_flown_m'] = gap(new[FLOWN], target)
    return {**new, **scores(new, target)}


def rescored(flights):
    target = target_of(flights)
    out = []
    for f in flights:
        try:
            out.append({**f, 'rows': {**f['rows'], 'result': again(f['rows']['result'], target)}} if 'result' in f['rows'] else f)
        except Stop as e:
            raise Stop(f"{f['set']} {f['number']}: {e}") from None
    return out


def sets(flights):
    out = {}
    for f in flights:
        rows = out.setdefault(f['set'], {})
        need(f['number'] not in rows, 'a flight twice')
        rows[f['number']] = f['rows']
    return out


LABELS = ('within_reach_flown', WITH[1], WITHOUT[1])


def count(rows):
    """Of one list: errors by their words, every label of the three scores, reachable and missed."""
    good, errors = {n: r for n, r in rows.items() if 'result' in r}, {}
    for n, r in sorted(rows.items()):
        if n not in good:
            errors.setdefault(r['error'], []).append(n)
    of = lambda key: dict(sorted(Counter(r['result'][key] for r in good.values()).items()))
    reach = sorted(n for n, r in good.items() if r['result']['within_reach_flown'] == 'yes')
    return {'flights': len(rows), 'errors': errors, 'labels': {key: of(key) for key in LABELS}, 'reachable': len(reach), 'missed': over(good, reach)}


def differs(rows):
    """With a score that the attitude errors change; `rows` already scored again."""
    return sorted(n for n, r in rows.items() if 'result' in r and r['result']['within_reach_flown'] != r['result'][WITH[1]])


def before_the_nearer_end(old, new, target):
    """Turned negative, and the target nearer than the nearer end that is left: with the trim it may have been within reach."""
    return sorted(n for n, r in old.items() if 'result' in r and r['result'][FLOWN][0] < 0.0 and target < new[n]['result'][FLOWN][0])


def both(old, new):
    a, b = count(old), count(new)
    return {'flights': a['flights'], 'errors': a['errors'], 'with_and_without_attitude_errors_apart': differs(new), 'reachable': {'old': a['reachable'], 'new': b['reachable']}, 'missed': {'old': len(a['missed']), 'new': len(b['missed'])},
            'labels': {key: {'old': a['labels'][key], 'new': b['labels'][key]} for key in LABELS}, 'missed_only_by_the_new_score': sorted(set(b['missed']) - set(a['missed'])), 'missed_numbers': b['missed']}


def belly(rows, deg):
    return {n: r for n, r in rows.items() if r['case']['alpha_belly_deg'] == deg}


def counts(flights):
    """Old and new side by side: every list by its belly angle, the judged groups of batch 5
    and the densities of batch 6."""
    again = rescored(flights)
    old, new = sets(flights), sets(again)
    angles = lambda rows: sorted({r['case']['alpha_belly_deg'] for r in rows.values()})
    target = target_of(flights)
    out = {'target_m': target, 'nearer_end_with_the_trim_not_known': {name: found for name in old if name != NO_TRIM and (found := before_the_nearer_end(old[name], new[name], target))},
           'lists': {name: {f'{deg:g}': both(belly(old[name], deg), belly(new[name], deg)) for deg in angles(old[name])} for name in old}}
    if all(name in old for names in GROUPS.values() for name in names):
        out['batch_5'] = batch_5(old, new)
    if all(name + way in old for name in DENSITIES for way in ('', OLD_WAY)):
        out['another_density'] = {which: density(rows) for which, rows in (('old', old), ('new', new))}
    return out


def batch_5(old, new):
    joined = lambda where, deg, names, left=frozenset(): {(name, n): r for name in names for n, r in belly(where[name], deg).items() if n not in left}
    group = lambda deg, names, left=frozenset(): both(joined(old, deg, names, left), joined(new, deg, names, left))
    every = [name for names in GROUPS.values() for name in names]
    distances = sorted(r['result']['distance_m'] for r in joined(new, 62.5, every).values() if 'result' in r and r['result']['within_reach_flown'] == 'yes')
    return {
        'belly_62.5_deg': {**{g: group(62.5, names) for g, names in GROUPS.items()}, 'all': group(62.5, every)},
        'table_without_the_flown_before': group(62.5, GROUPS['table'], SEEN | SEEN_MORE),
        'belly_90_deg_not_judged': group(90.0, every),
        'distances_of_the_reachable_m': {'median': middle(distances, 0.5), 'nine_of_ten_within': middle(distances, 0.9), 'largest': distances[-1]},
        'half_step_moved': {name: len(same_end(belly(old[name], 62.5), belly(old[f'{name}, half step'], 62.5))['moved']) for name in SINGLE},
    }


def place(f):
    return f['set'], f['number']


def to_fly(flights):
    """The flights to be flown again and their controls, each as (set, number), in the order of the batch."""
    scored = sets(rescored(flights))
    apart = {(name, n) for name, rows in scored.items() for n in differs(rows)}
    again = [place(f) for f in flights if f['rows'].get('error') == NO_VALUE or place(f) in apart]
    whole = [place(f) for f in flights if 'result' in f['rows'] and place(f) not in set(again)]
    controls = [min(k for k in whole if k[0] == name) for name in dict.fromkeys(name for name, _ in again) if any(k[0] == name for k in whole)]
    more = [k for k in whole if k not in controls]
    return again, controls + more[:max(0, CONTROLS - len(controls))] if again else []


def flight_alone(rows):
    """What the flight left, without the judging that was changed."""
    return {**rows, 'result': {k: v for k, v in rows['result'].items() if k not in JUDGING}}


def flown_again(flights, new):
    """The batch with the flights of `to_fly` in their places, and what the head says of it."""
    again, controls = to_fly(flights)
    found = {place(f): f for f in new}
    need(len(found) == len(new) and found.keys() == {*again, *controls}, f'{len(new)} flights, {len(again)} and {len(controls)} controls were asked for')
    stored = {place(f): f for f in flights}
    for k in [*again, *controls]:
        a, b = stored[k]['rows'], found[k]['rows']
        # an error where there was a result is an error from now on, but not for a control
        if 'result' in a and ('result' in b or k in controls):
            need('result' in b and flight_alone(a) == flight_alone(b), f'{k} is not the stored flight')
    swapped = [found[k] if k in set(again) else f for k, f in stored.items()]
    return swapped, {'replaced': again, 'controls': controls}


def one_by_one(directory):
    """Sealed files (`c136_shards.py seal`) with one flight each, all of one program: its head and the flights."""
    files = [(head, [json.loads(x) for x in lines]) for head, lines in (opened(p) for p in sorted(Path(directory).glob('*.jsonl')))]
    need(files and all(len(flights) == 1 for _, flights in files), 'no files, or a file without its one flight')
    common = [{k: v for k, v in head.items() if k not in ('share', 'flights')} for head, _ in files]
    need(all(head == common[0] for head in common), 'files of different programs')
    return common[0], [flights[0] for _, flights in files]


def middle(values, share):
    at = share * (len(values) - 1)
    k = min(int(at), len(values) - 2)
    return values[k] + (at - k) * (values[k + 1] - values[k])


KEPT = ('distance_m', 'allowed_m', 'end_position_m', 'gap_m', 'gap_flown_m', WITH[0], WITH[1], WITHOUT[0], WITHOUT[1], FLOWN, PLAIN, 'within_reach_flown')


def extract(head, flights):
    def few(rows):
        case = {'alpha_belly_deg': rows['case']['alpha_belly_deg']}
        if 'result' not in rows:
            return {'case': case, 'error': rows['error']}
        r = rows['result']
        return {'case': case, 'result': {**{k: r[k] for k in KEPT}, 'flip': {'speed_m_s': r['flip']['speed_m_s']}}}
    return {'what': 'C136 batch 5: what every flight could have reached, as stored by the program that flew it (ruling 155)',
            'provenance': {'kind': 'generated', 'generator': GENERATOR}, 'batch': head,
            'flights': [{'set': f['set'], 'number': f['number'], 'rows': few(f['rows'])} for f in flights]}


def made(near, far, distance=50.0, stored=None, target=7.4e6):
    """A flight as the old program stored it; `far` beyond half the Earth turned negative."""
    wrap = lambda x: x - AROUND if x > 0.5 * AROUND else x
    ends = sorted((wrap(near), wrap(far)))
    r = {'distance_m': distance, 'allowed_m': 200.0, 'end_position_m': [distance, 0.0, 0.0], 'reach_m': {'guidance': [5e6, 9e6], 'truth': ends}, WITHOUT[0]: {'guidance': [5e6, 9e6], 'truth': ends}, FLOWN: ends, PLAIN: ends}
    r |= stored or {}
    r |= {'gap_m': {who: gap(e, target) for who, e in r['reach_m'].items()}, 'gap_flown_m': gap(r[FLOWN], target)}
    return {'case': {'alpha_belly_deg': 62.5}, 'result': {**r, **scores(r, target), **(stored or {})}}


def check():
    flights = [{'set': 's', 'number': n, 'rows': rows} for n, rows in enumerate([
        made(6.1e6, 23.1e6), made(6.1e6, 23.1e6, 300.0), made(6.1e6, 19.0e6), made(3.0e6, 7.0e6), made(7.9e6, 23.1e6), {'case': {'alpha_belly_deg': 62.5}, 'error': 'x'}])]
    got = counts(flights)
    one = got['lists']['s']['62.5']
    # the fifth was called reachable and is not: its nearer end is beyond the target
    assert got['target_m'] == 7.4e6 and one['labels']['within_reach_flown'] == {'old': {'border': 3, 'yes': 2}, 'new': {'border': 2, 'yes': 3}}, one
    assert one['reachable'] == {'old': 2, 'new': 3} and one['missed_only_by_the_new_score'] == [1] and one['errors'] == {'x': [5]}
    changed = rescored(flights)
    assert max(abs(a - b) for a, b in zip(changed[0]['rows']['result'][FLOWN], [6.1e6, 23.1e6])) < 1e-6
    assert changed[2] == flights[2] and changed[5] is flights[5] and flights[0]['rows']['result'][FLOWN][0] < 0.0
    for bad in (made(6.1e6, 36.0e6), made(6.1e6, 23.1e6, stored={'within_reach_flown': 'yes'})):
        try:
            rescored([*flights, {'set': 's', 'number': 9, 'rows': bad}])
        except Stop:
            continue
        raise AssertionError('not stopped')
    # the nearer end of the guidance alone, and the score without the reversals, go the same way
    assert all(one['labels'][key] == one['labels']['within_reach_flown'] for key in LABELS)
    head = {'unfinished': [{'set': 't', 'number': 3, 'why': 'time limit'}]}
    assert not_finished(head, flights) == [{'set': 't', 'number': 3, 'rows': {'case': {'alpha_belly_deg': 62.5}, 'error': 'not finished: time limit'}}]
    assert abs(AROUND - 40_075_017.0) < 1.0
    # three trims: some farther ends beyond half the Earth and some not, or all of them; the single flight gives the ends back
    wrap = lambda *ends: sorted(x - AROUND if x > 0.5 * AROUND else x for x in ends)
    for near, far in (((6.1e6, 6.098e6, 6.102e6), (20.5e6, 19.9e6, 20.4e6)), ((6.1e6, 6.098e6, 6.102e6), (23.1e6, 23.09e6, 23.11e6))):
        trims = [wrap(a, b) for a, b in zip(near, far)]
        r = made(near[0], far[0], stored={FLOWN: [min(t[0] for t in trims), max(t[1] for t in trims)]})
        ends = rescored([*flights, {'set': 's', 'number': 9, 'rows': r}])[-1]['rows']['result'][FLOWN]
        assert abs(ends[0] - near[0]) < 1e-6 and ends[1] >= far[0] - 1e-6, ends
    assert got['nearer_end_with_the_trim_not_known'] == {'s': [4]}
    other = [{**f, 'set': 't', 'rows': copy.deepcopy(f['rows'])} for f in flights]
    lost = [{**f, 'rows': {'case': f['rows']['case'], 'error': NO_VALUE}} if f['number'] == 1 else f for f in flights]
    apart = made(6.1e6, 23.1e6, stored={FLOWN: [6.1e6, 6.9e6], PLAIN: [6.1e6, 6.9e6]})
    batch = [*lost, *other, {'set': 't', 'number': 6, 'rows': apart}]
    again, controls = to_fly(batch)
    assert (again, controls) == ([('s', 1), ('t', 6)], [('s', 0), ('t', 0), ('s', 2)])
    better = {**apart, 'result': {**apart['result'], **{k: flights[0]['rows']['result'][k] for k in JUDGING if k in flights[0]['rows']['result']}}}
    new = [flights[1], {'set': 't', 'number': 6, 'rows': better}, flights[0], other[0], flights[2]]
    whole, says = flown_again(batch, new)
    assert whole[1] is flights[1] and whole[-1]['rows'] is better and whole[0] is batch[0] and says == {'replaced': again, 'controls': controls}
    assert count(sets(rescored(whole))['t'])['reachable'] == count(sets(rescored(batch))['t'])['reachable'] + 1
    failed = flown_again(batch, [new[0], {**new[1], 'rows': {'case': better['case'], 'error': 'y'}}, *new[2:]])[0]
    assert failed[-1]['rows']['error'] == 'y'
    moved = lambda f: {**f, 'rows': {**f['rows'], 'result': {**f['rows']['result'], 'distance_m': 50.000001}}}
    for bad in (new[:4], [*new, new[0]], [*new[:4], flights[3]], [new[0], moved(new[1]), *new[2:]], [*new[:2], moved(new[2]), *new[3:]], [*new[:2], {**new[2], 'rows': lost[1]['rows']}, *new[3:]]):
        try:
            flown_again(batch, bad)
        except Stop:
            continue
        raise AssertionError('not stopped')
    assert to_fly(flights[:4]) == ([], [])
    check_files(new)
    print('ok')


def check_files(new):
    """Sealed files as GitHub leaves them are read, and one that was changed afterwards is not."""
    with tempfile.TemporaryDirectory() as tmp:
        for i, f in enumerate(new):
            raw = Path(tmp, f'{i}.raw')
            head = {'commit': 'c', 'label': LABEL, 'batch': 6, 'share': i, 'flights': 1}
            raw.write_text(json.dumps(head) + '\n' + json.dumps(f) + '\n')
            seal(raw, Path(tmp, f'{i}.jsonl'), 'c')
        assert one_by_one(tmp) == ({'commit': 'c', 'label': LABEL, 'batch': 6}, new)
        bent = Path(tmp, '0.jsonl')
        bent.write_text(bent.read_text().replace('"share": 0', '"share": 1'))
        refuses(one_by_one, tmp)


def save(path, head, flights):
    lines = [{**{k: v for k, v in head.items() if k != 'unfinished'}, 'made_by': GENERATOR}, *flights]
    with open(path, 'x') as f:
        f.write(''.join(json.dumps(x, sort_keys=True) + '\n' for x in lines))


def main(args):
    match args:
        case ['--check']:
            check()
        case ['extract', batch, out]:
            whole = extract(*read(batch))
            lines = ',\n'.join('  ' + json.dumps(f, separators=(',', ':')) for f in whole.pop('flights'))
            open(out, 'w').write(json.dumps(whole, indent=1)[:-2] + ',\n "flights": [\n' + lines + '\n ]\n}\n')
        case ['counts', *files] if files:
            print(json.dumps({f: counts(read(f)[1]) for f in files}, indent=1))
        case ['to-fly', batch]:
            again, controls = to_fly(read(batch)[1])
            need(len(again) <= MOST_AGAIN, f'{len(again)} flights to be flown again, more than {MOST_AGAIN}: ask the supervisor')
            print(json.dumps({'again': again, 'controls': controls}))
        case ['write', batch, out]:
            head, flights = read(batch)
            save(out, head, rescored(flights))
        case ['flown-again', batch, directory, out]:
            (head, flights), (other, new) = read(batch), one_by_one(directory)
            need(all(head[k] == other[k] for k in ('batch', 'inertia_sha256', 'check_cases_sha256', 'rustc')), 'another batch, other tables or another compiler')
            whole, says = flown_again(flights, new)
            save(out, {**head, 'flown_again': {'commit': other['commit'], **says}}, whole)
        case _:
            raise SystemExit(__doc__)


if __name__ == '__main__':
    try:
        main(sys.argv[1:])
    except Stop as e:
        raise SystemExit(f'stopped: {e}') from None
