"""Tables of Super Heavy flying tail first: axial force, grid fins, and the three cases of the landing burn (C107 part 2c, rulings 58, 60, 77, 80, 84, 86).
The body is given as a rule with its ratios and labels (`c107_booster_ends.superheavy`, ruling 86), not as numbers: it needs the Reynolds number of the flight.

    python3 tools/c107_booster_table.py            (writes data/reference/c107/booster/superheavy_table.json)
"""
import json
import math
from pathlib import Path

import numpy as np

import c107_booster as booster
import c107_booster_ends as last
import c107_booster_shapes as shapes
from c107_booster_run import FOLDER, plain

MACHS = (0.3, 0.5, 0.65, 0.8, 0.85, 0.9, 0.95, 1.0, 1.1, 1.2, 1.6, 2.0, 2.25, 2.5, 3.0, 4.0, 5.0)
FACING = 45.0                   # deg from the windward or leeward line: the fin takes the wider range
SLOW = 0.4                      # Mach number: below it the axial force of Mach 0.4 to 0.6 is used on [analog, ruling 84]
AXIAL_ANGLE = 10.0              # deg from tail-first flight: end of the first table of the axial force
AXIAL_CELLS = {(10.0, 20.0): (9.0, 21.0), (20.0, 30.0): (19.0, 33.0)}      # deg: cell of the output: angles of the points it takes (ruling 97)
AXIAL_LABEL = '【類比】【推導】同一類外形（固體助推器），馬赫 1.2 以下只有 V 一份，沒有平頭圓柱的檢查；最多「未驗證」'


def near_axis(axial, mach):
    """(least, main, most) C_A on the area of the cylinder: least and most of the measured Mach numbers on both sides, main value between them."""
    machs = sorted(axial)
    if 0.0 <= mach < SLOW - booster.SAME:
        near = [axial[m] for m in machs if m <= 0.6 + booster.SAME]
        return min(v[0] for v in near) * math.sqrt(1 - SLOW**2), axial[machs[0]][1], max(v[2] for v in near)
    if not machs[0] - booster.SAME <= mach <= machs[-1] + booster.SAME:
        raise ValueError(f'no measured axial force at Mach {mach}')
    sides = sorted(booster.neighbours(mach, machs))
    below, above = max(m for m in machs if m <= mach + booster.SAME), min(m for m in machs if m >= mach - booster.SAME)
    part = 0.0 if above == below else (mach - below) / (above - below)
    return min(axial[m][0] for m in sides), axial[below][1] + part * (axial[above][1] - axial[below][1]), max(axial[m][2] for m in sides)


def axial_cells(sets):
    """{None: table of 0 to 10 deg, cell of the output: table of that cell}."""
    return {None: booster.axial(sets), **{cell: booster.axial(sets, taken) for cell, taken in AXIAL_CELLS.items()}}


def axial_range(cells, mach, angle):
    """(least, main, most) C_A at 0 to 30 deg from tail-first flight (ruling 97). Beyond 10 deg the main value and the most are those of the cell, the least is
    that of 0 to 10 deg times cos^2: only the part of the dynamic pressure along the body presses on the flat end. The measurements end at 31 to 33 deg."""
    angle = abs(angle)
    near = near_axis(cells[None], mach)
    if angle <= AXIAL_ANGLE:
        return near
    here = [near_axis(cells[cell], mach) for cell in AXIAL_CELLS if cell[0] - booster.SAME <= angle <= cell[1] + booster.SAME]
    if not here:
        raise ValueError(f'{angle} deg: the axial force is given up to 30 deg')
    return near[0] * math.cos(math.radians(angle))**2, max(v[1] for v in here), max(v[2] for v in here)


def faces_the_flow(azimuth):
    """Is a fin `azimuth` deg away from the windward line within 45 deg of the windward or the leeward line?"""
    away = abs((azimuth + 180.0) % 360.0 - 180.0)
    return min(away, 180.0 - away) <= FACING + booster.SAME


def facing_cell(points, reading, with_body):
    """k of fins 2 and 4 of G3 over all angles, as `booster.fin_station` makes it for the side fins, negative values kept."""
    fin, found = shapes.FINS['G3'], []
    for p in points:
        whole = booster.lattice(fin, p['alpha'], 0.0, with_body)
        k, error = p['cn'] / whole, booster.STATED_AS * reading / abs(whole)
        found += [(k - error) / (fin['share'] if k < error else 1.0), (k + error) / fin['share']]
    k, own = (min(found), max(found)), booster.frame_factor(fin, 2.5)
    return {'k': k, 'part': (k[0] / own, k[1] / own), 'upright': k[0] / booster.frame_factor(on_its_side(fin), 2.5)}


def on_its_side(fin):
    """The windward and leeward fins meet the flow along their height: width and height change places (ruling 84)."""
    return {**fin, 'width': fin['height'], 'height': fin['width']}


