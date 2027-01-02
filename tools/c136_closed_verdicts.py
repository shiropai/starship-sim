"""Verdicts of checks 4 to 8 of the closed loop (C136; docs/findings/C136_closed_loop_method.md, section 6), written before any flight.

    python3 tools/c136_closed_verdicts.py RAW.jsonl     prints the verdicts of the sets in the file
    python3 tools/c136_closed_verdicts.py --check       made-up rows

NOT VALIDATED: the checks say only that the guidance converges in this model. One flight with an error fails the check it belongs to. Development cases
were seen while the rules were made and are marked so.
"""
import json
import math
import sys
from collections import Counter

ENOUGH = 100                    # reachable cases below which check 5 says nothing
MOVED, SPEED = 0.1, 1e-3        # check 4: share of chi_f, relative
MANY_DEGREES = 5.0              # past 90 deg
PASSED, FAILED, TOO_FEW = '過', '沒過', '樣本不夠，不能判斷'
WRONG_REACH = '停：判法說到不了，固定傾角卻飛到了'
RADIUS = 6378137.0


def errors(rows):
    return sorted(n for n, r in rows.items() if 'error' in r)


def reachable(rows):
    return sorted(n for n, r in rows.items() if 'error' not in r and r['result']['within_reach'] == 'yes')


def over(rows, numbers):
    """Those that end chi_f or more from the target."""
    return [n for n in numbers if 'error' in rows[n] or not rows[n]['result']['distance_m'] < rows[n]['result']['allowed_m']]


def arrives(rows):
    """Checks 5 and 8."""
    wrong, reach = errors(rows), reachable(rows)
    missed = over(rows, reach)
    verdict = FAILED if wrong or missed else (PASSED if len(reach) >= ENOUGH else TOO_FEW)
    return {'verdict': verdict, 'reachable': len(reach), 'missed': missed, 'errors': wrong, 'reach': dict(Counter(r['result']['within_reach'] for r in rows.values() if 'error' not in r))}


def both_ways(rows):
    """Reachable and missed with the reversals in the prediction (new) and without (old), and the cases that only the old way can reach."""
    flown = {n: r for n, r in rows.items() if 'error' not in r}
    old = sorted(n for n, r in flown.items() if r['result']['within_reach_without_reversals'] == 'yes')
    new = reachable(rows)
    lost = {n: flown[n]['result']['steady_flights'] for n in old if n not in new}
    unproven = [n for n, s in lost.items() if s.get('one_arrives') is not False]
    return {'verdict': WRONG_REACH if unproven else PASSED, 'new': {'reachable': len(new), 'missed': len(over(rows, new))}, 'old': {'reachable': len(old), 'missed': len(over(rows, old))},
            'only_the_old_way': {n: {'distance_m': flown[n]['result']['distance_m'], 'allowed_m': flown[n]['result']['allowed_m'], **s} for n, s in lost.items()}, 'not_proven': unproven}


def worse(main, broken):
    """Checks 6 and 7: the broken guidance misses more often, on the cases the right one can reach."""
    assert main.keys() == broken.keys(), 'not the same cases'
    wrong, reach = errors(main) + errors(broken), reachable(main)
    counts = [len(over(rows, reach)) for rows in (main, broken)]
    return {'verdict': FAILED if wrong or not counts[1] > counts[0] else PASSED, 'missed_right_and_broken': counts, 'errors': wrong}


def same_end(coarse, fine):
    """Check 4."""
    wrong, moved = errors(coarse) + errors(fine), []
    assert fine and fine.keys() <= coarse.keys(), 'not the same cases'
    worst = [0.0, 0.0]
    for n in fine:
        if 'error' in coarse[n] or 'error' in fine[n]:
            continue
        a, b = coarse[n]['result'], fine[n]['result']
        apart = RADIUS * math.dist(*([x / math.hypot(*r['end_position_m']) for x in r['end_position_m']] for r in (a, b))) / a['allowed_m']
        speed = abs(b['flip']['speed_m_s'] / a['flip']['speed_m_s'] - 1)
        worst = [max(worst[0], apart), max(worst[1], speed)]
        if not (apart < MOVED and speed < SPEED):
            moved.append(n)
    return {'verdict': FAILED if wrong or moved else PASSED, 'moved': moved, 'largest_share_of_allowed': worst[0], 'largest_speed_change': worst[1], 'errors': wrong}


