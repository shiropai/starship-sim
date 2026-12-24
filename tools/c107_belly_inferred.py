"""Inferred range of the force and moment of one Starship flap at 60 to 90 deg angle of attack, aft below Mach 1.46, forward below 1.96 (C107 part 2b, section 4e of
docs/findings/C107_2b_flap_method.md; rulings 83, 85, 88). simulated, inferred, not validated: never a reference or a pass threshold.

The two physical ends of c107_belly_flaps.py are only widened, by everything N1, N4 and N5 (and N2 at 30 deg for the forward flap) measured outside them. Force and moment stand apart: any
force of the range may go with any moment. No number for the Starship before the search (G-40) is on record and the supervisor has confirmed it.
"""
import json
import math
from pathlib import Path

import numpy as np

import c107_ascent_formula as formula
import c107_belly_compare as compare
import c107_belly_flaps as flaps
import c107_belly_table as table

SIDE_PANELS = ('N1 tail 0', 'N1 tail -20', 'N4 F2', 'N4 F3')       # fixed before anything was computed (ruling 85, point 4)
LEANING_PANELS = ('N2 F2 30', 'N2 F6 30', 'N2 F7 30')               # most like the forward flap; they stopped at Mach 0.8 to 1.2 (ruling 88)
TOP_MACH = {'aft': compare.STEEP_MACHS[0], 'forward': 1.96}         # not included: from here on the measured table answers
THIRD_REPORT = tuple(p for p in compare.PANELS if p.startswith('N5 '))        # rulings 91 and 92; each fin with the four ways to take its moment reference
WIDENING = {'aft': SIDE_PANELS + THIRD_REPORT, 'forward': SIDE_PANELS + LEANING_PANELS + THIRD_REPORT}
LISTED_ONLY = ('N1 wing',)                   # how much wider it would be with this one is listed, not used
FLAP_ANGLES = (0.0, 45.0, 60.0, 90.0)
POSITIONS = 201                              # places on the model at which the moment is compared, then refined
SCALES = ('flap', 'body')
SEARCH_RECORD = table.FOLDER / 'low_speed_search.json'
RULINGS = Path(__file__).resolve().parent.parent / 'docs/reviews'
SEARCHERS, FEWEST_SEARCHERS = {'製作端', '規格端', 'Duet', 'Gemini'}, 3


def body_force(radius, length, mach, alpha):
    """Upper end of the normal force of a body on its own / dynamic pressure, on the rectangle diameter x length. Only a scale: the same
    rectangle is used for the models and for the Starship."""
    across = math.sin(math.radians(alpha))
    high = max(formula.drag(mach * across, math.log10(re))[1] for re in flaps.CROSSFLOW_RE)
    return high * 2 * radius * length * across**2


def model_lines(panel, mach, alpha):
    """Every calculated variant of a pair of panels of a model as (force, moment about the nose), positive ahead: two points of attack each."""
    make, _ = compare.PANELS[panel]
    case, angle = make()
    return [(2 * force.imag, 2 * (at - force.imag * case['lower_end'])) for _, (force, centroid, ahead) in flaps.variants(case, mach, alpha, angle) for at in (centroid, ahead)]


def positions(panel, shares):
    """Foremost and rearmost place on the model [from the nose]: the moment reference, the middle of the area of the panel, and the two places at
    the same parts of the length as the foremost and rearmost centre of mass of the Starship."""
    make, model = compare.PANELS[panel]
    case, _ = make()
    chord, tip = case['chord'], case['tip']
    height = (chord**2 + chord * tip + tip**2) / (3 * (chord + tip))
    lean = math.tan(math.radians(case.get('sweep', 0.0))) * (case['span'] - case['stand_off']) * (chord + 2 * tip) / (3 * (chord + tip))
    places = [model['moment_centre'], case['lower_end'] - height + lean, *(s * model['length'] for s in shares)]
    return min(places), max(places)


def largest_excess(value, zero, lines, span):
    """Most by which the measured moment `value` x place + `zero` lies above every calculated one, over the places in `span`. The gap to the
    highest of straight lines is concave, so the search between the neighbours of the best place of a dense row finds the top."""
    slopes, starts = np.array([l[0] for l in lines]), np.array([l[1] for l in lines])
    gap = lambda x: value * x + zero - float(np.max(slopes * x + starts))
    row = np.linspace(*span, POSITIONS)
    best = int(np.argmax([gap(x) for x in row]))
    low, high = row[max(best - 1, 0)], row[min(best + 1, POSITIONS - 1)]
    for _ in range(60):
        a, b = low + (high - low) / 3, high - (high - low) / 3
        low, high = (a, high) if gap(a) < gap(b) else (low, b)
    return max(0.0, gap(row[best]), gap((low + high) / 2))


