"""Tail-first booster: body, axial force and grid fins, and the comparison with sets V, W, X, G1 to G4 (C107 part 2c, rulings 49, 51, 52, 57 to 60).

Angles are away from tail-first flight, a = 180 deg - angle of attack. Body: NASA TR R-474 eq. 2.12 with both ends of the crossflow drag; the
first term acts where the section grows in the direction of the flow, which is the engine end. `printed()` is the literal eq. 2.14, only listed.
A grid fin turns the air that passes its lattice: C = sin 2t (b h / S); k = measured / that; k may exceed 1 but not `frame_factor`.
"""
import functools
import math
from collections import defaultdict

import numpy as np

import c107_ascent_formula as formula
import c107_booster_shapes as shapes
from c107_belly_compare import CLEAR, FEWEST, band, outside, verdict

BODY_BANDS = ((0.0, 0.8), (0.8, 1.2), (1.2, 5.0))
ANGLE_TOP = 30.0
FIN_ANGLES = ((0.0, 5.0), (5.0, 15.0), (15.0, 30.0))
SUPERSONIC = 1.2
FIN_MACH = {'G1': (0.9,), 'G2': (0.5, 0.8, 1.2, 2.0), 'G3': (2.5,)}
CHOKING = (0.8, 1.6)            # Mach numbers whose lower end takes the shape of G4
SETTLED = 0.8                   # the subsonic stations end here


# --- body -----------------------------------------------------------------------------------------------------------------------------
def body(model, mach, angle):
    """{end: (C_N, x of its centre from the engine end)}."""
    re = float(np.interp(mach, sorted(model['reynolds']), [model['reynolds'][m] for m in sorted(model['reynolds'])]))
    return formula.body_loads(model['body'], mach, angle, re)


def printed(model, mach, angle):
    """Eq. 2.12 and 2.14 as printed for 90 to 180 deg: the first term on the area of the end face alone."""
    b, a = model['body'], math.radians(angle)
    potential = b['base'] / b['area'] * math.sin(2 * a) * math.cos(a / 2)
    end = math.pi * b['profile'][0][1]**2
    return {name: cn - potential * (1 - end / b['base']) for name, (cn, _) in body(model, mach, angle).items()}


def balance(group, model, mach):
    """Stated accuracy as (C_N, C_m, C_A); None where the report states none."""
    if group not in shapes.BALANCE:
        return None
    force, moment, axial = shapes.BALANCE[group]
    qs = model['q'][mach] * model['area']
    return force / qs, moment / (qs * model['diameter']), axial / qs


def lopsided(points):
    """Error of a report that states none: root mean square of (C_N(180 + a) + C_N(180 - a)) / 2, which a symmetric body makes 0."""
    by_angle = {round(p['angle'], 1): p['cn'] for p in points}
    pairs = [(by_angle[a] + by_angle[-a]) / 2 for a in by_angle if a >= 0 and -a in by_angle]
    if pairs:
        return math.sqrt(sum(p * p for p in pairs) / len(pairs))
    near = sorted((p for p in points if 0 < p['angle'] <= 7.0), key=lambda p: p['angle'])
    if len(near) < 3:
        return None
    x, y = np.array([[p['angle'], p['cn']] for p in near]).T
    return abs(float(np.polyfit(x, y, 1)[1]))


def errors_of(group, points):
    """{Mach number: error of C_N}: stated, else from the symmetry; a Mach number without angles near 180 takes the largest of the others."""
    model, machs = shapes.MODELS[group], sorted({p['mach'] for p in points})
    if group in shapes.BALANCE:
        return {m: balance(group, model, m)[0] for m in machs}
    own = {m: lopsided([p for p in points if p['mach'] == m]) for m in machs}
    known = [e for e in own.values() if e is not None]
    if not known:
        raise ValueError(f'{group}: no stated error and no angles near 180 deg to estimate one')
    return {m: max(known) if e is None else e for m, e in own.items()}


def body_rows(group, points):
    """Points: {mach, angle (negative beyond 180), cn, cm, ca}, cn positive for positive angles, cm about the report's reference, positive
    when it turns the engine end the way cn pushes it."""
    model, rows = shapes.MODELS[group], []
    errors = errors_of(group, points)
    for mach, sigma in sorted(errors.items()):
        here = [p for p in points if p['mach'] == mach]
        for p in here:
            if not 0 < p['angle'] <= ANGLE_TOP:
                continue
            ends = body(model, mach, p['angle'])
            pair = tuple(sorted(v[0] for v in ends.values()))
            beyond = outside(p['cn'], pair)
            nearer = pair[0] if beyond < 0 else pair[1]
            clear = abs(p['cn']) > CLEAR * sigma
            shift = None
            if clear and 'cm' in p:
                x = (model['reference'] - p['cm'] / p['cn'] * model['diameter']) / model['length']
                centres = tuple(sorted(v[1] / model['length'] for v in ends.values()))
                shift = outside(x, centres)
            rows.append({**p, 'value': p['cn'], 'panel': group, 'pair': pair, 'inside': beyond == 0, 'clear': clear, 'shift': shift, 'width': pair[1] / pair[0],
                         'ratio': 1.0 if beyond == 0 else (p['cn'] / nearer if nearer > CLEAR * sigma else None),
                         'against': p['cn'] if beyond == 0 else nearer, 'differs': abs(beyond) > CLEAR * sigma, 'band': band(mach, BODY_BANDS)})
    return rows


