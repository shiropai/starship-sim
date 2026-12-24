"""Last method for the body of the booster, tail first (C107 part 2c, ruling 80 section 4): the force of the engine end lies between two physical
limits instead of being chosen.

    low end     none: the flow leaves the sharp edge of the flat face; the side carries the low crossflow drag
    high end    the whole slender-body value on the area of the face, acting there (x = 0); the side carries the high crossflow drag

V, W and X had been seen when the idea came up: they only widen the range. S, C6 and C8 check it. Rules: docs/findings/C107_2c_booster_method.md section 14.
"""
import math

import numpy as np

import c107_booster as booster
import c107_booster_shapes as shapes
from c107_belly_compare import band, verdict

SEEN, CHECKS = ('V', 'W', 'X'), ('S', 'C6', 'C8')
BANDS = {(0.0, 0.8): (0.6, 0.8), (0.8, 1.2): (0.8, 1.2), (1.2, 5.0): (1.2, 3.48)}    # band of the verdicts: Mach numbers it may be given out for
NEAR = 7.0                      # deg: a straight line through the points this close to the axis
FAR_APART = 2.0                 # ends further apart: "no contradiction", never "agrees"


def two_ends(model, mach, angle):
    """{end: (C_N, x of its centre from the engine end)}."""
    shape, a = model['body'], math.radians(angle)
    potential = shape['base'] / shape['area'] * math.sin(2 * a) * math.cos(a / 2)
    face = potential * math.pi * shape['profile'][0][1]**2 / shape['base']
    side = {name: cn - potential for name, (cn, _) in booster.body(model, mach, angle).items()}
    total = side['high'] + face
    return {'low': (side['low'], shape['x_plan']), 'high': (total, side['high'] * shape['x_plan'] / total if total else 0.0)}


def cylinder_errors(curves, reading):
    """Error of C_N of a report that states none: a cylinder on the axis has no force, so what a straight line through the points within NEAR
    leaves at 0 deg is an error. Root mean square over all curves [(angle, C_N), ...], with the reading error in quadrature."""
    left = []
    for curve in curves:
        near = [(a, cn) for a, cn in curve if abs(a) <= NEAR]
        if len(near) >= 3:
            left.append(float(np.polyfit(*zip(*near), 1)[1]))
    if not left:
        raise ValueError('no curve with 3 points near the axis')
    return math.hypot(booster.rms(left), reading)


def judged(sets):
    """{(group, Mach band): verdict} of the two ends."""
    return booster.body_verdicts(sets, two_ends)


def by_mach(sets):
    """{(group, Mach number): verdict}: a band may not hide a Mach number that stops behind one that fits."""
    out = {}
    for group, points in sets.items():
        rows = booster.body_rows(group, points, two_ends)
        for mach in sorted({r['mach'] for r in rows}):
            out[group, mach] = verdict([r for r in rows if r['mach'] == mach])
    return out


def released(results, single=None):
    """{Mach band: (least, most ratio) or UNSUPPORTED}. Needs a usable check, and no report, seen or not, that stops, neither in the whole band nor
    at one of its Mach numbers (`single`, from by_mach); every ratio widens."""
    out = {}
    for part in booster.BODY_BANDS:
        here = {g: v for (g, b), v in results.items() if b == part}
        checked = any(here.get(g, {}).get('verdict') == 'usable' for g in CHECKS)
        alone = [v for (_, mach), v in (single or {}).items() if band(mach, booster.BODY_BANDS) == part]
        bad = any(v['verdict'] in ('stop', 'unusable') for v in [*here.values(), *alone])
        ranges = [v['range'] for v in here.values() if 'range' in v]
        out[part] = (min(1.0, *(r[0] for r in ranges)), max(1.0, *(r[1] for r in ranges))) if checked and not bad else booster.UNSUPPORTED
    return out


def superheavy(ranges, reynolds_per_m, mach, angle):
    """{end: (C_N, x from the engine end)} of the plain cylinder of Super Heavy, widened. Run both ends; different conclusions: report only."""
    allowed = [ranges[part] for part, (low, high) in BANDS.items() if low <= mach <= high and part[0] < mach <= part[1]]
    if not allowed or allowed[0] == booster.UNSUPPORTED or not 0.0 <= angle <= booster.ANGLE_TOP:
        raise ValueError(f'Mach {mach}, {angle} deg: {booster.UNSUPPORTED}')
    model = {'body': shapes.BOOSTER, 'reynolds': {mach: reynolds_per_m * shapes.BOOSTER_DIAMETER}}
    ends, (least, most) = two_ends(model, mach, angle), allowed[0]
    return {'low': (ends['low'][0] * least, ends['low'][1]), 'high': (ends['high'][0] * most, ends['high'][1])}
