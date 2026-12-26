"""C107: ranges of the mean flap pressure coefficient c(theta) = Cp / Cp,max from the frozen wind-tunnel increments.
Method: docs/findings/C107_flap_analog_method.md and supervisor ruling 56. ANALOG, unofficial; not a validation.

  python3 tools/c107_flap_ranges.py run     reads the measurements ONCE and writes data/reference/c107/flap_ranges.json;
                                            refuses if that file exists

c is the NET coefficient of both faces of a flap: the rear face was not measured apart and is contained in the increments,
so its pressure must not be added again on the Ship (ruling 56, addition 3).

This file is the solver: geometry of one deflection, bounds by linear programming, leave-one-report-out, stop conditions.
tools/c107_flap_ranges_check.py tests it on made-up data, tools/c107_flap_ranges_rehearsal.py on the calculated increments. Two sets of rules are run on the same
bounds: the changed rules of ruling 56 additions 4 and 5 (the result) and the first rules (listed only). Needs numpy and scipy.
"""
import json
import math
import os
import statistics
import sys
from bisect import bisect_right

import numpy as np
from scipy.optimize import linprog

import c107_compare as compare
import c107_pairs as pairs

FOLDER = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../data/reference/c107')
SOURCE, OUTPUT = (os.path.join(FOLDER, n) for n in ('comparison_corrected.json', 'flap_ranges.json'))
# Nodes [deg] of the two broken lines (ruling 56, change 7 and addition 2: 66 deg ends the cross-checked range, so that
# nothing below it leans on 75 deg). The bounds are reported at the nodes of the finer line, which include the coarser ones.
LINES = ((0.0, 15.0, 30.0, 45.0, 60.0, 66.0, 75.0, 90.0),
         (0.0, 7.5, 15.0, 22.5, 30.0, 37.5, 45.0, 52.5, 60.0, 66.0, 75.0, 82.5, 90.0))
GRID = LINES[1]
LEEWARD_HIGH = 0.04  # ruling 56, question 3; recomputed by leeward_edge() below
WIDEST_NODE = 1.0  # wider than 0 to Cp,max: not determined (change 4)
CLEAR = 4.0  # increments above this many errors must lie inside the prediction themselves (change 5)
LARGEST_THETA, CHECKED_THETA = 85.0, 66.0
KEY_NODES, LARGEST_RATIO, LARGEST_RELAXATION, UNCHECKED_SHARE = (30.0, 45.0, 60.0), 10.0, 0.5, 0.5
REPORTS = ('E', 'F', 'H', 'I')
# changed rules, ruling 56 additions 4 and 5
CHECKED_NODES = (37.5, 45.0, 52.5, 60.0)
EXTENDED_BELOW = 22.5  # deg, below this the range of set F is carried on (addition 4, point 2)
DECIDING_REPORTS, FEWEST_CHECKED = ('F', 'I'), 3
END_TOLERANCE = 0.5  # deg past the last determined node, as for the segments of the comparison
SAMPLES = 60  # per flap side, for the part of a flap behind the body


def vacuum(mach):
    return -2 / (compare.GAMMA * mach * mach) / compare.pitot_cp(mach)


# ---- leeward upper limit: flat plate at alpha, then an edge that turns the flow back to the free stream (ruling 56) ----

def prandtl_meyer(mach):
    r, m = math.sqrt((compare.GAMMA + 1) / (compare.GAMMA - 1)), math.sqrt(mach * mach - 1)
    return r * math.atan(m / r) - math.atan(m)


def bisect(f, low, high):
    for _ in range(100):
        middle = (low + high) / 2
        low, high = (middle, high) if (f(middle) > 0) == (f(low) > 0) else (low, middle)
    return (low + high) / 2


def leeward_edge(mach, alpha_deg):
    """c on a surface parallel to the free stream behind a plate at alpha: attached oblique shock (weak), then expansion by alpha."""
    g, a = compare.GAMMA, math.radians(alpha_deg)
    turn = lambda b: math.atan(2 / math.tan(b) * (mach**2 * math.sin(b)**2 - 1) / (mach**2 * (g + math.cos(2 * b)) + 2))
    angles = np.linspace(math.asin(1 / mach) + 1e-9, math.pi / 2 - 1e-9, 20001)
    peak = max(angles, key=turn)
    if turn(peak) < a:
        raise ValueError('shock detached')
    b = bisect(lambda x: turn(x) - a, float(angles[0]), float(peak))
    n2 = (mach * math.sin(b))**2
    pressure = 1 + 2 * g / (g + 1) * (n2 - 1)
    behind = math.sqrt((1 + (g - 1) / 2 * n2) / (g * n2 - (g - 1) / 2)) / math.sin(b - a)
    after = bisect(lambda m: prandtl_meyer(m) - prandtl_meyer(behind) - a, behind, 200.0)
    total = lambda m: 1 + (g - 1) / 2 * m * m
    pressure *= (total(behind) / total(after))**(g / (g - 1))
    return (pressure - 1) * 2 / (g * mach**2) / compare.pitot_cp(mach)


