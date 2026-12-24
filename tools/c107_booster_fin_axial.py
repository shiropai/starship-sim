"""Axial force of the grid fins themselves, tail first (C107 part 2c, docs/findings/C107_2c_booster_method.md section 16, rulings 84 and 86).

    python3 tools/c107_booster_fin_axial.py --rehearsal     made-up numbers only
    python3 tools/c107_booster_fin_axial.py                 the one calculation: writes data/reference/c107/booster/fin_axial_result.json
    python3 tools/c107_booster_fin_axial.py --check         recomputes and compares

c_x: axial force of one fin / (dynamic pressure x width x height of its outline). Two layers: the outer ends (nothing, or the whole outline as a
solid plate across the stream) always have to be run; the inner ends are what G1 and G3 measured, an analog without a cross-check.
"""
import itertools
import json
import math
import sys
from pathlib import Path

import c107_booster as booster
import c107_booster_shapes as shapes
from c107_belly_compare import CLEAR
from c107_plates import STATIONS, plate

FOLDER = Path(__file__).resolve().parents[1] / 'data/reference/c107/booster'
READINGS, TARGET = FOLDER / 'fin_axial_points.json', FOLDER / 'fin_axial_result.json'
FINS_OF_A_MODEL, TOP_ALPHA = 4, 15.0
REPEATED = 0.01                 # G3: "repeatability within 1%", of either value of the difference (ARL-TR-2318, PDF p. 22)
WIDTH_G3 = 0.05 / 0.50          # reading of its width on the drawing
APART = 2.0                     # the two ways of G1 further apart than this: no inner ends at that Mach number
LABEL = '【類比】沒有交叉檢查'


def solid(fin, mach):
    """Upper end: the outline as a plate across the stream, the larger of both ways to count its aspect ratio."""
    ratio = fin['width'] / fin['height']
    return max(plate(a, min(mach, STATIONS[-1]), 90.0)[1] for a in (ratio, 1 / ratio))


def stations(readings):
    """[{group, way, mach, alpha, c_x, sigma}] from the readings."""
    out = []

    def add(group, way, mach, alpha, four, error):
        fin = shapes.FINS[group]
        scale = fin['area'] / (FINS_OF_A_MODEL * fin['width'] * fin['height'])
        width = abs(four) * WIDTH_G3 if group == 'G3' else 0.0
        out.append({'group': group, 'way': way, 'mach': mach, 'alpha': alpha, 'c_x': four * scale, 'sigma': math.hypot(error, width) * scale})
    for name, way, at in (('18', 'main balance', None), ('19', 'fin balances', 0.5), ('20', 'fin balances', 2.0)):
        found = readings['G1'][name]
        reading = max(booster.rms([p['second'] - p['first'] for p in found['points']]) / math.sqrt(2), found['symbol_radius'] / 2)
        for p in found['points']:
            mean = (p['first'] + p['second']) / 2
            add('G1', way, round(p['at'], 1) if at is None else at, 0.0 if at is None else p['at'], mean, reading)
    g3 = readings['G3']
    for p in g3['points']:
        if p['alpha'] <= TOP_ALPHA:
            error = math.hypot(REPEATED * p['body'], REPEATED * p['with_fins'], *(0.0 if printed else g3['symbol_radius'] / 2 for printed in p['printed']))
            add('G3', 'with fins less body', g3['mach'], p['alpha'], p['with_fins'] - p['body'], error)
    return out


def inner(points):
    """{Mach number: (least, most) c_x, or the reason why there is none}. Raises if a point clearly exceeds the solid plate."""
    out = {}
    for p in points:
        if p['c_x'] - CLEAR * p['sigma'] > solid(shapes.FINS[p['group']], p['mach']):
            raise ValueError(f'above the solid plate, the whole section stops: {p}')
    for mach in sorted({p['mach'] for p in points}):
        here = [p for p in points if p['mach'] == mach]
        ways = [sum(v) / len(v) for w in {(p['group'], p['way']) for p in here if p['group'] == 'G1'} for v in [[p['c_x'] for p in here if (p['group'], p['way']) == w]]]
        if any(p['c_x'] + CLEAR * p['sigma'] < 0 for p in here):
            out[mach] = 'clearly negative'
        elif len(ways) > 1 and (min(ways) <= 0 or max(ways) / min(ways) >= APART):
            out[mach] = 'the two ways of G1 disagree'
        else:
            out[mach] = (min(p['c_x'] - booster.STATED_AS * p['sigma'] for p in here), max(p['c_x'] + booster.STATED_AS * p['sigma'] for p in here))
    return out


