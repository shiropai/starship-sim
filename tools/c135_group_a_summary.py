"""Summary of group A of the booster's return (C135 part 1, section 8 of docs/findings/C135_booster_return_method.md). Written before the results were looked at.

    python3 tools/c135_group_a_summary.py RAW.jsonl            writes data/reports/c135_return.json and prints the tables

NOT VALIDATED. Ends of the cases that were flown, not a probability. Cases in which the solver failed are counted apart: neither possible nor impossible.
"""
import hashlib
import json
import sys
from collections import Counter
from pathlib import Path

TARGET = Path(__file__).resolve().parents[1] / 'data/reports/c135_return.json'
CASES = 2016
LABEL = '模擬值，未驗證；姿態是給定的；引擎程序是 Flight 7 的類比'
SOLVER = ('the solver found no start of the landing burn', 'the solver did not converge', 'not converged')
SIDE_SHARE = 0.03
FLIGHT_7 = 'Flight 7, 13 engines, T+391.5 to 397 s: mean deceleration about 48 m/s2; comparison only'
WAYS = {'level': '推力水平', 'cheapest': '最省的俯仰'}
FIELDS = {
    'used_kg': lambda r: r['used_kg'], 'used_boostback_kg': lambda r: r['used_boostback_kg'], 'used_landing_kg': lambda r: r['used_landing_kg'], 'left_at_end_kg': lambda r: r['left_at_end_kg'],
    'pitch_deg': lambda r: r['pitch_deg'], 'burn_first_s': lambda r: r['burn_first_s'], 'top_height_m': lambda r: r['top_height_m'],
    'ignition_t_plus_s': lambda r: r['ignition']['t_plus_s'], 'ignition_height_m': lambda r: r['ignition']['height_m'], 'ignition_ground_speed_mps': lambda r: r['ignition']['ground_speed_mps'],
    'ignition_mach': lambda r: r['ignition']['mach'], 'ignition_q_pa': lambda r: r['ignition']['q_pa'],
    'needed_thrust_share_least': lambda r: r['needed_thrust_share'][0], 'needed_thrust_share_most': lambda r: r['needed_thrust_share'][1],
    'max_axial_mps2_landing': lambda r: r['max_axial_mps2']['landing'], 'max_axial_mps2_before': lambda r: r['max_axial_mps2']['boostback and fall'],
    'max_q_area_over_thrust_boostback': lambda r: r['max_q_area_over_thrust_boostback'], 'max_side_force_over_thrust_boostback': lambda r: r['max_side_force_over_thrust_boostback'],
}


def verdict(r):
    """(class, reasons): possible, impossible, solver or error; None when it was not tried."""
    if r is None:
        return 'not tried', ['no solution with the thrust level']
    if 'error' in r:
        return 'error', [r['error']]
    reasons = [r['none']] if 'none' in r else r['reasons']
    if any(x in SOLVER for x in reasons):
        return 'solver', reasons
    return ('impossible', reasons) if reasons else ('possible', [])


def spread(rows):
    """Least and most of every field, each with the number of its case."""
    out = {}
    for name, read in FIELDS.items():
        values = [(read(r), job) for job, r in rows]
        out[name] = {'least': min(values), 'most': max(values)} if values else None
    return out


def bands(rows):
    out = {}
    for _, r in rows:
        for b in r['bands']:
            o = out.setdefault(str(b['mach_from']), {k: [float('inf'), float('-inf')] for k in ('speed_mps', 'q_pa', 'share_of_q_dt')})
            for k in ('speed_mps', 'q_pa'):
                o[k] = [min(o[k][0], b[k][0]), max(o[k][1], b[k][1])]
            o['share_of_q_dt'] = [min(o['share_of_q_dt'][0], round(b['share_of_q_dt'], 2)), max(o['share_of_q_dt'][1], round(b['share_of_q_dt'], 2))]
    return dict(sorted(out.items(), key=lambda x: float(x[0])))


def group(rows):
    judged = [(job, r, *verdict(r)) for job, r in rows]
    flown = [(job, r) for job, r, _, _ in judged if r is not None and 'used_kg' in r]
    return {'cases': len(rows), 'classes': dict(Counter(c for _, _, c, _ in judged)), 'reasons': dict(Counter(x for _, _, _, why in judged for x in why)),
            'possible': spread([(j, r) for j, r, c, _ in judged if c == 'possible']), 'all_solved': spread([(j, r) for j, r in flown if verdict(r)[0] != 'solver']),
            'bands_all_solved': bands([r for r in flown if verdict(r[1])[0] != 'solver'])}