# ---- geometry of one state ----

def turned(flap):
    """Hinge and turned tip corners of a flap, as the panel program turns them (Rodrigues)."""
    hinge, tip = np.array(flap['hinge'], float), np.array(flap['tip'], float)
    k = (hinge[1] - hinge[0]) / np.linalg.norm(hinge[1] - hinge[0])
    t = math.radians(flap['angle_deg'])
    turn = lambda v: v * math.cos(t) + np.cross(k, v) * math.sin(t) + k * (k @ v) * (1 - math.cos(t))
    return hinge, np.array([hinge[0] + turn(p - hinge[0]) for p in tip]), k


def behind_body(points, body, flow):
    """True where the line upstream of a point meets the body of revolution."""
    if not body:
        return np.zeros(len(points), bool)
    x, r = np.array(body, float).T
    steps = np.linspace(1e-3, 1.0, 400) * 2 * (x[-1] - x[0])
    along = points[:, None, :] - steps[None, :, None] * flow
    radius = np.interp(along[..., 0], x, r, left=-1.0, right=-1.0)
    return (np.hypot(along[..., 1], along[..., 2]) < radius).any(1)


def behind_plate(points, plate, flow):
    """True where the line upstream of a point crosses a flat plate given by its hinge and tip corners."""
    corners = np.array([plate['hinge'][0], plate['hinge'][1], plate['tip'][1], plate['tip'][0]], float)
    normal = np.cross(corners[1] - corners[0], corners[3] - corners[0])
    across = flow @ normal
    if abs(across) < 1e-12:
        return np.zeros(len(points), bool)
    distance = (points - corners[0]) @ normal / across
    at_plate = points - distance[:, None] * flow
    sides = np.stack([np.cross(np.roll(corners, -1, 0)[i] - corners[i], at_plate - corners[i]) @ normal for i in range(4)])
    return (distance > 1e-9) & ((sides >= -1e-12).all(0) | (sides <= 1e-12).all(0))


def state(shape, alpha):
    """Parts of the flap load as (theta, factors for CA, CN, Cm), before Cp,max; theta None = leeward range.

    A flap folded away from the flow can still meet it with its other face where nothing ahead shades it: that part is
    pushed the other way with c(|theta|)."""
    a = math.radians(alpha)
    flow = np.array([math.cos(a), 0.0, math.sin(a)])
    theta = compare.theta(shape, alpha)
    free, hidden = np.zeros(3), np.zeros(3)
    facing = 1.0 if theta > 0 else -1.0
    s = (np.arange(SAMPLES) + 0.5) / SAMPLES
    u, v = (g.ravel() for g in np.meshgrid(s, s))
    for flap in shape['flaps']:
        hinge, tip, k = turned(flap)
        corner = lambda w: hinge[0] + w[0] * (hinge[1] - hinge[0]) + w[1] * (tip[0] - hinge[0]) + w[0] * w[1] * (tip[1] - tip[0] - hinge[1] + hinge[0])
        points = np.stack([corner((p, q)) for p, q in zip(u, v)])
        du = (hinge[1] - hinge[0]) + v[:, None] * (tip[1] - tip[0] - hinge[1] + hinge[0])
        dv = (tip[0] - hinge[0]) + u[:, None] * (tip[1] - tip[0] - hinge[1] + hinge[0])
        area = np.linalg.norm(np.cross(du, dv), axis=1) / SAMPLES**2
        normal = np.cross(k, (tip[0] - hinge[0] + tip[1] - hinge[1]) / 2)
        force = -normal / np.linalg.norm(normal)
        arm = points - np.array(shape['reference'], float)
        shares = np.stack([np.full(len(area), force[0]), np.full(len(area), force[2]),
                           (arm[:, 2] * force[0] - arm[:, 0] * force[2]) / shape['moment_length']]) * area / shape['area']
        shaded = behind_body(points, shape.get('body'), flow)
        if theta <= 0:
            shaded = np.logical_or.reduce([shaded] + [behind_plate(points, q, flow) for q in shape.get('plates', ())])
        free, hidden = free + facing * shares[:, ~shaded].sum(1), hidden + shares[:, shaded].sum(1)
    return ((abs(theta), free), (None, hidden))


