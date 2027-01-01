"""Tables of ruling 112, sections 3 and 4, for C136 part 1: body moment ÷ (q S)
per band of the Mach number, start of the flip over all three sets, and loads per
upper angle of attack. Not reviewed, not validated.

    python3 -I c136_moment_lengths.py LENGTHS.json MAIN.json REPORT_ONLY.json
"""
import json
import sys

LABEL = '只有機身；沒有飛到指定點；模擬值，未驗證'
SETS = (('主情況', 'plain'), ('底部壓力（只報告）', 'base pressure'), ('交錯兩端（只報告）', 'crossed ends'))
BANDS = (('5 以上', 'Mach 5 and above'), ('1.2–5', 'Mach 1.2 to 5'), ('0.4–1.2', 'Mach 0.4 to 1.2'), ('0.4 以下（沒有量測）', 'below Mach 0.4'))
FLIP = (('速度 (m/s)', 'speed_m_s', 1), ('航跡角 (°)', 'path_angle_deg', 1), ('動壓 (kPa)', 'dynamic_pressure_Pa', 1e-3), ('馬赫', 'mach', 1))
KEY = 'moment_over_q_S_m'


def ends(values):
    values = list(values)
    return f'{min(values):.4g} 到 {max(values):.4g}'


def lengths(sets):
    print(f'\n**機身力矩 ÷ (q·S)，單位公尺，S = 63.6 m²，每組 960 條**\n\n{LABEL}\n')
    print('| 馬赫 | ' + ' | '.join(name for name, _ in SETS) + ' |\n|---|' + '---|' * len(SETS))
    for title, band in BANDS:
        cells = []
        for _, key in SETS:
            here = [b[KEY] for row in sets[key] for b in row if b['band'] == band]
            cells.append(f'{ends(v for pair in here for v in pair)}（{len(here)} 條）')
        print(f'| {title} | ' + ' | '.join(cells) + ' |')


def flip(rows):
    print(f'\n**翻轉開始的條件，三組聯集**\n\n{LABEL}\n')
    print('| | 到得了 | 全部（含邊界、到不了） |\n|---|---|---|')
    every = [r['result'] for key in rows for r in rows[key]]
    reached = [r for r in every if r['within_reach'] == 'yes']
    for title, key, scale in FLIP:
        print(f'| {title} | ' + ' | '.join(ends(r['flip'][key] * scale for r in part) for part in (reached, every)) + ' |')
    print(f'| 條數 | {len(reached)} | {len(every)} |')


def loads(rows):
    print(f'\n**負載，依上段攻角與進入質量分開（只列到得了的）**\n\n{LABEL}\n')
    print('| 組 | 上段攻角 | 進入質量 (t) | 條數 | 最大動壓 (kPa) | 最大氣動加速度 (m/s²) |\n|---|---|---|---|---|---|')
    for name, key in SETS:
        for alpha in (28.0, 38.0, 64.0):
            here = [r for r in rows[key] if r['case']['alpha_first_deg'] == alpha and r['result']['within_reach'] == 'yes']
            if here:
                pick = lambda k, scale: ends(r['along'][k] * scale for r in here)
                print(f"| {name} | {alpha:.0f}° | {ends(r['case']['entry_mass_kg'] * 1e-3 for r in here)} | {len(here)} | {pick('peak_dynamic_pressure_Pa', 1e-3)} | {pick('peak_aerodynamic_acceleration_m_s2', 1)} |")


def main(new, plain, report):
    new, plain, report = (json.load(open(p)) for p in (new, plain, report))
    if not all(d['complete'] is True for d in (new, plain, report)):
        raise SystemExit('not complete')
    rows = {'plain': plain['sets']['plain'], **{k: report['sets'][k] for _, k in SETS[1:]}}
    if any(len(r) != 960 for r in (*rows.values(), *new['sets'].values())):
        raise SystemExit('not 960 cases')
    lengths(new['sets'])
    flip(rows)
    loads(rows)


if __name__ == '__main__':
    main(*sys.argv[1:])