def fin_k(stations, cell, dip, mach, angle, facing, size='main'):
    """(least k, most k, measured?) of one fin of the booster; `angle`: |angle of the air + deflection|, at most 30 deg."""
    if angle > booster.ANGLE_TOP:
        raise ValueError(f'{angle} deg: beyond 30 deg the fins are not covered')
    fin = shapes.BOOSTER_FINS[size]
    if not facing:
        return booster.fin_range(stations, mach, angle, dip, fin)
    top = booster.frame_factor(fin, mach)
    low, high = booster.moved(cell, top)
    return min(0.0, low, cell['part'][1] * top, cell['upright'] * booster.frame_factor(on_its_side(fin), mach)), max(top, high), abs(mach - 2.5) < booster.SAME


def fin_force(k, alpha, deflection, with_body, size='main'):
    """(least, most) C_N of one fin on the area of the cylinder."""
    whole = booster.lattice(shapes.BOOSTER_FINS[size], alpha, deflection, with_body)
    return tuple(sorted((k[0] * whole, k[1] * whole)))


def landing_burn(normal, moment, axial):
    """The three cases of the landing burn; all have to pass. The third is a sensitivity, not a prediction."""
    return {'as without jets': (normal, moment, axial), 'none': (0.0, 0.0, 0.0), 'turned round, no axial force': (-normal, -moment, 0.0)}


def body_part():
    found = json.loads((FOLDER / 'ends_result.json').read_text())
    steps = {'0.6-1.2': 1.0, 'above 1.2, below 1.9': 1.5, '1.9-3.48': 2.5}
    return {'rule': 'c107_booster_ends.superheavy: eight cases, all have to agree; conclusions that rest on a report-only Mach number are report only',
            'ratios': found['released'], 'centre moved by, body lengths': found['largest shift'], 'standing': {name: last.standing(m) for name, m in steps.items()}}


def table():
    readings = json.loads((FOLDER / 'points.json').read_text())
    faces = json.loads((FOLDER / 'g3_fins_2_4.json').read_text())
    cells, dip = axial_cells(readings['body']), readings['G4']['dip']
    axial = cells[None]
    fins = {}
    for with_body in (True, False):
        stations = {}
        for group, points in readings['fins'].items():
            stations.update(booster.fin_station(group, points, with_body)[0])
        cell = facing_cell(faces['points'], faces['reading'], with_body)
        fins['upwash of the body' if with_body else 'no upwash'] = {
            name: {size: {m: {f'{part[0]:g}-{part[1]:g}': fin_k(stations, cell, dip, m, sum(part) / 2, facing, size) for part in booster.FIN_ANGLES} for m in MACHS}
                   for size in shapes.BOOSTER_FINS}
            for name, facing in (('side', False), ('windward or leeward', True))}
    return {
        'note': 'Super Heavy V3 tail first, engines off. NOT VALIDATED. Angles are away from tail-first flight. Coefficients on the area of the cylinder, 63.6 m2.',
        'flags': ['body: ends of an analog at Mach 0.6 to 3.48 only; every Mach number carries its own standing',
                  'one shape: V, W and X are the same solid rocket booster', 'fins: sizes are photo estimates', 'fins: axial force stands apart in fin_axial_result.json and has to be added; without it drag and trim are too small',
                  'fins: G3 and G4 are second hand', 'no hinge moment', 'fins and body do not influence each other apart from the upwash'],
        'body': body_part(),
        'axial': {'rule': 'least and most of the measured Mach numbers on both sides, main value interpolated; 0 to 10 deg; none above Mach 4.96',
                  'least, main, most': axial, 'below Mach 0.4': axial_range(cells, 0.0, 0.0),
                  'below Mach 0.4, rule': 'analog and derived: main value of Mach 0.4, most of Mach 0.4 to 0.6, least of them times sqrt(1 - 0.4^2); Reynolds number, ground and tower not included',
                  'beyond 10 deg, rule': 'main and most of the cell, least = that of 0 to 10 deg x cos^2 angle; at 20 deg the wider cell; below Mach 0.4 main of Mach 0.4 and most of Mach 0.4 to 0.6; '
                                         'the main value jumps at 10 and 20 deg because it is a mean over a cell: conclusions rest on the ends; error beyond 30 deg',
                  'beyond 10 deg, label': AXIAL_LABEL,
                  'beyond 10 deg': {f'{c[0]:g}-{c[1]:g}': {m: {'main': v[1], 'most': v[2]} for m, v in cells[c].items()} for c in AXIAL_CELLS},
                  'sensitivity beyond 30 deg, below Mach 0.4': {'most': axial_range(cells, 0.0, 30.0)[2], 'rule': 'the most of superheavy_slow.json is lower because it is on the area of the flat end: C135 runs this one too if it flies there; another conclusion: cannot tell'}},
        'fins': {'rule': 'C_N of one fin = k sin(2 (u angle + deflection)) b h / S, u: upwash factor or 1, k and u of the same case; the band is that of |angle + deflection|; '
                         'run both cases, both ends of k and all three sizes; above 30 deg: error',
                 'windward or leeward': 'fins within 45 deg of the windward or leeward line, decided at every step from the direction of the flow; measured at Mach 2.5 only, '
                                        'the same ratios at other Mach numbers [analog]',
                 'station': shapes.FIN_STATION, 'count': shapes.FIN_COUNT,
                 'sizes': {n: {**{k: f[k] for k in ('width', 'height', 'chord')}, 'upwash factor': booster.upwash(f), 'b h / S': f['width'] * f['height'] / f['area']}
                           for n, f in shapes.BOOSTER_FINS.items()},
                 'k: least, most, measured?': fins},
        'landing burn': {'rule': 'C135 runs all three; one that fails: report only. The third is a sensitivity, not a prediction',
                         'factors on normal force, moment, axial force': landing_burn(1.0, 1.0, 1.0)}}


