"""Tail-first booster: body, axial force and grid fins, and the comparison with sets V, W, X, G1 to G4 (C107 part 2c, rulings 49, 51, 52, 57 to 60, 77).

Angles are away from tail-first flight, a = 180 deg - angle of attack. Body: NASA TR R-474 eq. 2.12 with both ends of the crossflow drag; the
first term acts where the section grows in the direction of the flow, which is the engine end. `printed()` is the literal eq. 2.14: the first
form decides, the second is compared as well and widens the error range.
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
AXIAL_NEAR = (0.0, 10.0)         # deg: angles of the first table of the axial force
FEWEST_AXIAL = 3                # points of a Mach number in a cell beyond 10 deg
STATED_AS = 2.0                 # a stated error is read as a standard deviation: the interval of a point is 2 of them wide on each side
SAME = 1e-9
UNSUPPORTED = '沒有量測支持'


# --- body -----------------------------------------------------------------------------------------------------------------------------
def body(model, mach, angle):
    """{end: (C_N, x of its centre from the engine end)}."""
    re = float(np.interp(mach, sorted(model['reynolds']), [model['reynolds'][m] for m in sorted(model['reynolds'])]))
    return formula.body_loads(model['body'], mach, angle, re)


def printed(model, mach, angle):
    """Eq. 2.12 and 2.14 as printed for 90 to 180 deg: the first term on the area of the end face alone, acting there (x = 0)."""
    b, a = model['body'], math.radians(angle)
    potential = b['base'] / b['area'] * math.sin(2 * a) * math.cos(a / 2)
    kept = potential * math.pi * b['profile'][0][1]**2 / b['base']
    out = {}
    for name, (cn, x) in body(model, mach, angle).items():
        total = cn - potential + kept
        out[name] = total, (cn * x - potential * b['x_potential']) / total
    return out


def balance(group, model, mach):
    """Stated accuracy as (C_N, C_m, C_A); None where the report states none."""
    if group not in shapes.BALANCE:
        return None
    force, moment, axial = shapes.BALANCE[group]
    qs = model['q'][mach] * model['area']
    return force / qs, moment / (qs * model['diameter']), axial / qs


def lopsided(points):
    """(error of one value, both sides seen?) of a report that states none, from (C_N(180 + a) + C_N(180 - a)) / 2, which a symmetric body
    makes 0. Half a sum of two values has their error / sqrt 2. With one side only: what a line through the nearest points leaves at 180 deg."""
    by_angle = {round(p['angle'], 1): p['cn'] for p in points}
    pairs = [(by_angle[a] + by_angle[-a]) / 2 for a in by_angle if a >= 0 and -a in by_angle]
    if pairs:
        return math.sqrt(2) * rms(pairs), True
    near = sorted((p for p in points if 0 < p['angle'] <= 7.0), key=lambda p: p['angle'])
    if len(near) < 3:
        return None
    x, y = np.array([[p['angle'], p['cn']] for p in near]).T
    return abs(float(np.polyfit(x, y, 1)[1])), False


def rms(values):
    return math.sqrt(sum(v * v for v in values) / len(values))


def errors_of(group, points):
    """{Mach number: error of C_N}: stated, else from the symmetry. Values from one side only are shared by the whole report (their root mean
    square: one of them may be near 0 by chance); a Mach number without angles near 180 takes the largest of the others."""
    model, machs = shapes.MODELS[group], sorted({p['mach'] for p in points})
    if group in shapes.BALANCE:
        return {m: balance(group, model, m)[0] for m in machs}
    if all('sigma' in p for p in points):                        # C6, C8: found by c107_booster_ends.cylinder_errors
        return {m: max(p['sigma'] for p in points if p['mach'] == m) for m in machs}
    own = {m: lopsided([p for p in points if p['mach'] == m]) for m in machs}
    one_side = [e[0] for e in own.values() if e and not e[1]]
    known = {m: e[0] if e[1] else rms(one_side) for m, e in own.items() if e}
    if not known:
        raise ValueError(f'{group}: no stated error and no angles near 180 deg to estimate one')
    return {m: known.get(m, max(known.values())) for m in machs}


def body_rows(group, points, form=body):
    """Points: {mach, angle (negative beyond 180), cn, cm, ca}, cn positive for positive angles, cm about the report's reference, positive
    when it turns the engine end the way cn pushes it."""
    model, rows = shapes.MODELS[group], []
    errors = errors_of(group, points)
    for mach, sigma in sorted(errors.items()):
        here = [p for p in points if p['mach'] == mach]
        for p in here:
            if not 0 < p['angle'] <= ANGLE_TOP:
                continue
            ends = form(model, mach, p['angle'])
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


def body_verdicts(sets, form=body):
    """{(group, Mach band): verdict}, every report on its own although all three are one shape."""
    groups = defaultdict(list)
    for group, points in sets.items():
        for row in body_rows(group, points, form):
            groups[group, row['band']].append(row)
    return {key: verdict(rows) for key, rows in sorted(groups.items())}


def body_results(sets):
    """{(group, Mach band): verdict of the first form, with that of `printed` and the range of both ratios (measured / calculated)}."""
    first, second = body_verdicts(sets), body_verdicts(sets, printed)
    out = {}
    for key, v in first.items():
        ranges = [w['range'] for w in (v, second[key]) if 'range' in w]
        out[key] = {**v, 'printed': second[key], 'both': (min(r[0] for r in ranges), max(r[1] for r in ranges)) if ranges else None}
    return out


def body_support(results):
    """{Mach band: (least, most ratio) or UNSUPPORTED}: a band where any report stops or where none has points carries no measurement."""
    out = {}
    for part in BODY_BANDS:
        here = [v for (_, b), v in results.items() if b == part]
        usable = [v for v in here if v['verdict'] == 'usable']
        bad = any(v['verdict'] in ('stop', 'unusable') for v in here)
        out[part] = UNSUPPORTED if bad or not usable else (min(v['both'][0] for v in usable), max(v['both'][1] for v in usable))
    return out


def axial(sets, cell=AXIAL_NEAR):
    """{Mach number: (lower end, main, upper end)} of C_A on the area of the cylinder over the angles of `cell`, 0 to 10 deg if not given. Main: measured /
    (area of skirt and nozzle / area of the cylinder); upper end: not converted. The stated error of the balance goes outwards at both ends; W and X
    state none. In the cells beyond 10 deg (ruling 97) a Mach number with fewer than FEWEST_AXIAL points gives its upper end to both neighbours instead."""
    found = defaultdict(list)
    for group, points in sets.items():
        model = shapes.MODELS[group]
        ratio = model['area_ratio']
        for p in points:
            if cell[0] <= abs(p['angle']) <= cell[1] and 'ca' in p:
                stated = balance(group, model, p['mach'])
                error, ca = stated[2] if stated else 0.0, abs(p['ca'])
                found[p['mach']].append(((ca - error) / ratio, ca / ratio, ca + error))
    kept = {m: v for m, v in sorted(found.items()) if cell == AXIAL_NEAR or len(v) >= FEWEST_AXIAL}
    tops = {m: max(v[2] for v in values) for m, values in kept.items()}
    for m in set(found) - set(kept):
        beside = {max((k for k in kept if k < m), default=None), min((k for k in kept if k > m), default=None)} - {None}
        tops = {k: max(top, *(v[2] for v in found[m])) if k in beside else top for k, top in tops.items()}
    return {m: (min(v[0] for v in values), sum(v[1] for v in values) / len(values), tops[m]) for m, values in kept.items()}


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
    """Largest force / force of the air inside the frame: slender theory below Mach 1.2, above it linear theory of the two outer sides that
    face the force, each of area chord x height."""
    if mach < SUPERSONIC - 1e-9:
        return frame_area(fin['width'], fin['height']) / (fin['width'] * fin['height'])
    return 1 + 2 * fin['chord'] / (math.sqrt(mach**2 - 1) * fin['width'])


def upwash(fin):
    """Mean over the fin of 1 + r^2 / y^2."""
    return 1 + fin['radius']**2 / (fin['inner'] * fin['outer'])


def lattice(fin, alpha, deflection=0.0, with_body=True):
    """C_N of one horizontal fin when the air inside is turned fully (k = 1)."""
    local = (upwash(fin) if with_body else 1.0) * alpha + deflection
    return math.sin(math.radians(2 * local)) * fin['width'] * fin['height'] / fin['area']


def fin_station(group, points, with_body):
    """Points {mach, alpha, deflection, cn, reading} -> (cells, broken, notes).

    cells: {(Mach, angle band): {'k': (least, most), 'part': the same / frame factor of the model}} over the intervals k +- 2 errors of all
    points; the most is that of the lattice outline (`share`), because the booster's outline is not known. A cell with fewer than 3 points, or no
    narrower than 0 to the frame factor of the booster, is left out. broken: k above the frame factor of the model by more than 4 errors, the
    rule then says stop. notes: {(Mach, angle band): points, cut ends}, and the points at zero incidence, which are only listed."""
    fin, found, broken, notes = shapes.FINS[group], defaultdict(list), [], {'at zero': []}
    for p in points:
        local = abs(p['alpha'] + p.get('deflection', 0.0))
        sigma = math.hypot(shapes.FIN_FORCE_ERROR.get((group, p['mach']), 0.0), p.get('reading', 0.0))
        if local == 0:
            notes['at zero'].append({**p, 'sigma': sigma})
        if not 0 < local <= FIN_ANGLES[-1][1]:
            continue
        whole = lattice(fin, p['alpha'], p.get('deflection', 0.0), with_body)
        k, error = p['cn'] / whole, sigma / abs(whole)
        if k - CLEAR * error > frame_factor(fin, p['mach']):
            broken.append({**p, 'k': k})
        found[p['mach'], band(local, FIN_ANGLES)].append((k - STATED_AS * error, (k + STATED_AS * error) / fin['share']))
    cells = {}
    for key, intervals in found.items():
        own = frame_factor(fin, key[0])
        k = min(v[0] for v in intervals), max(v[1] for v in intervals)
        cell = {'k': k, 'part': (k[0] / own, k[1] / own)}
        low, high = moved(cell, frame_factor(shapes.BOOSTER_FINS['main'], key[0]))
        top = frame_factor(shapes.BOOSTER_FINS['main'], key[0])
        notes[key] = {'points': len(intervals), 'below 0': sum(v[0] < 0 for v in intervals), 'above the frame factor': sum(v[1] > top for v in intervals)}
        if len(intervals) >= FEWEST and (low > 0 or high < top):
            cells[key] = cell
    return cells, broken, notes


def moved(cell, top):
    """k carried to a fin with the frame factor `top` in both ways, as it is and as a part of the frame factor: least and most of the two."""
    return min(cell['k'][0], cell['part'][0] * top), max(cell['k'][1], cell['part'][1] * top)


def neighbours(mach, machs):
    """Stations of the section that holds `mach`; at a station, those of both sections."""
    below, above = [m for m in machs if m < mach - SAME], [m for m in machs if m > mach + SAME]
    return {*below[-1:], *above[:1], *(m for m in machs if abs(m - mach) <= SAME)}


def fin_range(stations, mach, angle, dip=None, booster=shapes.BOOSTER_FINS['main']):
    """(least k, most k, measured?) for the booster at `mach`: least and most of the stations on both sides, within 0 to the frame factor. A side
    without a usable station gives 0 to the frame factor. `dip`: least slope of G4 between Mach 0.8 and 1.6 / its slope at 0.7, lowers the least k
    there."""
    top = frame_factor(booster, mach)
    part = band(angle, FIN_ANGLES) if angle <= FIN_ANGLES[-1][1] else None
    machs = sorted(m for group in FIN_MACH.values() for m in group)
    if part is None or not machs[0] - SAME <= mach <= machs[-1] + SAME:
        return 0.0, top, False
    sides = neighbours(mach, machs)
    if any((m, part) not in stations for m in sides):
        return 0.0, top, False
    ends = [moved(stations[m, part], top) for m in sides]
    low, high = min(e[0] for e in ends), max(e[1] for e in ends)
    if dip is not None and CHOKING[0] <= mach <= CHOKING[1]:
        slow = [moved(stations[m, part], top)[0] for m in machs if m <= SETTLED and (m, part) in stations]
        low = min([low * dip if 1.0 <= mach <= SUPERSONIC else low, *(dip * k for k in slow)])
    low, high = max(low, 0.0), min(high, top)
    return low, high, low > 0 or high < top
