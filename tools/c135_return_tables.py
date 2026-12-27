"""Air forces of the booster's return for `mission::booster_air` (C135 part 1, section 5 of docs/findings/C135_booster_return_method.md).

    python3 tools/c135_return_tables.py [--check]     writes data/reference/c135/return_air.json and return_air_points.json

NOT VALIDATED. No new rule: the numbers that the rules of c107_booster_table, _slow, _ends and _fin_axial use, cut at every Mach number at which one of
them jumps. The points are what those rules give at 2,000 fixed places, for the check of the Rust code (check 8).
"""
import json
import math
import sys
from pathlib import Path

import numpy as np

import c107_ascent_formula as formula
import c107_booster as booster
import c107_booster_ends as ends
import c107_booster_fin_axial as fin_axial
import c107_booster_shapes as shapes
import c107_booster_slow as slow
import c107_booster_table as rules
import c107_plates as plates
from c107_booster_run import FOLDER

TARGET = Path(__file__).resolve().parents[1] / 'data/reference/c135'
TOP = 4.96                      # Mach: no axial force was measured above
NORMAL_TOP = 3.48               # Mach: the body's normal force ends here; above it is 0, report only
ANGLES = (0.0, 10.0, 19.0)      # deg, the only ones flown
SEED, POINTS = 135, 2000
FINS_FACING, FINS_SIDE = 1, 2   # middle fin in the windward or leeward line, the other two at 90 deg from it


def load():
    readings, faces = (json.loads((FOLDER / name).read_text()) for name in ('points.json', 'g3_fins_2_4.json'))
    out = {'cells': rules.axial_cells(readings['body']), 'dip': readings['G4']['dip'], 'fins': {},
           'inner': fin_axial.inner(fin_axial.stations(json.loads((FOLDER / 'fin_axial_points.json').read_text()))),
           'released': json.loads((FOLDER / 'ends_result.json').read_text())}
    for with_body in (True, False):
        stations = {}
        for group, points in readings['fins'].items():
            stations.update(booster.fin_station(group, points, with_body)[0])
        out['fins'][with_body] = stations, rules.facing_cell(faces['points'], faces['reading'], with_body)
    return out


def borders(data):
    machs = {*data['cells'][None], *(m for c in rules.AXIAL_CELLS for m in data['cells'][c]), *data['inner'], *plates.STATIONS, slow.TOP, NORMAL_TOP, TOP,
             *(m for group in booster.FIN_MACH.values() for m in group), *booster.CHOKING, booster.SUPERSONIC, 1.0, rules.SLOW}
    return [0.0, *sorted(m for m in machs if 0.0 < m < TOP), TOP]


def normal_cases(data, mach, reynolds, angle):
    """The four (engine end, crossflow) C_N of the body; the shift of the centre does not matter to the path."""
    if mach > NORMAL_TOP or angle == 0.0:
        return [0.0] * 4
    if mach < slow.TOP:
        found = slow.shallow(mach, angle)
    else:
        pick = lambda table: {b: table[f'{b[0]}-{b[1]}'] for b in booster.BODY_BANDS}
        found = ends.superheavy(pick(data['released']['released']), pick(data['released']['largest shift']), reynolds / shapes.BOOSTER_DIAMETER, mach, angle)
    return [v[0] for k, v in found.items() if k[2] == 1]


def fin_normal(data, mach, angle):
    """Least and most C_N of the three fins together, over the three sizes and with or without upwash."""
    if angle == 0.0:
        return 0.0, 0.0
    sums = []
    for with_body, (stations, cell) in data['fins'].items():
        for size, fin in shapes.BOOSTER_FINS.items():
            local = (booster.upwash(fin) if with_body else 1.0) * angle
            parts = [(n, rules.fin_force(rules.fin_k(stations, cell, data['dip'], mach, local, facing, size)[:2], angle, 0.0, with_body, size))
                     for n, facing in ((FINS_FACING, True), (FINS_SIDE, False))]
            sums += [sum(n * f[end] for n, f in parts) for end in (0, 1)]
    return min(sums), max(sums)


def fin_drag(data, mach):
    """((least, most) C_A of the three fins with the outer ends, the same with the inner ends or None), over the three sizes."""
    pairs = {'outer': [], 'inner': []}
    for size in shapes.BOOSTER_FINS:
        for name, pair in fin_axial.ends(data['inner'], mach, size).items():
            pairs[name] += [shapes.FIN_COUNT * v for v in fin_axial.axial_force(pair, size=size)] if pair else []
    return tuple((min(v), max(v)) if v else None for v in pairs.values())


def solid_plates(mach):
    """[C_A of the three fins per c_x, most c_x of a plate across the stream without the pressure limit], by size. The outer end is the largest product,
    c_x no more than `plates.pressure_bound` above Mach 1."""
    out = []
    for fin in shapes.BOOSTER_FINS.values():
        ratio, taken = fin['width'] / fin['height'], min(mach, plates.STATIONS[-1])
        tops = [plates.outer(plates.station(m, a, 90.0) for m in plates.around({m: m for m in plates.STATIONS}, taken))[1] for a in (ratio, 1 / ratio)]
        out.append([shapes.FIN_COUNT * fin['width'] * fin['height'] / fin['area'], max(tops)])
    return out