def split(cases, way, key):
    out = {}
    for job, c in cases:
        out.setdefault(str(key(c['case'])), []).append((job, c[way]))
    return {k: group(v) for k, v in sorted(out.items())}


def summary(path):
    raw = path.read_bytes()
    lines = [json.loads(x) for x in raw.decode().splitlines()]
    head, rows = lines[0], {int(x['job']): x['rows'] for x in lines[1:]}
    assert len(rows) == len(lines) - 1, 'a case twice'
    cases = sorted(rows.items())
    keys = {'variant': lambda c: c['variant'], 'variant, throttle of the return burn': lambda c: f"{c['variant']}, {c['burn_throttle']}", 'variant, throttle of the landing burn': lambda c: f"{c['variant']}, {c['landing_throttle']}",
            'variant, drag': lambda c: f"{c['variant']}, {c['drag']}", 'variant, start': lambda c: f"{c['variant']}, {c['start']}, Ship {c['ship_dry_mass_kg']:.0f} kg"}
    solver = {w: [[job, verdict(c[w])[1]] for job, c in cases if verdict(c[w])[0] in ('solver', 'error')] for w in WAYS}
    side = {w: [job for job, c in cases if c[w] and c[w].get('max_side_force_over_thrust_boostback', 0) > SIDE_SHARE] for w in WAYS}
    # the scan of the pitch: what could not be judged there
    scans = Counter(x['none'] for _, c in cases if c['cheapest'] and 'scan_without_answer' in c['cheapest'] for _, x in c['cheapest']['scan_without_answer'])
    return {'label': LABEL, 'source': {**head, 'raw_sha256': hashlib.sha256(raw).hexdigest()}, 'all_flown': len(rows) == CASES, 'complete': len(rows) == CASES and not any(verdict(c[w])[0] == 'error' for _, c in cases for w in WAYS), 'cases': len(rows),
            'meaning': 'classes: possible, impossible, solver (the solver failed: neither); ends of the flown cases only, with the number of the case', 'beside': FLIGHT_7,
            'solver_or_error': solver, 'side_force_above_3_percent': side, 'pitch_scan_without_answer': dict(scans),
            'ways': {w: {name: split(cases, w, key) for name, key in keys.items()} for w in WAYS}}


def show(s):
    print(f"**{LABEL}**\n\n{s['cases']} 條，{'跑完' if s['complete'] else '沒有跑完'}")
    for w, name in WAYS.items():
        print(f'\n**{name}**\n\n| 做法 | 條數 | 做得到 | 做不到 | 求解器的問題 | 沒試 | 出錯 | 用量 (t)，做得到的 | 用量 (t)，全部有解的 | 著陸最大軸向 (m/s²)，全部有解的 |\n|---|---|---|---|---|---|---|---|---|---|')
        for v, g in s['ways'][w]['variant'].items():
            tons = lambda k, f, d: f"{g[k][f]['least'][0] / d:.4g} 到 {g[k][f]['most'][0] / d:.4g}" if g[k][f] else '—'
            print(f"| {v} | {g['cases']} | " + ' | '.join(str(g['classes'].get(k, 0)) for k in ('possible', 'impossible', 'solver', 'not tried', 'error')) + f" | {tons('possible', 'used_kg', 1e3)} | {tons('all_solved', 'used_kg', 1e3)} | {tons('all_solved', 'max_axial_mps2_landing', 1)} |")
        for v, g in s['ways'][w]['variant'].items():
            print(f"- {v}：{g['reasons'] or '沒有做不到的原因'}")
    print('\n求解器的問題或出錯：', {w: len(x) for w, x in s['solver_or_error'].items()}, '側向力超過 3 %：', {w: len(x) for w, x in s['side_force_above_3_percent'].items()})


if __name__ == '__main__':
    found = summary(Path(sys.argv[1]))
    if found['complete']:
        TARGET.write_text(json.dumps(found, indent=1, ensure_ascii=False) + '\n')
    show(found)
    print('stored' if found['complete'] else 'NOT complete: nothing stored')
