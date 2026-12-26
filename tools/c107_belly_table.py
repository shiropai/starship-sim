"""Table of the force of one Starship flap at 30 to 90 deg angle of attack, only where the comparison allows it (C107 part 2b, section 5b of
docs/findings/C107_2b_flap_method.md). NOT a validation: the ends are more than a factor of 2 apart.

    python3 tools/c107_belly_table.py            writes data/reference/c107/belly/starship_table.json
    python3 tools/c107_belly_table.py --check    checks the stored table

C_N, C_Y: force of ONE flap on 63.6 m2, to leeward and outward. C_m: moment about a station above the base of the Ship, on 63.6 m2 and 9 m,
positive when a force to leeward acts ahead of the station.
"""
import json
import math
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import c107_ascent_starship as starship
import c107_belly_compare as compare
import c107_belly_flaps as flaps

FOLDER = Path(__file__).resolve().parent.parent / 'data/reference/c107/belly'
TARGET = FOLDER / 'starship_table.json'
PROCESSES = 4
STATIONS = (0.0, 10.0, 20.0, 30.0, 40.0, 50.0)                   # m above the base of the Ship
MACHS = (0.6, 0.7, 0.8, 0.9, 1.01, 1.1, 1.18, 1.2, 1.35, 1.46, 1.6, 1.96, 2.3, 2.86, 3.48, 4.0, 4.6, 4.96)
SHALLOW = tuple(30.0 + 2.5 * i for i in range(13))
N4_FROM = 50.0                  # deg: angles of attack below 60 deg that N4 covers
STEEP = tuple(60.0 + 2.5 * i for i in range(13))
ROOTS = {'filled': True, 'gap': False}
# reports with fins at the place of the flap: the hinge of the aft flap is at 92 to 98 deg from the leeward line, that of the forward one at
# 57 to 79 deg, which is 11 to 33 deg off the side as the fins N2 30
LIKE = {'aft': ('N2 0', 'N3 wings', 'O', 'N4'), 'forward': ('N2 0', 'N2 30', 'N3 wings', 'O', 'N4')}
# (flap, part): Mach numbers and flap angles. Forward flap: N2 30 stops at Mach 0.9 and 1.2 below and above 60 deg, its next measurement is
# Mach 1.96; the fins of N4 stand at the side and cannot replace it (ruling 87)
SCOPE = {('aft', 'shallow'): (0.6, 4.96, (90.0,)), ('forward', 'shallow'): (1.96, 4.96, (90.0,)),
         ('aft', 'steep'): (*compare.STEEP_MACHS, compare.STEEP_ANGLES), ('forward', 'steep'): (1.96, 4.96, compare.STEEP_ANGLES)}
NOTES = ('not validated: the two ends are up to several times apart, the measurements only do not contradict them',
         'N1 (two tails, alpha 56 to 86 deg, Mach 0.3 to 1.1) stopped on the point of attack and stays failed',
         'N4 stopped at Mach 0.6 to 1.2 above 60 deg; nothing is measured between Mach 1.2 and 1.46; its fins stand at a flap angle of 60 deg',
         'N4 at 50 to 60 deg and Mach 0.6: unusable (point of attack), beside the aft flap at 30 to 60 deg',
         'forward flap from Mach 1.96 only: the fins like it (N2 30) stopped at Mach 0.8 to 1.2; at alpha 60 to 90 deg they have only 3 points at Mach 1.96 to 2.86 and '
         'a single one above, which cannot be judged',
         'N2 and N4 come from one wind tunnel and one series', 'flap angles of 45 and 0 deg are not given', 'no hinge moment, no moving flap, no wake of the forward flap on the aft one')


def raw(cases, mach, alpha, angle, sealed):
    """{quantity: (least, most)} in m2 and m3 over every variant, one flap."""
    found = {'C_N': [], 'C_Y': [], **{station: [] for station in STATIONS}}
    for case in cases:
        for _, (force, centroid, ahead) in flaps.variants(case, mach, alpha, angle, sealed):
            found['C_N'].append(force.imag)
            found['C_Y'].append(force.real)
            for station in STATIONS:
                found[station] += [force.imag * (case['above_base'] - station) + at for at in (centroid, ahead)]
    return {k: (min(v), max(v)) for k, v in found.items()}


def with_reading_errors(which, mach, alpha, angle, root):
    """`raw` over every geometry, each side moved by the root of the sum of squares of the changes by two sigma of the photo readings."""
    size, lines = starship.dimensions()
    above = lines[which]['x_from_base_m']['lower_end']
    cases = [{**c, 'above_base': above} for c in starship.flap_cases(which) if ROOTS[root] or c['stand_off'] > 0.0]
    plain = raw(cases, mach, alpha, angle, ROOTS[root])
    changed = [[raw([starship.with_error(c, which, reading, sign) for c in cases], mach, alpha, angle, ROOTS[root]) for sign in (-1, 1)] for reading in starship.TWO_SIGMA[which]]
    out = {}
    for key, (least, most) in plain.items():
        down = math.hypot(*(max(0.0, *(least - r[key][0] for r in pair)) for pair in changed))
        up = math.hypot(*(max(0.0, *(r[key][1] - most for r in pair)) for pair in changed))
        out[key] = (least - down, most + up)
    return out