def check():
    axial = {0.4: (1.0, 2.0, 3.0), 0.8: (0.5, 3.0, 5.0), 1.2: (2.0, 4.0, 4.5)}
    first = {None: axial, **dict.fromkeys(AXIAL_CELLS, axial)}
    assert axial_range(first, 0.6, 0.0) == (0.5, 2.5, 5.0) and axial_range(first, 0.8, 5.0) == (0.5, 3.0, 5.0) and axial_range(first, 1.2, 0.0) == (0.5, 4.0, 5.0)
    slow = {0.4: (1.0, 2.0, 3.0), 0.5: (0.9, 2.1, 3.5), 0.6: (1.1, 2.2, 3.1), 0.9: (0.1, 9.0, 9.0)}
    assert np.allclose(axial_range({None: slow}, 0.1, 0.0), (0.9 * math.sqrt(0.84), 2.0, 3.5)) and axial_range({None: slow}, 0.4, 0.0)[1] == 2.0
    for mach, angle in ((-0.1, 0.0), (1.3, 0.0), (0.8, 30.1), (0.3, 31.0), (1.3, 15.0)):
        try:
            axial_range(first, mach, angle)
        except ValueError:
            continue
        raise AssertionError((mach, angle))
    real = axial_cells(json.loads((FOLDER / 'points.json').read_text())['body'])
    for mach, at15, at30 in ((0.2, (0.346, 0.785, 1.976), (0.278, 0.930, 2.130)), (0.5, (0.377, 0.798, 1.976), (0.303, 0.942, 2.130)),
                             (1.0, (0.495, 1.025, 2.676), (0.398, 1.155, 2.752)), (2.5, (1.090, 1.413, 2.776), (0.876, 1.558, 2.948))):        # ruling 97, by another program
        assert np.allclose(axial_range(real, mach, 15.0), at15, atol=6e-4) and np.allclose(axial_range(real, mach, 30.0), at30, atol=6e-4), (mach, axial_range(real, mach, 15.0), axial_range(real, mach, 30.0))
    assert axial_range(real, 1.0, 20.0)[2] == max(axial_range(real, 1.0, a)[2] for a in (19.0, 21.0)) and axial_range(real, 1.0, 10.0) == axial_range(real, 1.0, 0.0)
    assert [faces_the_flow(a) for a in (0, 45, 46, 90, 134, 135, 180, 225, 226, 270, 314, 315, -30, 390)] == [
        True, True, False, False, False, True, True, True, False, False, False, True, True, True]
    fin = shapes.FINS['G3']
    fake = [{'alpha': a, 'cn': k * booster.lattice(fin, a)} for k in (0.6, -0.3) for a in (4.0, 12.0, 20.0)]
    cell = facing_cell(fake, 0.0, True)
    assert math.isclose(cell['k'][0], -0.3 / fin['share']) and math.isclose(cell['k'][1], 0.6 / fin['share'])
    low, high, measured = fin_k({}, cell, None, 2.5, 10.0, True)
    top = booster.frame_factor(shapes.BOOSTER_FINS['main'], 2.5)
    along = cell['upright'] * booster.frame_factor(on_its_side(shapes.BOOSTER_FINS['main']), 2.5)
    assert math.isclose(low, min(along, cell['part'][0] * top)) and along < cell['part'][0] * top and high == top and measured and not fin_k({}, cell, None, 0.9, 10.0, True)[2]
    assert fin_k({}, facing_cell(fake[:3], 0.0, True), None, 2.5, 10.0, True)[0] == 0.0
    assert fin_force((-0.2, 1.0), -5.0, 0.0, True)[0] < 0 < fin_force((-0.2, 1.0), -5.0, 0.0, True)[1]
    assert landing_burn(2.0, -3.0, 5.0)['turned round, no axial force'] == (-2.0, 3.0, 0.0)


if __name__ == '__main__':
    check()
    target = FOLDER / 'superheavy_table.json'
    target.write_text(json.dumps(plain(table()), indent=1, ensure_ascii=False) + '\n')
    print(f'checks passed, written {target}')
