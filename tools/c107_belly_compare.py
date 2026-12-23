"""Comparison of the flap forces at 30 to 90 deg with the frozen sets N1, N2, N3 and O (C107 part 2b, rulings 49, 51, 52, 65).

A point is a dict: group, panel (key of PANELS), mach, alpha, value (C_N increment of both panels on the area of the report), sigma,
and optionally station (of the increment, from the nose, in body lengths).

First question: does the measurement lie between the two calculated ends? If not, the ratio to the nearer end is taken and
the limits of ruling 49 are applied. A pair wider than 2 says no more than "no contradiction". No measurement narrows the ends.
"""
import math
from collections import defaultdict

import c107_belly_flaps as flaps
import c107_belly_models as models

USABLE, STOP = (0.75, 1.33), (0.5, 2.0)
SHIFT_USABLE, SHIFT_STOP = 0.03, 0.10
CLEAR = 4.0
WIDE = 2.0
FEWEST = 3
MACH_BANDS = ((0.0, 0.5), (0.5, 0.8), (0.8, 1.2), (1.2, 2.86), (2.86, 5.0))
ALPHA_BANDS = ((30.0, 60.0), (60.0, 90.0))

PANELS = {
    'N1 tail 0': (lambda: models.n1_tail(0.0), models.N1), 'N1 tail -20': (lambda: models.n1_tail(-20.0), models.N1), 'N1 wing': (models.n1_wing, models.N1),
    **{f'N2 {fin} {place}': (lambda fin=fin, place=place: models.n2_fin(fin, place), models.N2['N2B2' if fin == 'F7' else 'N1B1'])
       for fin in ('F2', 'F6', 'F7') for place in (0, 30, 45)},
    **{f'N3 {w}': (lambda w=w: models.n3_wing(w), models.N3) for w in ('W6', 'W9')},
    **{f'N3 canard {i}': (lambda i=i: models.n3_canard(float(i)), models.N3) for i in (0, -20, -40, -60)},
    **{f'O {w}': (lambda w=w: models.o_wing(w), {'length': 7.0, 'area': math.pi / 4}) for w in ('W1', 'W2', 'W3', 'W4', 'W5')}}
REPORT_ONLY = ('N1 wing', 'N3 canard')


def band(value, bands):
    """The first band that holds the value; its upper limit belongs to it."""
    return next(b for b in bands if value <= b[1])


def calculated(panel, mach, alpha):
    """Both ends of the increment of the pair of panels and of its station from the nose in body lengths."""
    make, model = PANELS[panel]
    case, angle = make()
    found = flaps.ends([case], mach, alpha, angle)
    value = tuple(2 * v / model['area'] for v in found['normal'])
    if case['lower_end'] is None or found['station'] is None:
        return value, None
    low, high = found['station']
    return value, ((case['lower_end'] - high) / model['length'], (case['lower_end'] - low) / model['length'])


def outside(value, pair):
    """Distance beyond the nearer end, signed; 0 between the ends."""
    return min(value - pair[0], 0.0) + max(value - pair[1], 0.0)


def judged(point):
    pair, stations = calculated(point['panel'], point['mach'], point['alpha'])
    value, sigma = point['value'], point['sigma']
    beyond = outside(value, pair)
    nearer = pair[0] if beyond < 0 else pair[1]
    clear = abs(value) > CLEAR * sigma
    ratio = 1.0 if beyond == 0 else (value / nearer if abs(nearer) > CLEAR * sigma else None)
    largest, least = max(map(abs, pair)), min(map(abs, pair))
    width = largest / least if pair[0] * pair[1] > 0 else math.inf
    shift = None
    if clear and stations and 'station' in point:
        shift = outside(point['station'], stations)
    return {**point, 'pair': pair, 'stations': stations, 'inside': beyond == 0, 'clear': clear, 'ratio': ratio, 'width': width, 'shift': shift,
            'against': value if beyond == 0 else nearer, 'differs': abs(beyond) > CLEAR * sigma}


def verdict(rows):
    """'usable', 'stop', 'unusable' or 'nothing to compare' for one group, with what it rests on."""
    used = [r for r in rows if r['ratio'] is not None and (r['clear'] or r['differs'])]
    if len(used) < FEWEST:
        return {'verdict': 'nothing to compare', 'points': len(rows), 'used': len(used)}
    mean = sum(r['ratio'] for r in used) / len(used)
    total = sum(abs(r['against']) for r in used)
    whole = sum(r['value'] * math.copysign(1.0, r['against']) for r in used) / total
    shifts = [r['shift'] for r in used if r['shift'] is not None]
    shift = sum(shifts) / len(shifts) if shifts else None
    ratios = [r['ratio'] for r in used]
    worst = 'usable'
    if not all(USABLE[0] <= q <= USABLE[1] for q in (mean, whole)) or (shift is not None and abs(shift) > SHIFT_USABLE):
        worst = 'stop'
    if not all(STOP[0] <= q <= STOP[1] for q in (mean, whole)) or min(ratios) < 0 or (shift is not None and abs(shift) > SHIFT_STOP):
        worst = 'unusable'
    return {'verdict': worst, 'points': len(rows), 'used': len(used), 'inside': sum(r['inside'] for r in used), 'mean': mean, 'whole': whole,
            'range': (min(1.0, *ratios), max(1.0, *ratios)), 'shift': shift, 'largest_shift': max(shifts, key=abs) if shifts else None, 'width': max(r['width'] for r in used),
            'only_no_contradiction': any(r['width'] > WIDE for r in used), 'report_only': rows[0]['panel'].startswith(REPORT_ONLY)}


def analyse(points):
    """{(group, Mach band, angle band): verdict}."""
    groups = defaultdict(list)
    for p in points:
        groups[p['group'], band(p['mach'], MACH_BANDS), band(p['alpha'], ALPHA_BANDS)].append(judged(p))
    return {key: verdict(rows) for key, rows in sorted(groups.items())}


def consequences(result):
    """What the Starship tables may give: angles of attack above 60 deg need N1, flaps that lean need N2 (rulings 62 and 65)."""
    stopped = {key[0] for key, v in result.items() if v['verdict'] in ('stop', 'unusable') and not v['report_only']}
    any_n2 = any(name.startswith('N2') for name in stopped)
    return {'alpha 60 to 90': 'N1 tail' not in stopped, 'flap 45 and 0': not any_n2, 'stopped': sorted(stopped)}