def terms(item, variant):
    """Increment = sum of factor * c(theta) over the terms; theta None means the leeward range."""
    name, part = item['shape']
    mach = item.get('mach') or pairs.MACH[name]
    column, out = compare.COMPONENT[item['item']], []
    for angle, sign in zip(item['angles'], (-1, 1)):
        if angle is None:  # model without the flap
            continue
        scale = sign * compare.pitot_cp(mach)
        out += [(theta, scale * factors[column]) for theta, factors in state(compare.shape_of(name, part, angle, variant), item['alpha']) if factors.any()]
    return tuple(out), mach


# ---- bounds of one control surface ----

def weights(theta, nodes):
    """Row that interpolates the broken line at theta."""
    return np.array([np.interp(theta, nodes, unit) for unit in np.eye(len(nodes))])


def rows(points, nodes):
    """Matrix and limits: low <= A c <= high for every point, the leeward terms taken over their whole range."""
    a, low, high = [], [], []
    for p in points:
        row, least, most = np.zeros(len(nodes)), 0.0, 0.0
        for theta, factor in p['terms']:
            if theta is None:
                ends = (factor * vacuum(p['mach']), factor * LEEWARD_HIGH)
                least, most = least + min(ends), most + max(ends)
            else:
                row = row + factor * weights(theta, nodes)
        a.append(row)
        low.append(p['value'] - p['error'] - most)
        high.append(p['value'] + p['error'] - least)
    return np.array(a), np.array(low), np.array(high)


def solve(objective, a, low, high, limits):
    result = linprog(objective, A_ub=np.vstack([a, -a]), b_ub=np.concatenate([high, -low]), bounds=limits, method='highs')
    if result.status == 3:
        return -math.inf
    if result.status != 0:
        raise RuntimeError(result.message)
    return result.fun


def bounds(points, nodes):
    """Smallest common relaxation e and the (low, high) of c at every GRID angle, all errors widened by 2 e (change 1)."""
    least = min(vacuum(p['mach']) for p in points)
    limits = [(least, LEEWARD_HIGH)] + [(least, None)] * (len(nodes) - 1)
    a, low, high = rows(points, nodes)
    size = float(np.abs(a).max()) or 1.0  # scaled, so that the solver's tolerance is small beside the errors
    a, low, high = a / size, low / size, high / size
    widened = np.vstack([np.hstack([a, -np.ones((len(a), 1))]), np.hstack([-a, -np.ones((len(a), 1))])])
    first = linprog(np.eye(len(nodes) + 1)[-1], A_ub=widened, b_ub=np.concatenate([high, -low]), bounds=limits + [(0, None)], method='highs')
    if first.status != 0:
        raise RuntimeError(first.message)
    e = first.fun
    margin = 2 * e + 1e-9
    out = []
    for theta in GRID:
        w = weights(theta, nodes)
        out.append((solve(w, a, low - margin, high + margin, limits), -solve(-w, a, low - margin, high + margin, limits)))
    return e * size, out


def union(ranges):
    return [(min(r[i][0] for r in ranges), max(r[i][1] for r in ranges)) for i in range(len(GRID))]


def piece(points_by_variant):
    """Bounds of one control surface: all variants of the open dimensions and both lines, united; None = not determined."""
    results = [bounds(points, nodes) for points in points_by_variant.values() for nodes in LINES]
    united = union([r[1] for r in results])
    e = max(r[0] for r in results)
    typical = statistics.median(abs(p['value']) for p in next(iter(points_by_variant.values())))
    return {'relaxation': e, 'median_increment': typical, 'consistent': bool(e <= LARGEST_RELAXATION * typical),
            'range': [r if r[1] - r[0] <= WIDEST_NODE else None for r in united], 'raw': united}