def excesses(point, shares, lines_of=model_lines):
    """What one point lies outside the ends: ratio of the force (None without one) and, per scale, the parts of force and moment above and below."""
    make, model = compare.PANELS[point['panel']]
    case, _ = make()
    lines = lines_of(point['panel'], point['mach'], point['alpha'])
    forces = [f for f, _ in lines]
    pair, value = (min(forces), max(forces)), point['value'] * model['area']
    beyond, sigma = compare.outside(value, pair), point['sigma'] * model['area']
    nearer = pair[0] if beyond < 0 else pair[1]
    ratio = 1.0 if beyond == 0 else value / nearer if abs(nearer) > compare.CLEAR * sigma and abs(beyond) > 0 else None
    scale = {'flap': max(map(abs, pair)), 'body': body_force(case['radius'], model['length'], point['mach'], point['alpha'])}
    out = {'ratio': ratio, 'force': {s: (max(0.0, beyond) / v, max(0.0, -beyond) / v) for s, v in scale.items()}, 'moment': None}
    if 'station' in point:
        zero = -value * point['station'] * model['length']
        span = positions(point['panel'], shares)
        up = largest_excess(value, zero, lines, span)
        down = largest_excess(-value, -zero, [(-f, -m) for f, m in lines], span)
        out['moment'] = {s: (up / (v * model['length']), down / (v * model['length'])) for s, v in scale.items()}
    return out


def counts(which, mach):
    """The points at Mach 1.96 itself widen the forward flap too: that can only make its range wider."""
    return mach < TOP_MACH[which] or which == 'forward' and mach == TOP_MACH[which]


def widening(points, shares, which, lines_of=model_lines, panels=None):
    """The one group of all points of WIDENING[which] at 60 to 90 deg: least and most ratio, largest parts above and below. Nothing is
    averaged or dropped; points without a moment widen the force only. `panels`: another group, to be listed beside the one that is used."""
    panels = panels or WIDENING[which]
    low, high = compare.ALPHA_BANDS[1]
    used = [p for p in points if p['panel'] in panels and counts(which, p['mach']) and low <= p['alpha'] <= high]
    if {p['panel'] for p in used} != set(panels):
        raise ValueError('a report of the group has no points')
    found = [excesses(p, shares, lines_of) for p in used]
    ratios = [f['ratio'] for f in found if f['ratio'] is not None]
    most = lambda kind: {s: tuple(max(f[kind][s][i] for f in found if f[kind]) for i in (0, 1)) for s in SCALES}
    return {'which': which, 'points': len(used), 'without moment': sum(f['moment'] is None for f in found), 'without ratio': len(found) - len(ratios),
            'ratios': (min([1.0, *ratios]), max([1.0, *ratios])), 'force': most('force'), 'moment': most('moment')}


def widened_force(pair, by, scale):
    """Ratio and excess, whichever goes further out at each end."""
    ratio = compare.widened(pair, (1.0, *by['ratios']))
    return (min(ratio[0], *(pair[0] - by['force'][s][1] * scale[s] for s in SCALES)), max(ratio[1], *(pair[1] + by['force'][s][0] * scale[s] for s in SCALES)))


def widened_moment(pair, by, scale, length, which):
    """The excess alone: a moment may be near 0 or change its sign. The forward flap sits on the other side of the centre of mass from the panels
    that were measured, so it takes the larger direction at both ends."""
    up, down = (max(by['moment'][s][i] * scale[s] for s in SCALES) * length for i in (0, 1))
    if which == 'forward':
        up = down = max(up, down)
    return pair[0] - down, pair[1] + up


def confirmed(record):
    """Refuses unless at least three have searched, Gemini among them, each with a record, and `supervisor_confirmed` names the
    ruling in docs/reviews that confirms "not found" (ruling 87)."""
    searched = {who for who, where in (record or {}).get('searched', {}).items() if who in SEARCHERS and where}
    ruling = (record or {}).get('supervisor_confirmed')
    named = isinstance(ruling, str) and Path(ruling).name == ruling and ruling.startswith('ruling-') and (RULINGS / ruling).is_file()
    if len(searched) < FEWEST_SEARCHERS or 'Gemini' not in searched or not named:
        raise ValueError('no inferred flap forces: the search is not on record or the supervisor has not confirmed it')


def search_record():
    return json.loads(SEARCH_RECORD.read_text()) if SEARCH_RECORD.exists() else None


def in_scope(which, mach, alpha, angle):
    low, high = compare.ALPHA_BANDS[1]
    if which not in table.LIKE or not 0.0 < mach < TOP_MACH[which] or not low <= alpha <= high or angle not in FLAP_ANGLES:
        raise ValueError(f'{which} flap at {angle} deg, alpha {alpha} deg, Mach {mach}: outside the inferred range')


def flap(found, by, size, which, mach, alpha):
    """Widened ranges [m2, m3] of one flap from the calculated ones {C_N, C_Y, station: (least, most)}."""
    if by['which'] != which:
        raise ValueError(f"the widening of the {by['which']} flap is not that of the {which} flap")
    scale = {'flap': max(map(abs, found['C_N'])), 'body': body_force(size['ship.diameter'] / 2, size['ship.height'], mach, alpha) / 2}
    both_ways = {**by, 'force': {s: (max(v),) * 2 for s, v in by['force'].items()}}          # nothing says which way the side force errs
    return {k: widened_force(v, by, scale) if k == 'C_N' else widened_force(v, both_ways, scale) if k == 'C_Y' else widened_moment(v, by, scale, size['ship.height'], which)
            for k, v in found.items()}


def starship(which, mach, alpha, angle, root, by, record):
    """Ranges of one flap [m2, m3], moments about the places table.STATIONS; between two of them a straight line only widens."""
    in_scope(which, mach, alpha, angle)
    confirmed(record)
    size, _ = table.starship.dimensions()
    return flap(table.with_reading_errors(which, mach, alpha, angle, root), by, size, which, mach, alpha)
