"""C107 part 2d: normal force and its centre for the full stack in the ascent, with the limits of ruling 74.

  python3 tools/c107_ascent_starship.py OUTPUT     writes data/reference/c107/ascent/starship_table.json

Not validated: the formula did not pass its stop rule and the limits are set by the measurements. No grid fins. Coefficients on the
area of the 9 m circle, stations in metres above the base of the booster. The increments of the flaps are stored apart from the body.
"""
import functools
import json
import math
import os
import sys

import yaml

import c107_ascent as ascent
import c107_ascent_formula as formula
import c107_ascent_limits as limits
import c107_ascent_shapes as shapes
from c107_cross_section import added_mass

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
MACHS = (0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.35, 1.5, 1.75, 2.0, 2.5, 2.86, 3.5, 4.0, 4.5, 5.0)
ALPHAS = (0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 7.5, 10.0, 12.5, 15.0)
SLOW_MACHS, SLOW_ALPHAS = (0.1, 0.2, 0.3), (5.0, 10.0, 15.0, 30.0, 45.0, 60.0, 75.0, 90.0)
CROSSFLOW_RE = tuple(10**(5 + 0.1 * i) for i in range(31))  # 1e5 to 1e8: the whole ascent; the low end is the least of it
NOSES = {'one': (12.0, 1.3), 'two': (10.9, 0.8)}   # length, tip radius [m] (docs/findings/C107_2d_second_method.md, section 1.3)
FLAP_ANGLES, PLANES = (90.0, 45.0, 0.0), ('pitch', 'yaw')
SMALL_STEP = 0.1  # deg, for derivatives at zero angle


@functools.lru_cache(maxsize=1)
def dimensions():
    with open(os.path.join(ROOT, 'data/models/dimensions.yaml')) as f:
        d = yaml.safe_load(f)
    size = {k: v['value'] for k, v in d['dimensions'].items() if 'value' in v}
    return size, d['flap_root_lines']


def blunted_ogive(length, tip, radius, n=200):
    """Sphere of radius `tip`, circular arc tangent to it and to the barrel at x = length."""
    # arc centre (length, radius - big); it touches the sphere centred at (tip, 0) from outside in: distance = big - tip
    run = length - tip
    big = (run**2 + radius**2 - tip**2) / (2 * (radius - tip))
    turn = math.atan2(big - radius, run)  # direction from the arc centre to the sphere centre, continued to the joint
    x_joint = tip - tip * math.cos(turn)
    sphere = [(tip - tip * math.cos(t), tip * math.sin(t)) for t in (turn * i / n for i in range(n + 1))]
    arc = [(x, math.sqrt(big**2 - (length - x)**2) + radius - big) for x in (x_joint + (length - x_joint) * i / n for i in range(1, n + 1))]
    return sphere + arc


def stack(nose):
    size, _ = dimensions()
    radius, height = size['ship.diameter'] / 2, size['super_heavy.height'] + size['ship.height']
    points = blunted_ogive(*NOSES[nose], radius)
    return formula.body(points + [(height, radius)], math.pi * radius**2, 2 * radius, pointed=False)


def lowest_and_highest(shape, mach, alpha):
    """{end: (C_N, x from the nose)}; the low end is the least over every crossflow Reynolds number of the ascent."""
    s = abs(math.sin(math.radians(alpha)))
    if s == 0.0:
        return formula.body_loads(shape, mach, alpha, 1e7)
    every = [formula.body_loads(shape, mach, alpha, re / s) for re in CROSSFLOW_RE]
    return {'low': min((e['low'] for e in every), key=lambda v: v[0]), 'high': max((e['high'] for e in every), key=lambda v: v[0])}


