"""Provisional ranges of the flip speeds and body moments of C136 part 1 (ruling
108, section 4): ends over all cases within reach, the pair that did not pass
check 3 included, with a column that says when an end comes from that pair and
what it is without it. Not reviewed, not validated.

    python3 -I c136_provisional_ranges.py RESULT.json SET [SET ...]
"""
import json
import sys

LABEL = '橫向導引檢查沒過（800 條不同軌跡裡 1 條，超出 1.23 倍）；只有機身；沒有飛到指定點；模擬值，未驗證。力矩（MN·m）只在導引知道真正係數時成立，不是上限'
PAIR = (88, 568)
FLIP = (('速度 (m/s)', 'speed_m_s', 1), ('航跡角 (°)', 'path_angle_deg', 1), ('動壓 (kPa)', 'dynamic_pressure_Pa', 1e-3), ('馬赫', 'mach', 1))
GROUPS = (('到得了', 'yes'), ('邊界', 'border'), ('到不了', 'no'))


def ends(values):
    """((least, case), (most, case)) of {case: (least, most)}."""
    return min((v[0], i) for i, v in values.items()), max((v[1], i) for i, v in values.items())


def line(name, values):
    low, high = ends(values)
    from_pair = [end for end, (_, i) in (('最小', low), ('最大', high)) if i in PAIR]
    rest = {i: v for i, v in values.items() if i not in PAIR}
    without = ends(rest) if from_pair and rest else None
    note = f"{'、'.join(from_pair)}；剔除後 {without[0][0]:.4g} 到 {without[1][0]:.4g}" if without else '否'
    return f'| {name} | {len(values)} | {low[0]:.4g} | {high[0]:.4g} | {note} |'


def tables(name, rows):
    broken = [i for i, r in enumerate(rows) if r is None or 'result' not in r]
    if broken:
        raise SystemExit(f'{name}: {len(broken)} cases without a result, first {broken[0]}')
    known = {code for _, code in GROUPS}
    strange = {r['result']['within_reach'] for r in rows} - known
    if strange:
        raise SystemExit(f'{name}: unknown reach {strange}')
    for title, code in GROUPS:
        chosen = {i: r for i, r in enumerate(rows) if r['result']['within_reach'] == code}
        print(f'\n**{name}，{title}：{len(chosen)} 條**\n\n{LABEL}\n')
        if not chosen:
            continue
        print('| | 條數 | 最小 | 最大 | 來自沒過的那一對？ |\n|---|---|---|---|---|')
        for label, key, scale in FLIP:
            print(line(f'翻轉開始：{label}', {i: (r['result']['flip'][key] * scale,) * 2 for i, r in chosen.items()}))
        bands = list(dict.fromkeys(b['band'] for r in chosen.values() for b in r['along']['bands']))
        for band in bands:
            here = {i: b for i, r in chosen.items() for b in r['along']['bands'] if b['band'] == band}
            flags = [text for key, text in (('report_only', '只報告'), ('no_measurement', '沒有量測')) if any(b[key] for b in here.values())]
            print(line(f"機身力矩 (MN·m)，{band}{'（含' + '、'.join(flags) + '）' if flags else ''}", {i: tuple(1e-6 * m for m in b['body_moment_N_m']) for i, b in here.items()}))
            print(line(f'　同上，壓力中心偏移加倍（只供參考）', {i: tuple(1e-6 * m for m in b['with_doubled_shift_N_m']) for i, b in here.items()}))
            print(f"| 　正負號確定的條數 | {len(here)} | {sum(b['sign_known'] for b in here.values())} | | |")


def main(path, *names):
    record = json.load(open(path))
    if record['complete'] is not True:
        raise SystemExit('not complete')
    if 'checks' in record and record['checks']['check_4']['pass'] is not True:
        raise SystemExit('check 4 has not passed: section 4 of ruling 108 does not hold')
    for name in names:
        tables(name, record['sets'][name])


if __name__ == '__main__':
    main(*sys.argv[1:])
