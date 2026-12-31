"""Tables of the descent with the drag of four flaps (ruling 125, section 2) from the
files that `a_share_of_the_flap_flights` writes. Not reviewed, not validated.

    python3 -I tools/c136_flap_drag.py OUT.jsonl [OUT.jsonl ...]
    python3 -I tools/c136_flap_drag.py --check
"""
import json
import statistics
import sys

LABEL = '襟翼的力是推論值，取每格最大的 C_N，不是量測；模擬值，未驗證；沒有飛到指定點；範圍的兩端，不是機率'
SETS = ('body only', 'flaps', 'flaps, half step')
NAMES = {'body only': '只有機身', 'flaps': '加襟翼'}
FLIP = (('速度 (m/s)', 'speed_m_s', 1), ('航跡角 (°)', 'path_angle_deg', 1), ('動壓 (kPa)', 'dynamic_pressure_Pa', 1e-3), ('馬赫', 'mach', 1))
RANGE_CHANGE, SPEED_CHANGE = 0.1, 1e-3        # check 2 of the method


def read(paths):
    """{set: {track: row}}: every share of one run, each flight once."""
    heads, rows = [], {s: {} for s in SETS}
    for p in paths:
        lines = [json.loads(line) for line in open(p)]
        heads.append(lines[0])
        for r in lines[1:]:
            if r['track'] in rows[r['set']]:
                raise SystemExit(f"{r['set']} {r['track']} twice")
            rows[r['set']][r['track']] = r
    if len({(h['commit'], h['shares'], h['every']) for h in heads}) != 1 or sorted(h['share'] for h in heads) != list(range(heads[0]['shares'])):
        raise SystemExit('not all the shares of one run')
    if len({tuple(sorted(v)) for v in rows.values()}) != 1:
        raise SystemExit('the three sets do not have the same tracks')
    return heads[0], rows


def coarse(a, b):
    """Check 2: whether the step is too large for this track."""
    if a['error'] or b['error']:
        return True
    a, b = a['result'], b['result']
    return not (abs(a['range_error_m'] - b['range_error_m']) < RANGE_CHANGE * a['allowed_m'] and abs(a['flip']['speed_m_s'] / b['flip']['speed_m_s'] - 1) < SPEED_CHANGE)


def ends(values):
    values = list(values)
    return f'{min(values):.4g} 到 {max(values):.4g}' if values else '沒有'


def tables(rows):
    print(f'{LABEL}\n')
    print('| 組 | 條數 | 停下的 | 到得了／邊界／到不了 | 到得了而橫程或航程超過 χ_f |\n|---|---|---|---|---|')
    good = {}
    for s in NAMES:
        flown = {i: r['result'] for i, r in rows[s].items() if not r['error']}
        count = [sum(f['within_reach'] == w for f in flown.values()) for w in ('yes', 'border', 'no')]
        good[s] = {i: f for i, f in flown.items() if f['within_reach'] == 'yes'}
        stray = sum(max(abs(f['range_error_m']), abs(f['crossrange_m'])) >= f['allowed_m'] for f in good[s].values())
        print(f"| {NAMES[s]} | {len(rows[s])} | {len(rows[s]) - len(flown)} | {'／'.join(map(str, count))} | {stray} |")
    print('\n翻轉開始，只列到得了的：\n\n| 腹飛攻角 | 量 | ' + ' | '.join(NAMES.values()) + ' |\n|---|---|---|---|')
    angle = lambda i: rows['body only'][i]['case']['alpha_belly_deg']
    for alpha in (62.5, 90.0):
        for title, key, scale in FLIP:
            print(f'| {alpha:g}° | {title} | ' + ' | '.join(ends(f['flip'][key] * scale for i, f in good[s].items() if angle(i) == alpha) for s in NAMES) + ' |')
    print('\n| 腹飛攻角 | 兩組都到得了的條數 | 速度比（加襟翼 ÷ 只有機身）：最小、中位數、最大 |\n|---|---|---|')
    for alpha in (62.5, 90.0):
        ratio = [good['flaps'][i]['flip']['speed_m_s'] / f['flip']['speed_m_s'] for i, f in good['body only'].items() if angle(i) == alpha and i in good['flaps']]
        print(f'| {alpha:g}° | {len(ratio)} | ' + (f'{min(ratio):.3f}、{statistics.median(ratio):.3f}、{max(ratio):.3f}' if ratio else '沒有') + ' |')
    late = [i for i, r in rows['flaps'].items() if coarse(r, rows['flaps, half step'][i])]
    print(f"\n- 步長減半（第 2 條檢查）：{len(late)} 條不合 {late[:20]}")
    steady = [r['steady_fall_m_s'] / r['result']['flip']['speed_m_s'] for s in NAMES for r in rows[s].values() if r['steady_fall_m_s']]
    print(f'- 90° 而且接近垂直的 {len(steady)} 條：穩定下墜的速度 ÷ 算出的速度 {ends(steady)}')
    slow = sum(not r['error'] and r['result']['flip']['mach'] < 0.2 for r in rows['flaps'].values())
    print(f'- 加襟翼而翻轉時馬赫低於 0.2（機身表停在 0.2 那一列）：{slow} 條')
    for s in NAMES:
        print(f"- {NAMES[s]}，到得了的：最大動壓 {ends(rows[s][i]['peak_dynamic_pressure_Pa'] * 1e-3 for i in good[s])} kPa；最大氣動加速度 {ends(rows[s][i]['peak_aerodynamic_acceleration_m_s2'] for i in good[s])} m/s²")


def check():
    row = lambda error_m, speed, error=None: {'error': error, 'result': {'range_error_m': error_m, 'allowed_m': 100.0, 'flip': {'speed_m_s': speed}}}
    assert not coarse(row(0, 80.0), row(9.9, 80.07))
    assert coarse(row(0, 80.0), row(10.1, 80.0)) and coarse(row(0, 80.0), row(0, 80.09)) and coarse(row(0, 80.0, 'x'), row(0, 80.0))
    print('rules hold')


if __name__ == '__main__':
    if sys.argv[1:] == ['--check']:
        check()
    else:
        head, found = read(sys.argv[1:])
        print(f"程式 {head['commit']}\n")
        tables(found)
