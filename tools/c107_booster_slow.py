"""Body of Super Heavy below Mach 0.6 (C107 part 2c, section 17 of docs/findings/C107_2c_booster_method.md, ruling 90). NOT VALIDATED: nothing was measured
at these Reynolds numbers.

    python3 tools/c107_booster_slow.py [--check]      writes data/reference/c107/booster/superheavy_slow.json

Angles are away from tail-first flight. Up to 30 deg: the eight cases of `c107_booster_ends.superheavy`, with the crossflow drag of every Reynolds
number instead of that of the flight. From 30 to 180 deg, below Mach 0.4 only: physical upper limits, six cases. C_N, C_A on the area of the cylinder.
"""
import functools
import json
import math
import sys

import numpy as np

import c107_ascent_formula as formula
import c107_booster as booster
import c107_booster_ends as last
import c107_booster_shapes as shapes
import c107_plates as plates
from c107_booster_ends_result import FOLDER, rounded

TARGET = FOLDER / 'superheavy_slow.json'
TOP, STEEP_TOP = 0.6, 0.4       # Mach: below TOP this module, up to STEEP_TOP also beyond 30 deg
BORROWED = '0.8-1.2'            # band whose ratios and shift widen everything here (ruling 90); its own band widens nothing
DISC = 4 / math.pi              # aspect ratio of the round end face
REYNOLDS = np.logspace(4.0, 9.0, 101)       # across the body, on the diameter: more than the whole of figure 2 of the method
LABEL = '【類比】【推導】雷諾數比量測高一個數量級以上，沒有檢查'
STEEP_LABEL = '物理上限，不是預測；' + LABEL
MACHS, ANGLES = (0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.59), (0.0, 2.0, 5.0, 7.5, 10.0, 15.0, 20.0, 25.0, 30.0)
STEEP_ANGLES = (30.001, 35.0, 40.0, 45.0, 50.0, 55.0, 60.0, 65.0, 70.0, 75.0, 80.0, 85.0, 88.0, 90.0)


@functools.lru_cache(maxsize=1)
def widening():
    found = json.loads((FOLDER / 'ends_result.json').read_text())
    return tuple(found['released'][BORROWED]), found['largest shift'][BORROWED]


def refuse(mach, angle):
    if not (0.0 <= mach < TOP and 0.0 <= angle <= 180.0) or angle > booster.ANGLE_TOP and mach > STEEP_TOP:
        raise ValueError(f'Mach {mach}, {angle} deg: not covered below Mach {TOP}')


def sides(mach, angle):
    """((least, most) C_N of the crossflow over every Reynolds number, C_N of the whole engine end), up to 30 deg."""
    across = max(math.sin(math.radians(angle)), 1e-9)
    found = [last.two_ends({'body': shapes.BOOSTER, 'reynolds': {mach: re / across}}, mach, angle) for re in REYNOLDS]
    high = [f['high'][0] * f['high'][1] / shapes.BOOSTER['x_plan'] for f in found]
    return (min(f['low'][0] for f in found), max(high)), found[0]['high'][0] - high[0]


def shallow(mach, angle):
    """Eight (C_N, x from the engine end); all have to agree."""
    refuse(mach, angle)
    if angle > booster.ANGLE_TOP:
        raise ValueError(f'{angle} deg: the limits of `steep` hold here')
    ratios, shift = widening()
    side, face = sides(mach, angle)
    return last.eight(face, side, ratios, shift * shapes.BOOSTER['length'])


def highest_drag(mach, angle):
    across = math.sin(math.radians(angle))
    return max(formula.drag(mach * across, math.log10(re))[1] for re in REYNOLDS)


def crossflow_limit(mach, angle):
    """Most C_N of the side of the body: highest drag of an endless cylinder on the area seen from the side, widened as below 30 deg."""
    return widening()[0][1] * highest_drag(mach, angle) * shapes.BOOSTER['plan'] / shapes.BOOSTER['area'] * math.sin(math.radians(angle))**2


def steep(mach, angle):
    """Six (C_N, x from the engine end, C_A); C_A positive pushes from the engine end to the nose end. The force across the body lies between 0 and
    the limit and anywhere on the body; that of the end face in the wind is allowed along and across the body, in full in both."""
    refuse(mach, angle)
    if angle < booster.ANGLE_TOP or mach > STEEP_TOP:
        raise ValueError(f'Mach {mach}, {angle} deg: the limits hold from 30 deg and up to Mach {STEEP_TOP}')
    face = plates.plate(DISC, mach, abs(90.0 - angle))[1]
    across, along = crossflow_limit(mach, angle) + face, face if angle <= 90.0 else -face
    length = shapes.BOOSTER['length']
    return {(name, end): (cn, x, ca) for end, ca in (('no axial force', 0.0), ('whole axial force', along))
            for name, cn, x in (('none', 0.0, length / 2), ('whole at the engine end', across, 0.0), ('whole at the nose end', across, length))}


def side_sensitivity(mach, angle):
    """C_Y of a one-sided wake, either way, anywhere on the body: as large as the most crossflow force. Listed; if it changes what C135 concludes, C135 says so."""
    refuse(mach, angle)
    limit = widening()[0][1] * sides(mach, angle)[0][1] if angle <= booster.ANGLE_TOP else crossflow_limit(mach, angle)
    return -limit, limit


def standing(mach, angle):
    refuse(mach, angle)
    return {'report_only': False, 'at_most': '未驗證', 'label': LABEL if angle <= booster.ANGLE_TOP else STEEP_LABEL}


def table():
    ratios, shift = widening()
    row = lambda cases: {', '.join(map(str, name)): value for name, value in cases.items()}
    return rounded({
        'note': 'Super Heavy V3 below Mach 0.6, engines off. NOT VALIDATED. Angles are away from tail-first flight. Coefficients on 63.6 m2, stations in m from the engine end.',
        'ratios': ratios, 'centre moved by, body lengths': shift, 'borrowed from Mach': BORROWED,
        'not included': ['side force of a one-sided wake (listed as a sensitivity)', 'shedding', 'tower and ground', 'jets', 'effect of the grid fins on the body'],
        'up to 30 deg': {'label': LABEL, 'cases': 'C_N, station', 'rows': [{'mach': m, 'angle': a, 'side force': side_sensitivity(m, a), 'cases': row(shallow(m, a))} for m in MACHS for a in ANGLES]},
        'beyond 30 deg, up to Mach 0.4': {'label': STEEP_LABEL, 'cases': 'C_N, station, C_A; beyond 90 deg: C_N the same at 180 deg - angle, C_A with the other sign',
                                         'rows': [{'mach': m, 'angle': round(a), 'side force': side_sensitivity(m, a), 'cases': row(steep(m, a))} for m in MACHS if m <= STEEP_TOP for a in STEEP_ANGLES]}})


if __name__ == '__main__':
    text = json.dumps(table(), indent=1, ensure_ascii=False) + '\n'
    if sys.argv[1:] == ['--check']:
        raise SystemExit(0 if TARGET.read_text() == text else 'the stored table is not what the program gives')
    TARGET.write_text(text)