def leg(data, low, high):
    """Everything that is constant between two borders, taken in the middle."""
    mach = (low + high) / 2
    inner = fin_drag(data, mach)[1]
    fins = []
    machs = sorted(m for group in booster.FIN_MACH.values() for m in group)
    for angle in ANGLES[1:]:
        cases = []
        for with_body, (stations, cell) in data['fins'].items():
            for fin in shapes.BOOSTER_FINS.values():
                local = (booster.upwash(fin) if with_body else 1.0) * angle
                part = booster.band(local, booster.FIN_ANGLES)
                sides = [stations.get((m, part)) for m in booster.neighbours(mach, machs)] if machs[0] <= mach <= machs[-1] else [None]
                floors = []
                choked = None not in sides and booster.CHOKING[0] <= mach <= booster.CHOKING[1]
                if choked:
                    floors = [stations[m, part] for m in machs if m <= booster.SETTLED and (m, part) in stations]
                cases.append({'width': fin['width'], 'height': fin['height'], 'chord': fin['chord'], 'whole': booster.lattice(fin, angle, 0.0, with_body),
                              'still': booster.frame_factor(fin, 0.0), 'still on its side': booster.frame_factor(rules.on_its_side(fin), 0.0),
                              'sides': [] if None in sides else [[*s['k'], *s['part']] for s in sides],
                              'floors': [[f['k'][0], f['part'][0]] for f in floors], 'dip': data['dip'], 'dipped': bool(choked and 1.0 <= mach <= booster.SUPERSONIC),
                              'facing': [*cell['k'], *cell['part'], cell['upright']]})
        fins.append(cases)
    if mach > NORMAL_TOP:
        ratios = [0.0, 0.0]
    elif mach < slow.TOP:
        ratios = slow.widening()[0]
    else:
        ratios = data['released']['released']['{}-{}'.format(*booster.band(mach, booster.BODY_BANDS))]
    axial = [rules.axial_range(data['cells'], mach, a) for a in ANGLES]
    return {'mach': [low, high], 'body C_A': [[v[0], v[2]] for v in axial], 'fins, solid plates': solid_plates(mach), 'fins C_A, inner': inner, 'ratios': list(ratios), 'fins': fins}


def table(data):
    edges, curves = borders(data), formula.curves()
    return {
        'note': 'Air forces of Super Heavy V3 tail first, engines off, at 0, 10 and 19 deg. NOT VALIDATED. Coefficients on area_m2. Made by tools/c135_return_tables.py.',
        'flags': ['above Mach 4.96: no table, C_A 0 and 2 are run', 'above Mach 3.48: no normal force of the body, taken as 0, report only', 'above Mach 1.2 and below 1.9: report only',
                  'below Mach 0.6: Reynolds number more than ten times that of the measurements, not checked', 'fins: sizes are photo estimates, deflection 0'],
        'area_m2': shapes.BOOSTER['area'], 'diameter_m': shapes.BOOSTER_DIAMETER, 'plan_over_area': shapes.BOOSTER['plan'] / shapes.BOOSTER['area'], 'fineness': shapes.BOOSTER_LENGTH / shapes.BOOSTER_DIAMETER,
        'angles_deg': list(ANGLES), 'gamma': plates.GAMMA, 'plates_up_to_mach': plates.STATIONS[-1], 'critical_log_reynolds': formula.CRITICAL_LOG_RE, 'slow_below_mach': slow.TOP, 'crossflow at any Reynolds number, least': min(formula.slow_drag(math.log10(re))[0] for re in slow.REYNOLDS),
        'curves': {k: [list(map(float, c)) for c in v] for k, v in curves.items()},
        'legs': [leg(data, a, b) for a, b in zip(edges, edges[1:])]}


def points(data):
    """[Mach, Reynolds number on the diameter, angle, 4 x C_N, body C_A least, most, fins C_N least, most, outer C_A least, most, inner least, most or null]."""
    rng, out = np.random.default_rng(SEED), []
    for i in range(POINTS):
        mach, reynolds, angle = float(rng.uniform(0.0, TOP)), float(10**rng.uniform(5.0, 9.0)), ANGLES[i % len(ANGLES)]
        axial = rules.axial_range(data['cells'], mach, angle)
        outer, inner = fin_drag(data, mach)
        out.append([mach, reynolds, angle, *normal_cases(data, mach, reynolds, angle), axial[0], axial[2], *fin_normal(data, mach, angle), *outer, *(inner or (None, None))])
    return out


def same(a, b):
    """Equal, numbers to 1e-12 of their size: the last digits differ between machines."""
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(same(x, y) for x, y in zip(a, b))
    if type(a) is float and type(b) is float:
        return math.isclose(a, b, rel_tol=1e-12, abs_tol=0.0)
    return type(a) is type(b) and a == b


def main():
    data = load()
    texts = {'return_air.json': json.dumps(table(data), indent=1) + '\n', 'return_air_points.json': '[\n' + ',\n'.join(json.dumps(p) for p in points(data)) + '\n]\n'}
    for name, text in texts.items():
        if sys.argv[1:] == ['--check']:
            assert same(json.loads((TARGET / name).read_text()), json.loads(text)), f'{name} is not what the rules give'
        else:
            TARGET.mkdir(exist_ok=True)
            (TARGET / name).write_text(text)
    print('same as the stored files' if sys.argv[1:] == ['--check'] else 'written')


if __name__ == '__main__':
    main()
