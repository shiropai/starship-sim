"""Summary of groups B and C of the booster's return (C135 part 1, sections 13 and 14 of docs/findings/C135_booster_return_method.md).

    python3 tools/c135_groups_bc_summary.py B.jsonl C.jsonl data/reports/c135_groups_bc.json      (or - for a group that is not there yet)

NOT VALIDATED, report only. Ends of the cases that were flown, not a probability; the attitude is given. Written before the results of group C existed.
"""
import hashlib
import json
import sys
from collections import Counter
from itertools import product
from pathlib import Path

LABEL = '模擬值，未驗證，只報告；姿態與升力方向是給定的，沒有說撐得住；V3 質量配 V2 的引擎程序【類比】'
ANGLES = ('10', '19')
WAYS = ('往發射場', '離開發射場', '左', '右')
AGAIN = ('counted', 'inner fin ends', 'C8 measured, Mach 1.5 to 2.86', 'wake one way', 'wake the other way')
JETS = ('as without jets', 'no force', 'force turned round')
SET = 128           # falls of one set: 2 angles x 4 ways x 16 pairs of ends
PER_WAY = 16
NONE = 'the solver found no start of the landing burn'
BAND = ('pitch_windward', 'pitch_leeward', 'body_alone', 'to_the_side', 'thrust')
MEANS = 'moments in MN m, positive makes the angle smaller; to_the_side is a size; thrust is listed apart: its extremes need not come at the same moment'


def spread(values):
    values = [v for v in values if v is not None]
    return [min(values), max(values)] if values else None


