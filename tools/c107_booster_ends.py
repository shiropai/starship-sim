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
ANALOG = '【類比】'
FAILED_AT, SOUND_FROM = 1.2, 1.9                  # Mach numbers between which the band is report only (ruling 86)
NEAR = 7.0                      # deg: a straight line through the points this close to the axis
SLOPE_WITHIN, SLOPE_AT, SLOPE_POINTS = 10.0, 7.0, 5      # deg, deg: the slope near the axis against that of the ends (ruling 84)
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


def slopes(sets):
    """{(group, Mach number): slope of C_N per deg within SLOPE_WITHIN, its error, that of both ends, and what it says}. The intercept is free.
    Mach numbers without SLOPE_POINTS points, or with points on one side only, are left out."""
    out = {}
    for group, points in sets.items():
        errors = booster.errors_of(group, points)
        for mach in sorted({p['mach'] for p in points}):
            near = [(p['angle'], p['cn']) for p in points if p['mach'] == mach and abs(p['angle']) <= SLOPE_WITHIN]
            angles = np.array([a for a, _ in near])
            if len(near) < SLOPE_POINTS or not angles.min() < 0 < angles.max():
                continue
            slope = float(np.polyfit(*zip(*near), 1)[0])
            error = errors[mach] / float(np.sqrt(np.sum((angles - angles.mean())**2)))
            low, high = sorted(cn / SLOPE_AT for cn, _ in two_ends(shapes.MODELS[group], mach, SLOPE_AT).values())
            says = 'stop' if booster.outside(slope, (low, high)) and abs(booster.outside(slope, (low, high))) > booster.CLEAR * error else \
                'cannot tell' if booster.CLEAR * error > high - low else 'no contradiction'
            out[group, mach] = {'slope': slope, 'error': error, 'ends': (low, high), 'verdict': says, 'points': len(near)}
    return out


def lowest_checked(sets):
    """{(group, Mach number): least angle [deg] at which a point counted}; below it only the slope was checked, if that."""
    out = {}
    for group, points in sets.items():
        for row in booster.body_rows(group, points, two_ends):
            if row['ratio'] is not None and (row['clear'] or row['differs']):
                key = group, row['mach']
                out[key] = min(out.get(key, row['angle']), row['angle'])
    return out


def largest_shifts(sets):
    """{Mach band: largest distance of a measured centre of force outside the ends, body lengths}, every report."""
    out = {part: 0.0 for part in booster.BODY_BANDS}
    for group, points in sets.items():
        for row in booster.body_rows(group, points, two_ends):
            if row['shift'] is not None:
                out[row['band']] = max(out[row['band']], abs(row['shift']))
    return out


def released(results, single=None, slope=None):
    """{Mach band: (least, most ratio) or UNSUPPORTED}. Needs a usable check, and no report, seen or not, that stops, neither in the whole band nor
    at one of its Mach numbers (`single`, from by_mach) nor in its slope near the axis (`slope`, from slopes); every ratio widens."""
    out = {}
    for part in booster.BODY_BANDS:
        here = {g: v for (g, b), v in results.items() if b == part}
        checked = any(here.get(g, {}).get('verdict') == 'usable' for g in CHECKS)
        alone = [v for (_, mach), v in [*(single or {}).items(), *(slope or {}).items()] if band(mach, booster.BODY_BANDS) == part]
        bad = any(v['verdict'] in ('stop', 'unusable') for v in [*here.values(), *alone])
        ranges = [v['range'] for v in here.values() if 'range' in v]
        out[part] = (min(1.0, *(r[0] for r in ranges)), max(1.0, *(r[1] for r in ranges))) if checked and not bad else booster.UNSUPPORTED
    return out


def standing(mach):
    """What may be said about the body at this Mach number (ruling 86); goes with every output."""
    if not BANDS[0.0, 0.8][0] <= mach <= BANDS[1.2, 5.0][1]:
        raise ValueError(f'Mach {mach}: {booster.UNSUPPORTED}')
    if mach <= FAILED_AT:
        return {'report_only': False, 'at_most': '未驗證', 'label': ANALOG + '同一類外形、同一個風洞、沒看過的資料檢查過；沒有平頭圓柱的檢查'}
    if mach < SOUND_FROM:
        return {'report_only': True, 'at_most': '只報告', 'label': '模型在馬赫 1.5 比量測低，沒有通過'}
    return {'report_only': False, 'at_most': '未驗證', 'label': ANALOG + '誤差若取小，規則會因為馬赫 1.5 而不放行整段；馬赫 1.9 以上各自都沒有停'}


def superheavy(ranges, shifts, reynolds_per_m, mach, angle):
    """Eight (C_N, x from the engine end) of the plain cylinder of Super Heavy: the force of the engine end none or whole, with the low or the high
    crossflow drag, widened by the ratios, and the centre moved by the largest measured shift either way. The two ends alone do not hold the
    largest and the least moment (ruling 84). Run all eight; different conclusions: report only. Give `standing(mach)` with the result."""
    allowed = [ranges[part] for part, (low, high) in BANDS.items() if low <= mach <= high and part[0] < mach <= part[1]]
    if not allowed or allowed[0] == booster.UNSUPPORTED or not 0.0 <= angle <= booster.ANGLE_TOP:
        raise ValueError(f'Mach {mach}, {angle} deg: {booster.UNSUPPORTED}')
    model = {'body': shapes.BOOSTER, 'reynolds': {mach: reynolds_per_m * shapes.BOOSTER_DIAMETER}}
    ends, (least, most) = two_ends(model, mach, angle), allowed[0]
    whole, centre = ends['high']
    middle, length = shapes.BOOSTER['x_plan'], shapes.BOOSTER['length']
    high_side = whole * centre / middle
    move = shifts[band(mach, booster.BODY_BANDS)] * length
    return eight(whole - high_side, (ends['low'][0], high_side), (least, most), move)


def eight(face, sides, ratios, move):
    """{case: (C_N, x from the engine end)}: `face` none or whole, `sides` least or most, times the ratios, the centre moved by `move` metres either way."""
    middle, out = shapes.BOOSTER['x_plan'], {}
    for face_name, end in (('no engine end', 0.0), ('whole engine end', face * ratios[1])):
        for side_name, side in (('low crossflow', sides[0] * ratios[0]), ('high crossflow', sides[1] * ratios[1])):
            total = end + side
            for way in (-1, 1):
                out[face_name, side_name, way] = total, (side * middle / total if total else middle) + way * move
    return out