def errors(groups, which, mach, part, alpha):
    """((least, most ratio), largest shift of the point of attack in body lengths) of the reports like this flap in this band. Below 60 deg
    N4 was read at 50 to 60 deg only: there it widens, but its verdict does not count (rule 5 of section 4d)."""
    band = compare.band(mach, compare.MACH_BANDS)
    angles = compare.ALPHA_BANDS[part == 'steep']
    found = {name: groups.get(f'{name} | Mach {band[0]:g}-{band[1]:g} | alpha {angles[0]:g}-{angles[1]:g}', {}) for name in LIKE[which]}
    found = {name: v for name, v in found.items() if 'range' in v and (name != 'N4' or part == 'steep' or alpha >= N4_FROM)}
    judges = [v['verdict'] for name, v in found.items() if name != 'N4' or part == 'steep']
    if not judges or set(judges) != {'usable'}:
        raise ValueError(f'{which} {part} Mach {mach}: not every report is usable')
    return (min(v['range'][0] for v in found.values()), max(v['range'][1] for v in found.values())), max(abs(v['largest_shift'] or 0.0) for v in found.values())


def widened(found, ratios, shift, length):
    """Every end times the ratios, outward only; the moments also by the largest measured shift at the largest force."""
    out = {k: compare.widened(v, (1.0, *ratios)) for k, v in found.items()}
    couple = shift * length * max(map(abs, out['C_N']))
    return {k: (v[0] - couple, v[1] + couple) if k in STATIONS else v for k, v in out.items()}


def node(job):
    which, part, mach, alpha, angle, root, ratios, shift = job
    size, _ = starship.dimensions()
    area, diameter = math.pi * size['ship.diameter']**2 / 4, size['ship.diameter']
    found = widened(with_reading_errors(which, mach, alpha, angle, root), ratios, shift, size['ship.height'])
    outward = lambda pair, unit: [math.floor(pair[0] / unit * 1e4) / 1e4, math.ceil(pair[1] / unit * 1e4) / 1e4]
    return {'C_N': outward(found['C_N'], area), 'C_Y': outward(found['C_Y'], area), 'C_m': [outward(found[s], area * diameter) for s in STATIONS]}


def jobs(groups):
    for (which, part), (low, high, angles) in SCOPE.items():
        for mach in (m for m in MACHS if low <= m <= high):
            for angle in angles:
                for root in ROOTS:
                    for alpha in STEEP if part == 'steep' else SHALLOW:
                        yield which, part, mach, alpha, angle, root, *errors(groups, which, mach, part, alpha)


def around(value, nodes):
    if not nodes[0] <= value <= nodes[-1]:
        raise ValueError(f'{value} lies outside {nodes[0]} to {nodes[-1]}')
    return sorted({max(n for n in nodes if n <= value), min(n for n in nodes if n >= value)})


def look_up(table, which, mach, alpha, angle, station, root='filled'):
    """{C_N, C_Y, C_m: (least, most)}: the widest of the nodes around, never a line between them in Mach number, alpha and flap angle; the
    moment is a straight line between two stations, which can only widen it."""
    part = 'shallow' if 30.0 <= alpha <= 60.0 else 'steep' if 60.0 < alpha <= 90.0 else None
    if part is None:
        raise ValueError(f'alpha {alpha} deg: the table holds 30 to 90 deg')
    low, high, angles = SCOPE[which, part]
    if not low <= mach <= high or not angles[0] <= angle <= angles[-1] and angle not in angles:
        raise ValueError(f'{which} flap at {angle} deg, alpha {alpha} deg, Mach {mach}: no usable flap force')
    beside = around(station, STATIONS)
    share = (station - beside[0]) / (beside[-1] - beside[0]) if len(beside) > 1 else 0.0
    cells = [table['flaps'][which][part][root][f'{d:g}'][f'{m:g}'][f'{a:g}'] for d in around(angle, sorted(angles)) for m in around(mach, [m for m in MACHS if low <= m <= high])
             for a in around(alpha, STEEP if part == 'steep' else SHALLOW)]
    ends = [(c['C_m'][STATIONS.index(beside[0])], c['C_m'][STATIONS.index(beside[-1])]) for c in cells]
    moments = [[a[i] + share * (b[i] - a[i]) for i in (0, 1)] for a, b in ends]
    wide = lambda pairs: (min(p[0] for p in pairs), max(p[1] for p in pairs))
    return {'C_N': wide([c['C_N'] for c in cells]), 'C_Y': wide([c['C_Y'] for c in cells]), 'C_m': wide(moments)}