def ends(measured, mach, size='main'):
    """{'outer': (0, solid plate), 'inner': (least, most) of the measured Mach numbers on both sides, or None}."""
    machs = sorted(measured)
    found = None
    if machs[0] - booster.SAME <= mach <= machs[-1] + booster.SAME:
        sides = [measured[m] for m in booster.neighbours(mach, machs)]
        if not any(isinstance(s, str) for s in sides):
            found = min(s[0] for s in sides), max(s[1] for s in sides)
    return {'outer': (0.0, solid(shapes.BOOSTER_FINS[size], mach)), 'inner': found}


def axial_force(pair, deflection=0.0, normal=0.0, size='main'):
    """(least, most) C_A of one fin on the area of the cylinder; `normal`: largest |C_N| of that fin on the same area."""
    fin = shapes.BOOSTER_FINS[size]
    share = fin['width'] * fin['height'] / fin['area']
    return pair[0] * share, pair[1] * share + abs(normal) * abs(math.sin(math.radians(deflection)))


def arm(size='main'):
    """Middle of the lattice from the axis of the body [m] (photo estimate)."""
    fin = shapes.BOOSTER_FINS[size]
    return (fin['inner'] + fin['outer']) / 2


def moments(pair, azimuths, size='main'):
    """Every combination of ends of the fins: [(turning about y, about z)], coefficients on area and diameter, axial force pushing towards -x on a
    fin at (y, z) = arm (cos, sin) of its azimuth in the roll position the body has. x forward: M = r x F, M_y = -z A, M_z = y A."""
    reach = arm(size) / shapes.BOOSTER_DIAMETER
    angles = [math.radians(a) for a in azimuths]
    return [(-reach * sum(f * math.sin(t) for f, t in zip(forces, angles)), reach * sum(f * math.cos(t) for f, t in zip(forces, angles)))
            for forces in itertools.product(pair, repeat=len(angles))]


def result(readings):
    points = stations(readings)
    measured = inner(points)
    machs = (0.3, *measured, 3.0, 4.0, 5.0)
    return {'note': 'c_x of one fin on the outline b h. NOT VALIDATED. Run the outer and the inner ends; only the same conclusion with both may be written, at most as unverified.',
            'label': LABEL, 'flags': ['cell size and web thickness of Super Heavy are unknown: the inner ends cannot stand alone',
                                      'G1 main balance: the report does not say whether base pressure was removed, may contain it', 'G3 is second hand; its width is read from a drawing',
                                      'above Mach 4.6 the solid plate of Mach 4.6 is used [extrapolated]', 'no engine jets, wake of the body, brackets, hot-staging ring or hinge moment'],
            'points': points, 'inner by Mach': {str(m): v for m, v in measured.items()},
            'Super Heavy': {size: {f'{m:g}': {'c_x': e, 'C_A of one fin': {k: v and axial_force(v, size=size) for k, v in e.items()}} for m in machs for e in [ends(measured, m, size)]}
                            for size in shapes.BOOSTER_FINS}, 'arm_m': {size: arm(size) for size in shapes.BOOSTER_FINS}}


def rounded(value):
    if isinstance(value, float):
        return round(value, 4)
    if isinstance(value, dict):
        return {k: rounded(v) for k, v in value.items()}
    return [rounded(v) for v in value] if isinstance(value, (list, tuple)) else value


