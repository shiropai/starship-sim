"""Verdicts of batch 5 of C136 (ruling 127, sections 2, 5 and 6) and the counts of batch 6.

    python3 tools/c136_new_verdicts.py BATCH5.jsonl [BATCH6.jsonl]     prints JSON
    python3 tools/c136_new_verdicts.py --check                         made-up flights

The table and the opposite truths, each with more flights of the product, are judged each on its own, and on the five
programmes of the product only (ruling 134, sections 5 and 7); the other five stand beside them with their sentence. Every line holds only where GNSS is received below 81 km.
"""
import json
import sys

from c136_closed_verdicts import ENOUGH, FAILED, PASSED, TOO_FEW, WRONG_REACH, errors, made_up, over, read, same_end

PREMISE = '收得到 GNSS 的前提下（高度 81 公里以下）'
JUDGED = ('new: table', 'new: opposite')
# of the table, flown before with everything known (rulings 119 to 121): the counts without them stand beside the verdict (ruling 129, section 4)
SEEN = {5, 60, 159, 412, 467, 566, 819, 874, 973, 1226, 1281, 1380, 1633, 1688, 1787}
MORE = {'new: table': 'new: more of the product', 'new: opposite': 'new: more opposite of the product'}
OTHERS = 'not judged: belly at 90 deg'
SEEN_MORE = {85, 393, 492, 745, 800, 1152, 1713}
NOT_GUARANTEED = ('腹飛 90° 的五種程序：以現有的下段係數範圍，**不能保證到得了**。換角時還不知道 90° 的係數，而係數在兩端時，落點範圍彼此錯開（馬赫 5 換角 4.7 到 8.1 km，馬赫 1.2 換角 1.4 到 4.2 km），沒有共同的地方。'
                  '留餘地和 ±3° 調攻角都補不回來。這是係數知道得不夠準，不是證明星艦做不到，也不是證明導引寫對了。')
NOT_SHOWN = '配平未證明：判定用的導引會調攻角（最多 ±3°，太空梭的數字，類比），「到得了」也算進這個能力。沒有資料證明襟翼能把攻角維持在那裡（裁定 135 第 3 節）。'
DISCLOSED = '只用腹飛 62.5° 的五種判定，是 Nicholas 在這一批起飛之前決定的（2026-12-31，裁定 134 第 7 節）。當時已經看過第一批，移出的程序裡 99、198 號沒過。'


def of_the_product(row):
    c = row['case']
    return c['alpha_belly_deg'] < 90


def split(rows):
    return tuple({n: r for n, r in rows.items() if of_the_product(r) is kind} for kind in (True, False))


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
        product, others = split(sets[name])
        more = sets[MORE[name]]
        if set(product) & set(more) or split(more)[1]:
            raise SystemExit('refused: a flight twice, or not of the product')
        out[name] = {'arrives': arrives({**product, **more}), '4 half step': same_end(sets[name], sets[f'{name}, half step']),
                     OTHERS: {**{k: v for k, v in arrives(others).items() if k not in ('verdict', 'premise')}, 'sentence': NOT_GUARANTEED}}
    unseen = arrives({n: r for n, r in split({**sets['new: table'], **sets[MORE['new: table']]})[0].items() if n not in SEEN | SEEN_MORE})
    out['disclosed'], out['not shown'] = DISCLOSED, NOT_SHOWN
    out['new: table']['without the flown before'] = {k: unseen[k] for k in ('new', 'old', 'missed', 'errors')}
    out['both'] = PASSED if all(part['verdict'] == PASSED for name in JUDGED for part in (out[name]['arrives'], out[name]['4 half step'])) else 'not passed'
    out['report only'] = {name: {k: v for k, v in arrives(rows).items() if k not in ('verdict', 'premise')} for name, rows in reported.items()}
    return out


def flight(distance, flown='yes', old='yes', belly=62.5, **more):
    r = {**made_up(distance), 'case': {'alpha_belly_deg': belly, 'belly_below_mach': 5.0}}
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
    def sets(change=lambda name, rows: rows):
        both = {k: change(k, many) for name in JUDGED for k in (name, f'{name}, half step')}
        return {**both, **{more: {n + 1_000: r for n, r in many.items()} for more in MORE.values()}}

    few = {**many, 200: {'error': 'x', 'case': many[0]['case']}}
    out = verdicts(sets(), {'new: no outage': many})
    # a miss of the others is listed and does not decide; one of the product does, also among those added
    late = verdicts(sets(lambda k, rows: {**rows, 200: flight(far, belly=90.0)}), {})
    assert late['both'] == PASSED and late['new: table'][OTHERS]['missed'] == [200] and '不能保證到得了' in late['new: table'][OTHERS]['sentence']
    assert verdicts(sets(lambda k, rows: {**rows, 200: flight(far)}), {})['both'] != PASSED
    assert all(verdicts({**sets(), more: {1_000: flight(far)}}, {})['both'] != PASSED for more in MORE.values())
    assert '配平未證明' in out['not shown']
    assert out['both'] == PASSED and out['new: table']['without the flown before']['new']['reachable'] == 2 * ENOUGH - sum(n < ENOUGH for n in SEEN | SEEN_MORE) - sum(0 <= n - 1_000 < ENOUGH for n in SEEN | SEEN_MORE)
    assert verdicts(sets(lambda k, rows: few if k == 'new: opposite' else rows), {})['both'] != PASSED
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
