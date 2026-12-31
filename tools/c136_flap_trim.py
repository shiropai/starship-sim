"""Static balance of the Ship's body and four flaps below Mach 1.46 (ruling 125,
section 3): body ends x flap ends x centre of mass. Whether the moment holds 0
between its ends; no flap angle is worked out and no control law follows from it.
simulated, inferred, NOT validated.

    python3 -I tools/c136_flap_trim.py            prints the table
    python3 -I tools/c136_flap_trim.py --check    tries the rules on made-up numbers

Moments ÷ (q S) [m] about the centre of mass, nose-up positive, as in section 5 of
docs/findings/C136_entry_given_angle_method.md. A setting is one angle for both aft
and one for both forward flaps; open and filled gap widen the range.
"""
import itertools
import json
import math
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DIAMETER = 9.0
ALPHAS = (62.5, 90.0)                       # the belly angles that are flown
UP, DOWN, OPEN = 'nose-up', 'nose-down', 'cannot be told'


def lerp(x, xs, ys):
    i = max(0, min(len(xs) - 2, next((k for k, v in enumerate(xs) if v > x), len(xs)) - 1))
    if not xs[0] <= x <= xs[-1]:
        raise ValueError(f'{x} outside {xs[0]} to {xs[-1]}')
    f = (x - xs[i]) / (xs[i + 1] - xs[i])
    return ys[i] + f * (ys[i + 1] - ys[i])


def body(cn, centre, ca, x, z):
    """Ends of C_N (centre - x) - C_A z over all ends of C_N, centre, C_A and z."""
    values = [n * (c - x) - a * h for n in cn for c in centre for a in ca for h in z]
    return min(values), max(values)


def flaps(settings, stations, x):
    """Ends of the moment of the four flaps: `settings` = C_m ends per station of one aft and one forward flap, one entry per gap."""
    ends = [0.0, 0.0]
    for gaps in settings:
        at = [[lerp(x, stations, [s[k] for s in gap]) for k in (0, 1)] for gap in gaps]
        ends[0] += 2 * DIAMETER * min(a[0] for a in at)
        ends[1] += 2 * DIAMETER * max(a[1] for a in at)
    return ends


def sign(low, high):
    return UP if low > 0 else DOWN if high < 0 else OPEN


def told(signs):
    """What the settings together can do in one state."""
    if UP in signs and DOWN in signs:
        return 'balance lies between two settings'
    if len(signs) == 1 and OPEN not in signs:
        return 'no balance'
    return OPEN


def axial_at_zero(rows, mach):
    machs = [r['mach'] for r in rows]
    return lerp(min(max(mach, machs[0]), machs[-1]), machs, [r['caf'] for r in rows])


def main():
    read = lambda p: json.loads((ROOT / p).read_text())
    table, ship = read('data/reference/c107/belly/starship_inferred.json'), read('data/reference/c107/belly/body/starship_range.json')
    saturn = (ROOT / 'data/reference/aero/saturn_v_forebody_caf.yaml').read_text()
    import yaml
    caf = yaml.safe_load(saturn)['rows']
    masses = [c for c in read('data/reference/c136/cg_range.json')['cases'] if c['layer'] == 'spread']
    stations, F = table['stations_m'], table['flaps']
    print('| 攻角 | 馬赫 | 狀態數 | 夾得住 | 一定不平衡 | 不能確定 | 方向確定的設定 | 機身力矩 ÷ (q·S)（m） | 四片襟翼力矩 ÷ (q·S)（m） |\n|---|---|---|---|---|---|---|---|---|')
    for alpha in ALPHAS:
        for mach in [m for m in F['aft']['gap']['0'] if float(m) >= 0.2]:
            tally, sure, total, wide = {}, 0, 0, [[math.inf, -math.inf], [math.inf, -math.inf]]
            for regime in ship['table'].values():
                rows = [r for r in regime if r[1] == alpha]
                cells = [lerp(float(mach), [r[0] for r in rows], [r[i] for r in rows]) for i in range(2, 8)]
                axial = [axial_at_zero(caf, float(mach)) * math.cos(math.radians(alpha))**2 + d for d in cells[4:6]]
                for m in masses:
                    signs = set()
                    for a, f in itertools.product(F['aft']['gap'], F['forward']['gap']):
                        ends = [math.inf, -math.inf]
                        for x in m['x']:
                            b = body(cells[:2], cells[2:4], axial, x, m['z'])
                            settings = [[F[w][g][angle][mach][f'{alpha:g}']['C_m'] for g in F[w]] for w, angle in (('aft', a), ('forward', f))]
                            four = flaps(settings, stations, x)
                            ends = [min(ends[0], b[0] + four[0]), max(ends[1], b[1] + four[1])]
                            for w, e in zip(wide, (b, four)):
                                w[0], w[1] = min(w[0], e[0]), max(w[1], e[1])
                        s = sign(*ends)
                        signs.add(s)
                        total, sure = total + 1, sure + (s != OPEN)
                    tally[told(signs)] = tally.get(told(signs), 0) + 1
            n = lambda k: tally.get(k, 0)
            print(f"| {alpha:g}° | {mach} | {sum(tally.values())} | {n('balance lies between two settings')} | {n('no balance')} | {n(OPEN)} | {sure} / {total} | {wide[0][0]:.1f} 到 {wide[0][1]:.1f} | {wide[1][0]:.1f} 到 {wide[1][1]:.1f} |")


def check():
    assert body([2.0, 2.0], [30.0, 30.0], [0.5, 0.5], 28.0, [-1.0, -1.0]) == (4.5, 4.5)       # 2 x 2 + 0.5 x 1, nose-up
    one = [[1.0, 1.0], [0.0, 0.0]]                       # C_m 1 about the base, 0 about 10 m: C_N 0.9 at 10 m
    assert flaps([[one], [one]], [0.0, 10.0], 5.0) == [18.0, 18.0]
    assert flaps([[one, [[-1.0, 3.0], [-1.0, 3.0]]]], [0.0, 10.0], 5.0) == [-18.0, 54.0]
    assert [sign(1, 2), sign(-2, -1), sign(-1, 1)] == [UP, DOWN, OPEN]
    assert told({UP, DOWN, OPEN}).startswith('balance') and told({UP}) == 'no balance' and told({UP, OPEN}) == OPEN
    try:
        lerp(11.0, [0.0, 10.0], [0.0, 1.0])
    except ValueError:
        print('rules hold')
        return
    raise AssertionError('outside the stations must be refused')


if __name__ == '__main__':
    check() if sys.argv[1:] == ['--check'] else main()