def flights(path):
    """[(label of the source, jets, set, angle, way, row)] and the first line."""
    lines = [json.loads(x) for x in open(path)]
    out = []
    for line in sorted(lines[1:], key=lambda x: x['job']):
        assert line['burn_is_that_of_group_a'] and 'flights' in line['rows'], line['job']
        rows = line['rows']['flights']
        sets = 3 if lines[0]['group'] == 'B' else 5
        assert len(rows) == sets * SET * (1 if lines[0]['group'] == 'B' else len(JETS))
        for i, r in enumerate(rows):
            jets, rest = divmod(i, sets * SET)
            again, rest = divmod(rest, SET)
            angle, rest = divmod(rest, SET // 2)
            out.append((line['rows']['source'], jets, again, angle, rest // PER_WAY, r))
    return lines[0], out


def bands(rows, key):
    out = {}
    for r in rows:
        for b in r.get(key, []):
            o = out.setdefault(str(b[0]), {'q_pa': [], 'share_of_q_dt': [], **{k: [] for k in BAND}, 'lever_m': []})
            o['q_pa'].append(b[1])
            o['share_of_q_dt'].append(round(b[2], 2))
            for name, value in zip(BAND, [*b[3], b[4], [b[5]], b[7] if len(b) > 7 else []]):
                o[name] += value
            o['lever_m'] += [x for roll in b[6] for x in roll]
    return {k: {n: spread(v) for n, v in o.items() if v} for k, o in sorted(out.items(), key=lambda x: float(x[0]))}


def moved(rows):
    pairs = [r['moved_m'] for r in rows if isinstance(r.get('moved_m'), list)]
    return {'out_m': spread([p[0] for p in pairs]), 'right_m': spread([p[1] for p in pairs])}


def against(rows, again):
    """Largest change of the displacement against the counted flight with the same ends."""
    base = [r for *_, a, _, _, r in rows if a == 0]
    other = [r for *_, a, _, _, r in rows if a == again]
    both = [(a, b) for a, b in zip(base, other) if isinstance(a.get('moved_m'), list) and isinstance(b.get('moved_m'), list)]
    change = [((a['moved_m'][0] - b['moved_m'][0])**2 + (a['moved_m'][1] - b['moved_m'][1])**2)**0.5 for a, b in both]
    out = {'most_moved_m': max(change, default=None), 'pairs': len(both)}
    if any('solved' in r or 'none' in r for r in base):
        out['other_verdict'] = sum(verdict(a) != verdict(b) for a, b in zip(base, other))
    return out


def group_b(rows):
    main = [x for x in rows if x[2] == 0]
    of = lambda angle, way=None: [r for _, _, _, a, w, r in main if a == angle and way in (None, w)]
    return {'flights_counted': len(main), 'cases_with_two_rolls': 2 * len(main), 'errors': sum('error' in r for *_, r in rows),
            'moved': {f'{ANGLES[a]} deg, {WAYS[w]}': moved(of(a, w)) for a, w in product(range(2), range(4))},
            'by_angle': {ANGLES[a]: {'speed_mps': spread([r['speed_mps'][0] for r in of(a)]), 'speed_at_0_deg_mps': spread([r['speed_mps'][1] for r in of(a)]), 'seconds': spread([r['seconds'] for r in of(a)]),
                                     'felt_mps2': spread([r['felt_mps2'] for r in of(a)]), 'bands': bands(of(a), 'bands')} for a in range(2)},
            'compared': {AGAIN[k]: against(rows, k) for k in (1, 2)}}


def verdict(r):
    if 'error' in r:
        return 'error'
    if 'none' in r:
        return 'no start found' if r['none'].get('none') == NONE else str(r['none'].get('none'))
    return 'solved' if r['solved'] else 'solved, but: ' + '; '.join(r['reasons'])


def group_c(rows, most_q):
    main = [x for x in rows if x[2] == 0]
    out = {'flights_counted': len(main), 'cases_with_two_rolls': 2 * len(main), 'errors': sum('error' in r for *_, r in rows), 'most_q_of_the_ascent_pa': most_q, 'parts': {}}
    for variant, jets, angle in product(('Main', 'PropellantLeft'), range(3), range(2)):
        here = [(w, r) for s, j, _, a, w, r in main if (s['variant'], j, a) == (variant, jets, angle)]
        lit = [r for _, r in here if 'solved' in r]
        good = [r for r in lit if r['solved']]
        out['parts'][f'{variant}, {JETS[jets]}, {ANGLES[angle]} deg'] = {
            'flights': len(here), 'verdicts': dict(Counter(verdict(r) for _, r in here).most_common()), 'may_be_called_possible': angle == 0,
            'solved_by_way': {WAYS[w]: sum(r.get('solved', False) for x, r in here if x == w) for w in range(4)},
            'with_an_ignition': len(lit), 'nearly_level': sum(r['nearly_level'] for r in lit), 'nearly_level_and_solved': sum(r['nearly_level'] for r in good),
            'q_above_the_ascent': sum(max(r['most_q_pa']) > most_q for r in lit), 'q_above_the_ascent_and_solved': sum(max(r['most_q_pa']) > most_q for r in good),
            **{name: {'all_with_an_ignition': spread([read(r) for r in lit]), 'solved': spread([read(r) for r in good])} for name, read in FIELDS.items()},
            'moved_solved': {WAYS[w]: moved([r for x, r in here if x == w and r.get('solved')]) for w in range(4)},
            'bands_fall_solved': bands(good, 'bands'), 'bands_landing_solved': bands(good, 'bands_landing'), 'bands_landing_all': bands(lit, 'bands_landing')}
    out['compared'] = {AGAIN[k]: {j: against([x for x in rows if x[1] == i], k) for i, j in enumerate(JETS)} for k in range(1, 5)}
    return out


FIELDS = {
    'left_kg': lambda r: r['left_kg'], 'used_landing_kg': lambda r: r['used_landing_kg'], 'ignition_height_m': lambda r: r['ignition_height_m'], 'landing_s': lambda r: r['landing_s'],
    'most_q_fall_pa': lambda r: r['most_q_pa'][0], 'most_q_landing_pa': lambda r: r['most_q_pa'][1], 'least_descent_mps': lambda r: r['least_descent_mps'],
    'miss_out_m': lambda r: r['miss_out_right_m'][0], 'miss_right_m': lambda r: r['miss_out_right_m'][1], 'needed_share_least': lambda r: r['needed_thrust_share'][0], 'needed_share_most': lambda r: r['needed_thrust_share'][1],
}


def main():
    b, c, target = sys.argv[1:]
    root = Path(__file__).resolve().parents[1]
    most_q = max(r['max_q']['pressure_pa'] for r in json.load(open(root / 'data/reports/c112_ascent.json'))['runs'])
    out = {'label': LABEL, 'moments': MEANS, 'raw': {}}
    for name, path, read in (('B', b, group_b), ('C', c, lambda rows: group_c(rows, most_q))):
        if path == '-':
            continue
        head, rows = flights(path)
        assert head['group'] == name and head['every'] == 1
        out['raw'][name] = {'program': head['commit'], 'sha256': hashlib.sha256(Path(path).read_bytes()).hexdigest(), **({'angles': head['angles']} if 'angles' in head else {})}
        out[name] = read(rows)
    Path(target).write_text(json.dumps(out, ensure_ascii=False, indent=1) + '\n')


if __name__ == '__main__':
    main()