def body_entry(shape, table, mach, alpha):
    """Calculated values and limits of the bare body at one Mach number and angle, both ends apart. At zero angle C_N is per radian."""
    out = {}
    for end, (cn, x) in lowest_and_highest(shape, mach, alpha).items():
        value = formula.at_zero(shape, mach)[0] if alpha == 0.0 else cn
        r, s = limits.at(table, end, 'CN', mach, alpha), limits.at(table, end, 'CP', mach, alpha)
        length = shape['length']
        fore, aft = limits.centre(x / length, s)
        cn_low, cn_high = limits.coefficient(value, r)
        out[end] = {'C_N': value, 'C_N limits': (cn_low, cn_high), 'station': length - x, 'station limits': (length * (1 - aft), length * (1 - fore)),
                    **({} if alpha == 0.0 else {'C_N limits with the zero offset': limits.coefficient(value, r, limits.ZERO_OFFSET)}),
                    'set by': {'C_N upper': r[2], 'C_N lower': r[3], 'centre rearmost': s[2], 'centre foremost': s[3]}}
    return out


# Flaps ----------------------------------------------------------------------------------------------------------------------------------

def nose_radius(x, nose):
    points = blunted_ogive(*NOSES[nose], dimensions()[0]['ship.diameter'] / 2)
    return next((a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]) for a, b in zip(points, points[1:]) if a[0] <= x <= b[0]), points[-1][1])


def flap_cases(which):
    """Every measured geometry of a pair of flaps: root chord and local radius at both ends, hinge lines, and the axis on the surface."""
    size, lines = dimensions()
    line = lines[which]
    base = size['super_heavy.height'] + line['x_from_base_m']['lower_end']
    pairs = [(p['phi_deg'], p['standoff_m']) for p in line['pairs'].values()]
    pairs.append((line['pairs']['nominal']['phi_deg'], 0.0))
    if which == 'aft':
        radii = [size['ship.diameter'] / 2]
    else:
        radii = [nose_radius(size['ship.height'] - line['x_from_base_m']['lower_end'], n) for n in NOSES]
    for top in line['x_from_base_m']['upper_end']:
        for radius in radii:
            for phi, stand_off in dict.fromkeys(pairs):
                yield {'radius': radius, 'span': size[f'ship.{which}_flap_span'], 'chord': top - line['x_from_base_m']['lower_end'],
                       'tip': size[f'ship.{which}_flap_tip'], 'base': base, 'phi': phi, 'stand_off': stand_off}


def wing_of(case):
    return {'radius': case['radius'], 'span': case['span'], 'chord': case['chord'], 'panels': (case['chord'] + case['tip']) * case['span']}


def open_mass(radius, span):
    s = radius + span
    return math.pi * (s**2 - 2 * radius**2 + radius**4 / s**2)


@functools.lru_cache(maxsize=None)
def mass_share(radius, span, phi, stand_off, angle, sealed):
    """Added mass of the turned flaps over that of plates straight out from the body, (pitch, yaw)."""
    circle = math.pi * radius**2
    both = added_mass(radius, phi, stand_off, angle, span - stand_off, sealed=sealed)
    return tuple(max(m - circle, 0.0) / open_mass(radius, span) for m in both)


def across(case, angle, plane):
    """Share of the plate seen by the crossflow: its length across the flow over the full span."""
    phi, a = math.radians(case['phi']), math.radians(angle)
    y, z = math.sin(phi) * math.sin(a) - math.cos(phi) * math.cos(a), math.cos(phi) * math.sin(a) + math.sin(phi) * math.cos(a)
    return abs(y if plane == 'pitch' else z)


def flap_loads(case, area, fineness, mach, alpha, angle, plane, sealed):
    """{end: added C_N}. Straight out, in pitch: the wing formula compared with set O. Otherwise its potential term is scaled by the added
    mass (ruling 64), and the crossflow term has two ends: nothing, and the section with a wing on the projected plate."""
    wing = wing_of(case)
    shape = {'area': area, 'length': fineness, 'diameter': 1.0}
    every = [formula.wing_increment(shape, wing, mach, alpha, re / max(math.sin(math.radians(alpha)), 1e-9), formula.lifting_line_slope) for re in CROSSFLOW_RE]
    straight = {'low': min(e['low'] for e in every), 'high': max(e['high'] for e in every)}
    if angle == 90.0 and plane == 'pitch' and sealed:
        return straight
    a = math.radians(alpha)
    potential = potential_term(wing, area, mach, alpha)
    share = mass_share(case['radius'], case['span'], case['phi'], case['stand_off'], angle, sealed)[PLANES.index(plane)]
    covered = 2 * wing['radius'] * wing['chord']
    seen = across(case, angle, plane)
    drag_low = min(formula.drag(mach * math.sin(a), math.log10(re))[0] for re in CROSSFLOW_RE)
    square = formula.eta(mach * math.sin(a), fineness) * math.sin(a)**2 / area
    return {'low': potential * share, 'high': potential * share + square * ((formula.WINGED_DRAG - drag_low) * covered + formula.WINGED_DRAG * wing['panels'] * seen)}