def rehearsal():
    good = True

    def expect(name, holds):
        nonlocal good
        good &= bool(holds)
        print('ok ' if holds else 'NOT', name)

    def fake(main=0.12, fins=0.12, body=0.2, whole=0.45):
        point = lambda at, v: {'at': at, 'first': v, 'second': v}
        return {'G1': {'18': {'symbol_radius': 0.002, 'points': [point(m, main) for m in (0.5, 1.0, 2.0, 2.5)]},
                       **{k: {'symbol_radius': 0.002, 'points': [point(a, fins) for a in (-14.0, 0.0, 14.0)]} for k in ('19', '20')}},
                'G3': {'mach': 2.5, 'symbol_radius': 0.002, 'points': [{'alpha': a, 'body': body, 'with_fins': whole, 'printed': [True, True]} for a in (0, 10, 20)]}}

    def stops(readings):
        try:
            inner(stations(readings))
        except ValueError:
            return True
        return False
    base = inner(stations(fake()))
    one = 0.12 * shapes.FINS['G1']['area'] / (4 * 3.140 * 3.858)
    expect('G1 value comes back per fin and outline', base[1.0][0] < one < base[1.0][1] and base[1.0][1] - base[1.0][0] < 0.02)
    expect('20 deg is not used', len([p for p in stations(fake()) if p['group'] == 'G3']) == 2)
    expect('Mach 2.5 holds both shapes', base[2.5][0] < one < base[2.5][1] and base[2.5][1] > base[2.5][0] + 0.02)
    expect('above the solid plate: everything stops', stops(fake(main=0.12, fins=1.2)) and not stops(fake()))
    expect('two ways a factor of 2.5 apart: no inner ends there', isinstance(inner(stations(fake(main=0.3)))[0.5], str) and not isinstance(inner(stations(fake(main=0.3)))[1.0], str))
    expect('negative: no inner ends there', inner(stations(fake(body=0.45, whole=0.2)))[2.5] == 'clearly negative')
    expect('outside Mach 0.5 to 2.5: outer ends only', ends(base, 0.4)['inner'] is None and ends(base, 3.0)['inner'] is None and ends(base, 0.5)['inner'])
    both = {1.0: (0.2, 0.3), 2.0: (0.1, 0.5), 2.5: 'clearly negative'}
    expect('between two Mach numbers: least and most', ends(both, 1.5)['inner'] == (0.1, 0.5) and ends(both, 2.2)['inner'] is None)
    expect('outer ends start at zero and grow', ends(base, 1.0)['outer'][0] == 0.0 and ends(base, 1.0)['outer'][1] > 1.0)
    expect('deflection raises the upper end only', axial_force((0.1, 0.2), 30.0, 0.4)[0] == axial_force((0.1, 0.2))[0] and math.isclose(axial_force((0.1, 0.2), -30.0, 0.4)[1] - axial_force((0.1, 0.2))[1], 0.2))
    three = moments((1.0, 1.0), (0.0, 90.0, 180.0))
    expect('three equal fins: one fin remains', all(math.isclose(m[0], -arm() / 9.0) and abs(m[1]) < 1e-12 for m in three) and len(three) == 8)
    turned = moments((1.0, 1.0), (90.0, 180.0, 270.0))[0]
    expect('rolled by 90 deg the moment turns with the body', abs(turned[0]) < 1e-12 and math.isclose(turned[1], -arm() / 9.0))
    expect('unequal ends widen the moment', max(abs(m[1]) for m in moments((0.0, 1.0), (0.0, 90.0, 180.0))) > 0.7)
    print('all as expected' if good else 'NOT as expected')
    return good


if __name__ == '__main__':
    if '--rehearsal' in sys.argv:
        raise SystemExit(not rehearsal())
    found = rounded(result(json.loads(READINGS.read_text())))
    if '--check' in sys.argv:
        assert json.loads(TARGET.read_text()) == json.loads(json.dumps(found))
        print('same as the stored result')
    else:
        TARGET.write_text(json.dumps(found, indent=1, ensure_ascii=False) + '\n')
        print(json.dumps(found['inner by Mach'], indent=0))