def verdicts(sets):
    out = {}
    for kind in ('development', 'check'):
        have = {name.split(': ', 1)[1]: rows for name, rows in sets.items() if name.startswith(kind + ': ')}
        found = {}
        if 'main' in have:
            found['reach, both ways'] = both_ways(have['main'])
            found['5 arrives'] = arrives(have['main'])
            for name, label in (('estimator off', '6 estimator off'), ('correction backwards', '6 correction backwards'), ('never reverse', '7 never reverse'), ('wrong way', '7 wrong way')):
                if name in have:
                    found[label] = worse(have['main'], have[name])
            if 'half step' in have:
                found['4 half step'] = same_end({n: have['main'][n] for n in have['half step']}, have['half step'])
        if 'everything known' in have:
            found['8 everything known'] = arrives(have['everything known'])
        # report only
        for name, rows in have.items():
            past = [r['along']['largest_angle_past_the_tables_deg'] for r in rows.values() if 'error' not in r]
            found.setdefault('report only', {})[name] = {'cases': len(rows), **{k: v for k, v in arrives(rows).items() if k != 'verdict'}, 'largest_past_90_deg': max(past, default=0.0), 'more_than_5_deg_past_90': sum(p > MANY_DEGREES for p in past)}
        if found:
            out[kind + (' (seen while the rules were made)' if kind == 'development' else '')] = found
    return out


def read(path):
    with open(path) as f:
        lines = [json.loads(x) for x in f]
    sets = {}
    for x in lines[1:]:
        rows = sets.setdefault(x['set'], {})
        assert x['number'] not in rows, 'a case twice'
        rows[x['number']] = x['rows']
    return lines[0], sets


def made_up(distance, reach='yes', speed=100.0, east=0.0, old='yes'):
    return {'result': {'within_reach_without_reversals': old, 'steady_flights': {'one_arrives': False}, 'distance_m': distance, 'allowed_m': 200.0, 'within_reach': reach, 'flip': {'speed_m_s': speed}, 'end_position_m': [RADIUS, east, 0.0]}, 'along': {'largest_angle_past_the_tables_deg': 0.0}}


def check():
    good = {n: made_up(50.0) for n in range(120)}
    one = {**good, 7: made_up(200.0)}
    bad = {**good, 3: {'error': 'x'}}
    unreachable = {**good, 7: made_up(9e4, 'no'), 8: made_up(9e4, 'border')}
    assert [arrives(r)['verdict'] for r in (good, one, bad, unreachable, dict(list(good.items())[:99]))] == [PASSED, FAILED, FAILED, PASSED, TOO_FEW]
    assert arrives(one)['missed'] == [7] and arrives({**good, 7: made_up(float('nan'))})['verdict'] == FAILED
    assert [worse(good, r)['verdict'] for r in (one, good, bad)] == [PASSED, FAILED, FAILED] and worse(one, one)['verdict'] == FAILED
    assert worse(unreachable, {**unreachable, 7: made_up(9e5, 'no')})['verdict'] == FAILED
    for row, verdict in ((made_up(50.0, east=19.0), PASSED), (made_up(50.0, east=21.0), FAILED), (made_up(50.0, speed=100.2), FAILED), ({'error': 'x'}, FAILED)):
        assert same_end(good, {5: row})['verdict'] == verdict
    b = both_ways(unreachable)
    assert (b['verdict'], b['new'], b['old'], list(b['only_the_old_way'])) == (PASSED, {'reachable': 118, 'missed': 0}, {'reachable': 120, 'missed': 2}, [7, 8])
    for proof in ({'one_arrives': True}, {'error': 'x'}):
        row = made_up(9e4, 'no')
        row['result']['steady_flights'] = proof
        assert both_ways({**good, 7: row})['verdict'] == WRONG_REACH
    print('made-up rows: ok')


if __name__ == '__main__':
    if sys.argv[1] == '--check':
        check()
    else:
        head, sets = read(sys.argv[1])
        print(json.dumps({'source': head, 'cases': {k: len(v) for k, v in sets.items()}, 'verdicts': verdicts(sets)}, indent=1, ensure_ascii=False))