def potential_term(wing, area, mach, alpha):
    aspect = (2 * wing['span'])**2 / wing['panels']
    tip = wing['panels'] / wing['span'] - wing['chord']
    sweep = math.degrees(math.atan2(wing['chord'] - tip, 2 * wing['span']))
    factor = (1 + wing['radius'] / (wing['radius'] + wing['span']))**2
    return factor * formula.lifting_line_slope(aspect, mach, sweep) * wing['panels'] / area * math.sin(2 * math.radians(alpha)) / 2


def flap_stations(case):
    """(foremost, rearmost) height of the force above the booster base: where slender-body theory puts it, along the leading edge as the span
    grows, and the centroid of the plates."""
    taper, span, r, n = case['chord'] - case['tip'], case['span'], case['radius'], 400
    masses = [open_mass(r, span * i / n) for i in range(n + 1)]
    back = sum((b - a) * (i + 0.5) / n for i, (a, b) in enumerate(zip(masses, masses[1:]))) / masses[-1] * taper
    c, t = case['chord'], case['tip']
    return case['base'] + c - back, case['base'] + (c * c + c * t + t * t) / (3 * (c + t))


@functools.lru_cache(maxsize=None)
def flap_calculated(which, mach, alpha, angle, plane):
    """{root: {end: (least, most) calculated increment over every geometry}}; at zero angle per radian."""
    size, _ = dimensions()
    area, fineness = math.pi * size['ship.diameter']**2 / 4, (size['super_heavy.height'] + size['ship.height']) / size['ship.diameter']
    a = alpha or SMALL_STEP
    out = {}
    for root, sealed in (('filled', True), ('gap', False)):
        every = [flap_loads(c, area, fineness, mach, a, angle, plane, sealed) for c in flap_cases(which) if sealed or c['stand_off'] > 0.0]
        scale = 1.0 if alpha else 1 / math.radians(SMALL_STEP)
        out[root] = {end: (min(e[end] for e in every) * scale, max(e[end] for e in every) * scale) for end in formula.ENDS}
    return out


def flap_entry(which, table, mach, alpha, angle, plane):
    out = {}
    for root, by_end in flap_calculated(which, mach, alpha, angle, plane).items():
        out[root] = {}
        for end, (least, most) in by_end.items():
            r = limits.at(table, end, 'wing CN', mach, alpha)
            out[root][end] = {'C_N': (least, most), 'C_N limits': (least / r[1], most / r[0]), 'set by': {'C_N upper': r[2], 'C_N lower': r[3]}}
    return out


def in_downwash(forward, aft):
    """Added by the aft flaps when they lie wholly in the downwash of the forward ones: together only the larger of the two."""
    return max(forward, aft) - forward


# Table ----------------------------------------------------------------------------------------------------------------------------------

