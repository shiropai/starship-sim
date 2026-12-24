"""Comparison of the flap forces at 30 to 90 deg with the frozen sets N1, N2, N3 and O (C107 part 2b, rulings 49, 51, 52, 65, 76).

A point is a dict: group, panel (key of PANELS), mach, alpha, value (C_N increment of both panels on the area of the report), sigma (or
reading, see `with_errors`), and optionally station (of the increment, from the nose, in body lengths).
Ratios here are MEASURED / CALCULATED, the opposite of part 2d.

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
ASSUMED_ERROR = {'N1': 0.02}      # C_N on the area of the report [assumed, ruling 76]: no report states its accuracy
ASSUMED_OTHERWISE = 0.03
MACH_BANDS = ((0.0, 0.5), (0.5, 0.8), (0.8, 1.2), (1.2, 2.86), (2.86, 5.0))
ALPHA_BANDS = ((30.0, 60.0), (60.0, 90.0))

PANELS = {
    'N1 tail 0': (lambda: models.n1_tail(0.0), models.N1), 'N1 tail -20': (lambda: models.n1_tail(-20.0), models.N1), 'N1 wing': (models.n1_wing, models.N1),
    **{f'N2 {fin} {place}': (lambda fin=fin, place=place: models.n2_fin(fin, place), models.N2['N2B2' if fin == 'F7' else 'N1B1'])
       for fin in ('F2', 'F6', 'F7') for place in (0, 30, 45)},
    **{f'N3 {w}': (lambda w=w: models.n3_wing(w), models.N3) for w in ('W6', 'W9')},
    **{f'N3 canard {i}': (lambda i=i: models.n3_canard(float(i)), models.N3) for i in (0, -20, -40, -60)},
    **{f'N4 {fin}': (lambda fin=fin: models.n4_fin(fin), models.N4) for fin in ('F2', 'F3')},
    **{f'N5 {fin} r{k}': (lambda fin=fin: models.n5_fin(fin), model) for fin in models.N5_FINS for k, model in enumerate(models.N5)},     # widens only, never judged
    **{f'O {w}': (lambda w=w: models.o_wing(w), {'length': 7.0, 'area': math.pi / 4}) for w in ('W1', 'W2', 'W3', 'W4', 'W5')}}
ORDER = ('usable', 'stop', 'unusable')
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


def with_errors(points, assumed=True):
    """sigma = the error of the two readings, and never less than the assumed error of the report unless `assumed` is off."""
    floor = lambda p: ASSUMED_ERROR.get(p['group'].split()[0], ASSUMED_OTHERWISE) if assumed else 0.0
    return [{**p, 'sigma': max(p['reading'], floor(p))} for p in points]


def widened(pair, ratios):
    """Both ends of a calculated value times the least and the most of measured / calculated; a negative end moves outward as well."""
    return min(pair[0] * r for r in ratios), max(pair[1] * r for r in ratios)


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
    lost = [r for r in rows if r['ratio'] is None and r['differs']]        # clearly outside, but the near end is too small for a ratio
    reversed_sign = any(max(r['pair']) * r['value'] <= 0 and min(r['pair']) * r['value'] <= 0 for r in lost)
    least = 'unusable' if reversed_sign else 'stop' if lost else 'usable'
    common = {'points': len(rows), 'used': len(used), 'without_ratio': len(lost), 'report_only': rows[0]['panel'].startswith(REPORT_ONLY)}
    if len(used) < FEWEST:
        return {**common, 'verdict': least if lost else 'nothing to compare'}
    mean = sum(r['ratio'] for r in used) / len(used)
    total = sum(abs(r['against']) for r in used)
    whole = sum(r['value'] * math.copysign(1.0, r['against']) for r in used) / total
    shifts = [r['shift'] for r in used if r['shift'] is not None]
    shift = sum(map(abs, shifts)) / len(shifts) if shifts else None
    ratios = [r['ratio'] for r in used]
    worst = least
    if not all(USABLE[0] <= q <= USABLE[1] for q in (mean, whole)) or (shift is not None and shift > SHIFT_USABLE):
        worst = max(worst, 'stop', key=ORDER.index)
    if not all(STOP[0] <= q <= STOP[1] for q in (mean, whole)) or min(ratios) < 0 or (shift is not None and shift > SHIFT_STOP):
        worst = 'unusable'
    return {**common, 'verdict': worst, 'inside': sum(r['inside'] for r in used), 'mean': mean, 'whole': whole,
            'range': (min(1.0, *ratios), max(1.0, *ratios)), 'shift': shift, 'largest_shift': max(shifts, key=abs) if shifts else None, 'width': max(r['width'] for r in used),
            'only_no_contradiction': any(r['width'] > WIDE for r in used)}


def analyse(points):
    """{(group, Mach band, angle band): verdict}."""
    groups = defaultdict(list)
    for p in points:
        groups[p['group'], band(p['mach'], MACH_BANDS), band(p['alpha'], ALPHA_BANDS)].append(judged(p))
    return {key: verdict(rows) for key, rows in sorted(groups.items())}


def consequences(result):
    """What the Starship tables may give (rulings 62, 65, 76). Nothing to compare is not a pass: angles of attack above 60 deg need a usable
    N1 there, flaps that lean need a usable N2, and N3 or O stopping in a Mach band takes the angles of 30 to 60 deg of that band away."""
    held = {key: v['verdict'] for key, v in result.items() if not v['report_only']}
    of = lambda name: {key: v for key, v in held.items() if key[0].startswith(name)}
    bad = lambda found: any(v in ORDER[1:] for v in found.values())
    n1, n2 = of('N1'), of('N2')
    return {'alpha 60 to 90': not bad(n1) and any(v == 'usable' for key, v in n1.items() if key[2] == ALPHA_BANDS[1]),
            'flap 45 and 0': not bad(n2) and any(v == 'usable' for v in n2.values()),
            'no alpha 30 to 60 at Mach': sorted({key[1] for name in ('N3', 'O') for key, v in of(name).items() if v in ORDER[1:]}),
            'stopped': sorted({key[0] for key, v in held.items() if v in ORDER[1:]})}


STEEP_MACHS = (1.46, 4.96)   # measured by N4 without a stop; Mach 1.2 stopped and nothing lies between 1.2 and 1.46 (ruling 83)
STEEP_ANGLES = (60.0, 90.0)        # deg: flap angles the table may give at 60 to 90 deg (ruling 81); the fins of N4 stand at the first


def steep_output(result):
    """{Mach band: what the tables of both STEEP_ANGLES may give at 60 to 90 deg} after N4 (rulings 78, 81). N1 stays failed next to every table."""
    n4 = {key[1]: v['verdict'] for key, v in result.items() if key[0] == 'N4' and key[2] == ALPHA_BANDS[1]}
    out = {b: 'output' if n4.get(b) == 'usable' else 'nothing' for b in MACH_BANDS[1:]}
    return {MACH_BANDS[0]: 'report only' if out[MACH_BANDS[1]] == 'output' else 'nothing', **out}


def steep_ends(pair, mach, ratios):
    """Both ends for the Starship at 60 to 90 deg, widened by the ratios of N4."""
    if not STEEP_MACHS[0] <= mach <= STEEP_MACHS[1]:
        raise ValueError(f'Mach {mach}: at 60 to 90 deg angle of attack the flaps are covered at Mach {STEEP_MACHS[0]} to {STEEP_MACHS[1]} only')
    return widened(pair, (1.0, *ratios))


def steep_pair(pairs, angle):
    """Both ends at a flap angle of 60 to 90 deg from {60.0: pair, 90.0: pair}: between the two angles their least and most, no line drawn."""
    if set(pairs) != set(STEEP_ANGLES) or not STEEP_ANGLES[0] <= angle <= STEEP_ANGLES[1]:
        raise ValueError(f'flap angle {angle} deg: at 60 to 90 deg angle of attack the table holds {STEEP_ANGLES[0]:.0f} to {STEEP_ANGLES[1]:.0f} deg only')
    if angle in pairs:
        return pairs[angle]
    return min(p[0] for p in pairs.values()), max(p[1] for p in pairs.values())