def finite(value):
    """The same data with null for a missing bound, since JSON has no infinity."""
    if isinstance(value, dict):
        return {k: finite(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [finite(v) for v in value]
    return None if isinstance(value, float) and not math.isfinite(value) else value


# ---- all surfaces together ----

def combined(pieces, fewest_reports, without=None):
    """Union over the surfaces that determine a node, for nodes determined by enough reports."""
    out = []
    for i in range(len(GRID)):
        found = [(name[0], p['range'][i]) for name, p in pieces.items() if name[0] != without and p['range'][i] is not None]
        enough = len({report for report, _ in found}) >= fewest_reports
        out.append((min(r[0] for _, r in found), max(r[1] for _, r in found)) if enough else None)
    return out


def nodes_around(theta):
    """(index, weight) of the nodes that give the value at theta."""
    i = min(bisect_right(GRID, theta) - 1, len(GRID) - 2)
    share = (theta - GRID[i]) / (GRID[i + 1] - GRID[i])
    return [(k, w) for k, w in ((i, 1 - share), (i + 1, share)) if w > 1e-9]


def at(table, theta, tolerance=0.0):
    """Range at theta from the two nodes around it, None if one of them is missing; up to `tolerance` past the last
    determined node its own value is used."""
    around = nodes_around(theta)
    first, last = around[0][0], around[-1][0]
    if table[last] is None and table[first] is not None and theta - GRID[first] < tolerance:
        return table[first]
    needed = [(table[k], w) for k, w in around]
    if any(r is None for r, _ in needed):
        return None
    return tuple(sum(r[side] * w for r, w in needed) for side in (0, 1))


def prediction(point, table, w=0.0, tolerance=0.0):
    """Lowest and highest increment; the leeward range is an assumption and is not widened by w."""
    low = high = 0.0
    for theta, factor in point['terms']:
        c = (vacuum(point['mach']), LEEWARD_HIGH)
        if theta is not None:
            found = at(table, theta, tolerance)
            if found is None:
                return None
            c = (max(found[0] - w, vacuum(point['mach'])), found[1] + w)
        ends = [factor * v for v in c]
        low, high = low + min(ends), high + max(ends)
    return low, high


def is_clear(point):
    return abs(point['value']) > CLEAR * point['error']


def held(point, limits):
    slack = 1e-9 if is_clear(point) else point['error']
    return limits[0] - slack <= point['value'] <= limits[1] + slack


def widening(point, table, tolerance=0.0):
    """Smallest w that holds the point; None = cannot be checked; inf = no w does (leeward terms or vacuum in the way)."""
    if prediction(point, table, 0.0, tolerance) is None:
        return None
    fits = lambda w: held(point, prediction(point, table, w, tolerance))
    if fits(0.0):
        return 0.0
    if not fits(100.0):
        return math.inf
    low, high = 0.0, 100.0
    for _ in range(60):
        middle = (low + high) / 2
        low, high = (low, middle) if fits(middle) else (middle, high)
    return high


def tally(points, table, tolerance=0.0):
    found = [(p, widening(p, table, tolerance)) for p in points]
    finite = [w for _, w in found if w is not None and w != math.inf]
    clear = [w for p, w in found if is_clear(p)]
    return {'points': len(found), 'held': sum(w == 0.0 for w in finite), 'not_checkable': sum(w is None for _, w in found),
            'never_held': sum(w == math.inf for _, w in found), 'clear': len(clear), 'clear_not_checkable': sum(w is None for w in clear),
            'clear_never_held': sum(w == math.inf for w in clear),
            'widening': max(finite, default=0.0)}


def flattened(surfaces, name=None):
    return [p for key, variants in surfaces.items() if name in (None, key[0]) for points in variants.values() for p in points]


def allowed_nodes(moments):
    """Which nodes each surface may set, fixed before the measurements are read (addition 4, point 1): from the CALCULATED
    increments above CLEAR errors, from the node nearest to the smallest of their larger angles to the node nearest to the
    largest one (addition 5), where the calculated increments determine c. The surface that starts lowest also serves the angles below, report only (point 2)."""
    spans, found = {}, {}
    for key, variants in moments.items():
        made = {v: [{**p, 'value': p['calculated']} for p in points] for v, points in variants.items()}
        largest = [max((t for t, _ in p['terms'] if t is not None), default=0.0) for p in next(iter(made.values())) if is_clear(p)]
        if largest:
            nearest = lambda angle: min(GRID, key=lambda t: abs(t - angle))
            spans[key], found[key] = (nearest(min(largest)), nearest(max(largest))), piece(made)['range']
    allowed = {k: [t for t, r in zip(GRID, found[k]) if r is not None and spans[k][0] <= t <= spans[k][1]] for k in spans}
    allowed = {k: nodes for k, nodes in allowed.items() if nodes}
    if allowed:
        lowest = min(allowed, key=lambda k: allowed[k][0])
        below = [t for t, r in zip(GRID, found[lowest]) if r is not None and t < allowed[lowest][0]]
        allowed[lowest] = below + allowed[lowest]
    return allowed


def clear_checked(surfaces_of_report, table):
    """Clear increments the table can check, each increment once: the variant that checks the fewest counts."""
    return sum(min(sum(widening(p, table, END_TOLERANCE) is not None for p in points if is_clear(p)) for points in variants.values())
               for variants in surfaces_of_report)


def analyse_changed(moments, others, pieces, allowed):
    """The result: rules of ruling 56 additions 4 and 5. Nodes set by one report only are given too, for reporting only."""
    limited = {k: {**pieces[k], 'range': [r if t in nodes else None for t, r in zip(GRID, pieces[k]['range'])]} for k, nodes in allowed.items()}
    left_out = {}
    for r in sorted({key[0] for key in moments}):
        table = combined(limited, 1, without=r)
        short = [v if t >= EXTENDED_BELOW else None for t, v in zip(GRID, table)]
        own = [variants for key, variants in moments.items() if key[0] == r]
        left_out[r] = {**tally(flattened(moments, r), table, END_TOLERANCE), 'clear_checked_once_per_point': clear_checked(own, table),
                       'clear_checked_without_extension': clear_checked(own, short)}
    base = combined(limited, 1)
    counts = [len({k[0] for k, p in limited.items() if p['range'][i] is not None}) for i in range(len(GRID))]
    force_check = tally([p for p in flattened(others) if is_clear(p)], base, END_TOLERANCE)
    w = max([t['widening'] for t in left_out.values()] + [force_check['widening']])
    final = [None if r is None else (r[0] - w, r[1] + w) for r in base]
    checked = [r if n >= 2 else None for r, n in zip(final, counts)]
    kept = [s for s in stops(limited, left_out, checked, CHECKED_NODES, CHECKED_NODES) if not s.startswith('5')]
    kept += [f'5: fewer than {FEWEST_CHECKED} clear points of {r} are checked by the others' for r in DECIDING_REPORTS
             if left_out.get(r, {}).get('clear_checked_once_per_point', 0) < FEWEST_CHECKED]
    return {'allowed_nodes': {' '.join(k): v for k, v in allowed.items()}, 'left_out': left_out, 'force_check': force_check, 'widening': w,
            'base': base, 'reports_per_node': counts, 'final': final, 'stop': sorted(kept)}


def analyse(moments, others, pieces=None):
    """The first rules (additions 1 to 3), listed only. moments, others: {(report, surface): {variant: points}};
    C_m sets the ranges, C_N and C_A only check them (change 3)."""
    pieces = pieces or {key: piece(variants) for key, variants in moments.items()}
    reports = sorted({key[0] for key in moments})
    left_out = {r: tally(flattened(moments, r), combined(pieces, 1, without=r)) for r in reports}
    w = max(t['widening'] for t in left_out.values())
    base = combined(pieces, 2)
    forces = [p for p in flattened(others) if is_clear(p)]
    force_check = tally(forces, base)
    w = max(w, force_check['widening'])
    final = [None if r is None else (r[0] - w, r[1] + w) for r in base]
    return {'pieces': pieces, 'left_out': left_out, 'force_check': force_check, 'widening': w, 'base': base, 'final': final,
            'stop': stops(pieces, left_out, final)}


def stops(pieces, left_out, final, middle_nodes=tuple(t for t in GRID if 30.0 <= t <= 60.0), key_nodes=KEY_NODES):
    """Stop conditions of method section 7 as changed by ruling 56; half and ten times are engineering judgement without source."""
    middle = [(t, r) for t, r in zip(GRID, final) if t in middle_nodes]
    key = [(t, r) for t, r in middle if t in key_nodes]
    out = [f'1: low end not above 0 at {t} deg' for t, r in middle if r is not None and r[0] <= 0]
    out += [f'2: not determined by two reports at {t} deg' for t, r in key if r is None]
    out += [f"3: relaxation of {' '.join(k)} above half its median increment" for k, p in pieces.items() if not p['consistent']]
    out += [f'4: high / low above {LARGEST_RATIO:.0f} at {t} deg' for t, r in key if r is not None and (r[0] <= 0 or r[1] / r[0] > LARGEST_RATIO)]
    out += [f'5: half or more of the clear points of {r} cannot be checked' for r, t in left_out.items()
            if t['clear'] and t['clear_not_checkable'] >= UNCHECKED_SHARE * t['clear']]
    out += [f'6: {t["clear_never_held"]} clear points of {r} are held by no widening' for r, t in left_out.items() if t['clear_never_held']]
    return out


def lookup(result, theta, mach):
    """c range for the Ship at one theta from the changed rules; `report_only` marks angles without a cross-check."""
    if theta > LARGEST_THETA:
        raise ValueError(f'theta {theta} deg above {LARGEST_THETA}: no measurement')
    if theta <= 0:
        return {'low': vacuum(mach), 'high': LEEWARD_HIGH, 'report_only': False, 'leeward': True}
    found = at(result['final'], theta, END_TOLERANCE)
    if found is None:
        raise ValueError(f'theta {theta} deg: no report determines c')
    single = any(result['reports_per_node'][k] == 1 for k, _ in nodes_around(theta))
    return {'low': max(found[0], vacuum(mach)), 'high': found[1], 'report_only': single or theta > CHECKED_THETA, 'leeward': False}


def hinge_moment(*_):
    raise ValueError('no hinge moment: the pressure distribution on the flaps was not measured (ruling 56, addition 1)')


# ---- the one run on the measurements ----

def frozen_items():
    """Flap increments of the corrected comparison, one row per item and variant."""
    with open(SOURCE) as f:
        return [p for p in json.load(f)['points'] if p.get('angles')]


def surface_of(row):
    return row['set'], row['config']


def surfaces(found, quantities, sets):
    """Groups rows by surface and variant; variants that were only listed in the comparison are added here."""
    out, seen = {}, set()
    for row in found:
        if row['set'] not in sets or row['item'] not in quantities:
            continue
        # the frozen file holds one row per main variant; each increment is taken once and all variants are built again
        name = (row['set'], row['config'], row['item'], row['alpha'], tuple(row['angles']), tuple(row.get('runs') or ()))
        if name in seen:
            continue
        seen.add(name)
        for variant in compare.variants(row['set']):
            t, mach = terms(row, variant)
            out.setdefault(surface_of(row), {}).setdefault(variant, []).append({'value': row['value'], 'calculated': sum(f * math.sin(math.radians(x))**2 for x, f in t if x is not None),
                                                                                    'error': row['error'], 'terms': t, 'mach': mach})
    return out


def run():
    if os.path.exists(OUTPUT):
        raise SystemExit('flap_ranges.json exists: the measurements are used once (ruling 56)')
    found = frozen_items()
    moments, others = surfaces(found, ('Cm',), REPORTS), surfaces(found, ('CN', 'CA'), REPORTS)
    allowed = allowed_nodes(moments)
    pieces = {key: piece(variants) for key, variants in moments.items()}
    result, first = analyse_changed(moments, others, pieces, allowed), analyse(moments, others, pieces)
    by_mach = {}
    for key, variants in moments.items():
        if key[0] == 'I':
            for m in sorted({pairs.nominal_mach(p['mach']) for p in variants['hinge 1386']}):
                chosen = {v: [p for p in points if pairs.nominal_mach(p['mach']) == m] for v, points in variants.items()}
                by_mach[f'{key[1]} Mach {m}'] = piece(chosen)
    listed = {' '.join(k): tally([p for ps in v.values() for p in ps], result['final'])
              for k, v in surfaces(found, ('Cm',), ('G', 'J')).items()}
    first = {k: v for k, v in first.items() if k != 'pieces'}
    text = {'note': 'ANALOG, unofficial, not a validation. c = Cp / Cp,max of a flap against theta (deg); method docs/findings/C107_flap_analog_method.md, ruling 56. Not blind.',
            'disclosure': 'The rules were changed twice (ruling 56 additions 4 and 5, the second time after a rehearsal) after the program was committed and before the measurements were read, on calculated increments, errors and angles only; the author had seen the measured increments before.',
            'grid_deg': GRID, 'result': result, 'first_rules_listed_only': first, 'pieces': {' '.join(k): p for k, p in pieces.items()}, 'report_only_I_by_mach': by_mach, 'report_only_G_J': listed}
    with open(OUTPUT, 'x') as f:
        json.dump(finite(text), f, indent=1, allow_nan=False)
        f.write('\n')
    print('stop conditions met:', result['stop'] or 'none', '| first rules:', first['stop'] or 'none')


if __name__ == '__main__':
    if sys.argv[1:] != ['run']:
        raise SystemExit(__doc__)
    run()