def rounded(value, digits=4):
    if isinstance(value, dict):
        return {str(k): rounded(v, digits) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [rounded(v, digits) for v in value]
    return round(value, digits) if isinstance(value, float) else value


def without_names(entry):
    return {end: {k: v for k, v in values.items() if k != 'set by'} for end, values in entry.items()}


def mach_labels(labels, mach):
    name = next(k for k, holds in ascent.LABEL_BANDS.items() if holds(mach))
    return {'formula': 'did not pass its stop rule; the range is set by measurements; not a validation',
            **{item: labels[f'{item} {name}']['label'] for item in ('CN', 'CP', 'CN slope', 'CP slope', 'wing CN')},
            'flaps below 5 deg': 'only basis at small angles; part of it (set N) was seen early', **({'note': 'below the lowest measured Mach number of the segment'} if mach < 0.4 else {})}


def slow_table():
    """Mach 0.3 and below, any angle up to 90 deg, bare body: formula only."""
    out = {}
    for mach in SLOW_MACHS:
        for alpha in SLOW_ALPHAS:
            for nose in NOSES:
                b = stack(nose)
                out.setdefault(f'{mach:g}', {}).setdefault(f'{alpha:g}', {})[nose] = {e: {'C_N': cn, 'station': b['length'] - x} for e, (cn, x) in lowest_and_highest(b, mach, alpha).items()}
    return {'label': 'no measurement to compare with; formula at both ends, no limits; no flaps', 'body': out}


def build(comparison):
    table = limits.limits_table(comparison['rows'], comparison['bluntness'])
    cylinders = limits.limits_table(comparison['rows'], comparison['bluntness'], cylinders_only=True)
    bodies = {n: stack(n) for n in NOSES}
    body, reference, flaps, decided = {}, {}, {}, {}
    for mach in MACHS:
        for alpha in ALPHAS:
            key = (f'{mach:g}', f'{alpha:g}')
            decided.setdefault(key[0], {})[key[1]] = {e: v.pop('set by') for e, v in body_entry(bodies['one'], table, mach, alpha).items()}
            for n, b in bodies.items():
                body.setdefault(key[0], {}).setdefault(key[1], {})[n] = without_names(body_entry(b, table, mach, alpha))
                only = body_entry(b, cylinders, mach, alpha)
                reference.setdefault(key[0], {}).setdefault(key[1], {})[n] = {e: {k: v[k] for k in ('C_N limits', 'station limits')} for e, v in only.items()}
            for which in ('forward', 'aft'):
                for angle in FLAP_ANGLES:
                    for plane in PLANES:
                        flaps.setdefault(which, {}).setdefault(f'{angle:g}', {}).setdefault(plane, {}).setdefault(key[0], {})[key[1]] = {root: without_names(v) for root, v in flap_entry(which, table, mach, alpha, angle, plane).items()}
                        decided[key[0]][key[1]].setdefault('flaps', flap_entry(which, table, mach, alpha, angle, plane)['filled']['low']['set by'])
    stations = {w: {'foremost': max(flap_stations(c)[0] for c in flap_cases(w)), 'rearmost': min(flap_stations(c)[1] for c in flap_cases(w))} for w in ('forward', 'aft')}
    named = lambda t: {e: {i: {f'{b[0]}-{b[1]}': v for b, v in bands.items()} for i, bands in items.items()} for e, items in t.items()}
    return {'note': 'Full stack, Mach 0.3 to 5, 0 to 15 deg. NOT VALIDATED: the formula did not pass its stop rule; the limits are set by wind-tunnel measurements of other bodies.',
            'flags': ['no grid fins', 'not validated', 'photo estimates of the nose and flaps', 'moments: combine both limits of C_N with both limits of the station, four combinations at each crossflow end'],
            'units': {'C_N': 'on 63.6 m2; at 0 deg per radian', 'station': 'm above the base of the booster'},
            'labels': {f'{m:g}': mach_labels(comparison['labels'], m) for m in MACHS}, 'ratios': named(table), 'body': body,
            'which reading decides': decided,
            'body, only shapes with a cylinder: reference, narrows nothing': reference,
            'flaps': flaps, 'flap stations': stations, 'flap rule': 'aft flaps: as listed, and also in the full downwash of the forward ones: max(forward, aft) - forward; run both',
            'slow': slow_table()}


def main(output):
    with open(os.path.join(ROOT, 'data/reference/c107/ascent/comparison_final.json')) as f:
        comparison = json.load(f)
    with open(output, 'w') as f:
        json.dump(rounded(build(comparison)), f, separators=(',', ':'))
        f.write('\n')


if __name__ == '__main__':
    main(sys.argv[1])