def build():
    record = json.loads((FOLDER / 'comparison.json').read_text())
    work = list(jobs(record['assumed']['groups']))
    with ProcessPoolExecutor(PROCESSES) as pool:
        cells = list(pool.map(node, work, chunksize=4))
    out, used = {}, {}
    for (which, part, mach, alpha, angle, root, ratios, shift), cell in zip(work, cells):
        out.setdefault(which, {}).setdefault(part, {}).setdefault(root, {}).setdefault(f'{angle:g}', {}).setdefault(f'{mach:g}', {})[f'{alpha:g}'] = cell
        used.setdefault(which, {}).setdefault(part, {}).setdefault(f'{mach:g}', {})[f'{alpha:g}'] = {'ratios': ratios, 'shift': shift}
    return {'note': 'One flap. ' + __doc__.split('\n\n')[-1].replace('\n', ' ').strip(), 'status': 'not validated', 'flags': NOTES,
            'points_sha256': record['points_sha256'], 'stations_m': STATIONS, 'widened_by': used, 'flaps': out}


def refused(work):
    try:
        work()
    except ValueError:
        return True
    return False


def check(table):
    good = True

    def expect(name, holds, detail=''):
        nonlocal good
        good &= bool(holds)
        print('ok ' if holds else 'BAD', name, detail)
    expect('nothing where the reports stop or nothing is measured', all(refused(lambda q=q: look_up(table, *q, 20.0)) for q in (
        ('aft', 1.2, 70.0, 90.0), ('aft', 1.4, 70.0, 60.0), ('aft', 5.0, 70.0, 90.0), ('aft', 0.5, 40.0, 90.0), ('forward', 1.2, 40.0, 90.0), ('forward', 0.6, 40.0, 90.0), ('forward', 1.5, 70.0, 90.0), ('forward', 1.9, 85.0, 60.0),
        ('aft', 2.0, 40.0, 60.0), ('aft', 2.0, 70.0, 45.0), ('aft', 2.0, 70.0, 0.0), ('forward', 2.0, 70.0, 45.0), ('aft', 2.0, 29.0, 90.0), ('aft', 2.0, 91.0, 90.0))))
    groups, size = json.loads((FOLDER / 'comparison.json').read_text())['assumed']['groups'], starship.dimensions()[0]
    area, diameter = math.pi * size['ship.diameter']**2 / 4, size['ship.diameter']
    held = total = 0
    for which, mach, alpha, angle in [(w, m, a, d) for w in ('aft', 'forward') for m in (2.1, 2.7, 3.7, 4.8) for a, d in ((33.1, 90.0), (47.3, 90.0), (58.9, 90.0), (61.2, 60.0), (74.0, 90.0), (88.7, 60.0))]:
        cases = [{**c, 'above_base': starship.dimensions()[1][which]['x_from_base_m']['lower_end']} for c in starship.flap_cases(which)]
        found = raw(cases, mach, alpha, angle, True)
        ratios, _ = errors(groups, which, mach, 'steep' if alpha > 60 else 'shallow', alpha)
        for station in STATIONS[1:-1]:
            given = look_up(table, which, mach, alpha, angle, station)
            for key, name, unit in (('C_N', 'C_N', area), ('C_Y', 'C_Y', area), (station, 'C_m', area * diameter)):
                need = compare.widened(found[key], (1.0, *ratios))
                held += given[name][0] <= need[0] / unit + 1e-9 and given[name][1] >= need[1] / unit - 1e-9
                total += 1
    expect('between the nodes the table holds the calculated range', held == total, f'{held} of {total}')
    split = look_up(table, 'aft', 2.0, 70.0, 75.0, 20.0)
    both = [look_up(table, 'aft', 2.0, 70.0, d, 20.0) for d in (60.0, 90.0)]
    expect('between flap angles of 60 and 90 deg: the widest of both', split['C_N'] == (min(b['C_N'][0] for b in both), max(b['C_N'][1] for b in both)))
    product = both[1]['C_N'][1] * 6.0 / diameter
    expect('the moment range is not one force times one arm', look_up(table, 'aft', 2.0, 70.0, 90.0, 0.0)['C_m'][1] > product)
    expect('no cell upside down', all(p[0] <= p[1] for w in table['flaps'].values() for part in w.values() for r in part.values() for d in r.values() for m in d.values() for c in m.values() for p in (c['C_N'], c['C_Y'], *c['C_m'])))
    print('all ok' if good else 'NOT ok')
    return good


if __name__ == '__main__':
    if '--check' not in sys.argv:
        TARGET.write_text(json.dumps(build(), separators=(',', ':')) + '\n')
    raise SystemExit(not check(json.loads(TARGET.read_text())))