def body_verdicts(sets):
    """{(group, Mach band): verdict}, every report on its own although all three are one shape."""
    groups = defaultdict(list)
    for group, points in sets.items():
        for row in body_rows(group, points):
            groups[group, row['band']].append(row)
    return {key: verdict(rows) for key, rows in sorted(groups.items())}


def axial(sets):
    """{Mach number: (lower end, main, upper end)} of C_A on the area of the cylinder at 0 to 10 deg. Main: measured / (area of skirt and nozzle /
    area of the cylinder); upper end: not converted."""
    found = defaultdict(list)
    for group, points in sets.items():
        ratio = shapes.MODELS[group]['area_ratio']
        for p in points:
            if abs(p['angle']) <= 10.0 and 'ca' in p:
                found[p['mach']].append((abs(p['ca']) / ratio, abs(p['ca'])))
    return {m: (min(v[0] for v in values), sum(v[0] for v in values) / len(values), max(v[1] for v in values)) for m, values in sorted(found.items())}


# --- grid fins ------------------------------------------------------------------------------------------------------------------------
@functools.lru_cache(maxsize=None)
def frame_area(width, height):
    """2 pi A^2 (1 - cos 2p): added mass of a rectangle moving along `width` plus the air inside it, per unit length and density. The circle of
    radius A is mapped to the rectangle by dz/dw = A sqrt((w^2 - e^2ip)(w^2 - e^-2ip)) / w^2; p is found from the ratio of the sides."""
    def sides(p):
        def arc(a, b):
            u = (np.arange(4000) + 0.5) / 4000 * math.pi                      # substitution that removes the corners
            t = a + (b - a) * (1 - np.cos(u)) / 2
            return float(np.sum(np.sqrt(2 * np.abs(np.cos(2 * t) - math.cos(2 * p))) * (b - a) / 2 * np.sin(u)) * math.pi / 4000)
        return arc(p, math.pi - p), arc(-p, p)                               # along the width, along the height; A = 1
    low, high = 1e-3, math.pi / 2 - 1e-3
    for _ in range(60):
        p = (low + high) / 2
        across, up = sides(p)
        low, high = (p, high) if up / across < height / width else (low, p)
    return 2 * math.pi * (width / across)**2 * (1 - math.cos(2 * p))


def frame_factor(fin, mach):
    """Largest force / force of the air inside the frame: slender theory below Mach 1.2, linear theory of the two outer sides above."""
    if mach < SUPERSONIC - 1e-9:
        return frame_area(fin['width'], fin['height']) / (fin['width'] * fin['height'])
    return 1 + 2 * fin['chord'] / (math.sqrt(mach**2 - 1) * fin['height'])


def upwash(fin):
    """Mean over the fin of 1 + r^2 / y^2."""
    return 1 + fin['radius']**2 / (fin['inner'] * fin['outer'])


def lattice(fin, alpha, deflection=0.0, with_body=True):
    """C_N of one horizontal fin when the air inside is turned fully (k = 1)."""
    local = (upwash(fin) if with_body else 1.0) * alpha + deflection
    return math.sin(math.radians(2 * local)) * fin['width'] * fin['height'] / fin['area']


def fin_station(group, points, with_body):
    """{(Mach, angle band): (least k, most k)} from the clear points {mach, alpha, deflection, cn, reading}; bands with fewer than 3 are left
    out. The most k is that of the lattice outline (`share`), because the booster's outline is not known. A k above the frame factor by more than 4 errors is returned in the second result: the rule then says stop."""
    fin, found, broken = shapes.FINS[group], defaultdict(list), []
    for p in points:
        local = abs(p['alpha'] + p.get('deflection', 0.0))
        whole = lattice(fin, p['alpha'], p.get('deflection', 0.0), with_body)
        sigma = math.hypot(shapes.FIN_FORCE_ERROR.get((group, p['mach']), 0.0), p.get('reading', 0.0))
        if not 0 < local <= FIN_ANGLES[-1][1] or abs(p['cn']) <= CLEAR * sigma:
            continue
        k = p['cn'] / whole
        if k - CLEAR * sigma / abs(whole) > frame_factor(fin, p['mach']):
            broken.append({**p, 'k': k})
        found[p['mach'], band(local, FIN_ANGLES)].append(k)
    return {key: (min(v), max(v) / (fin['share'] or 1.0)) for key, v in found.items() if len(v) >= FEWEST}, broken


def fin_range(stations, mach, angle, dip=None, booster=shapes.BOOSTER_FINS['main']):
    """(least k, most k, measured?) for the booster at `mach`: least and most of the stations on both sides. A side without a usable station
    gives 0 to the frame factor. `dip`: least slope of G4 between Mach 0.8 and 1.6 / its slope at 0.7, lowers the least k there."""
    top = frame_factor(booster, mach)
    part = band(angle, FIN_ANGLES) if angle <= FIN_ANGLES[-1][1] else None
    machs = sorted(m for group in FIN_MACH.values() for m in group)
    if part is None or not machs[0] <= mach <= machs[-1]:
        return 0.0, top, False
    sides = {max(m for m in machs if m <= mach), min(m for m in machs if m >= mach)}
    if any((m, part) not in stations for m in sides):
        return 0.0, top, False
    low, high = min(stations[m, part][0] for m in sides), max(stations[m, part][1] for m in sides)
    if dip is not None and CHOKING[0] <= mach <= CHOKING[1]:
        slow = [stations[m, part][0] for m in machs if m <= SETTLED and (m, part) in stations]
        low = min([low * dip if 1.0 <= mach <= SUPERSONIC else low, *(dip * k for k in slow)])
    return max(low, 0.0), high, True
