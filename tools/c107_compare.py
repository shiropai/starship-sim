"""C107 comparison of the panel program with wind-tunnel sets A to J (supervisor rulings 49 to 52). It measures the size of the
model error; there is no pass line.

  python3 tools/c107_compare.py prepare DIR   writes DIR/requests.json (shapes and flow directions) and prints the pair counts
  C107_REQUESTS=DIR/requests.json C107_RESULTS=DIR/results.json cargo test --release --manifest-path core/Cargo.toml --test C107_compare_loads
  python3 tools/c107_compare.py report DIR    writes data/reference/c107/comparison.json and prints the summary

The comparison is run once; the output is kept whatever it says. Ruling 53 allows one more run with two corrections (C_A of set A,
second reading of overlapping symbols): add the word `corrected` after DIR; it writes comparison_corrected.json.
"""
import json
import math
import os
import sys

import c107_pairs as pairs
import c107_shapes as shapes

OUTPUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../data/reference/c107/comparison.json')
OUTPUT_CORRECTED = OUTPUT.replace('comparison.json', 'comparison_corrected.json')
GAMMA = 1.4
USABLE, STOP = (0.75, 1.33), (0.5, 2.0)
SHIFT_USABLE, SHIFT_STOP, SHIFT_POINT_ERROR = 0.03, 0.10, 0.03
ERROR_MULTIPLE, FEWEST_POINTS, LOWEST_THETA = 4.0, 3, 15.0
SEGMENTS = ((15.0, 30.0), (30.0, 60.0), (60.0, 90.0))
RATIO_STEP, SHIFT_STEP = 0.05, 0.005
SLOPE_STEP = 0.5  # deg
COMPONENT = {'CN': 1, 'CA': 0, 'Cm': 2}
FLAP_SETS = 'EFGHIJ'
# Shapes run for each set; the first list decides, the second is only listed because the reports leave the value open.
MAIN = {'G': ('area of table 1',), 'I': ('hinge 1386', 'hinge 1390')}
EXTRA = {'G': ('width of figure 3',), 'H': ('fin 4.2 deg',), 'I': ('chord plane',), 'J': ('chord plane',)}


def pitot_cp(mach):
    """Stagnation pressure coefficient behind a normal shock (Rayleigh pitot formula)."""
    g, m2 = GAMMA, mach * mach
    ratio = ((g + 1) ** 2 * m2 / (4 * g * m2 - 2 * (g - 1))) ** (g / (g - 1)) * (1 - g + 2 * g * m2) / (g + 1)
    return 2 / (g * m2) * (ratio - 1)


def shape_of(name, part, angle, variant):
    if name in 'ABCD':
        return {'A': shapes.CYLINDER_A, 'B': shapes.CYLINDER_B, 'C': shapes.BODIES_C.get(part), 'D': shapes.BODIES_D.get(part)}[name]
    if name == 'E':
        return shapes.wing_e(angle) if part == 'wing' else shapes.cone_e(angle)
    if name == 'F':
        return shapes.elevons_f(angle)
    if name == 'G':
        return shapes.lander_g(angle is not None, shapes.LANDER_WIDTHS[variant])
    if name == 'H':
        if part == 'elevons':
            return shapes.hl20_elevon(angle, 4.2) if variant == 'fin 4.2 deg' else shapes.hl20_elevon(angle)
        return {'body flap': shapes.hl20_body_flap, 'skewed flap': shapes.hl20_skewed_flap}[part](angle)
    tilt = None
    if variant == 'chord plane':
        tilt = shapes.SHUTTLE[name]['incidence'] if part == 'elevon' else 0.0
    if part == 'elevon':
        hinge = {'hinge 1386': 1386.0, 'hinge 1390': 1390.0}.get(variant, 1388.0 if name == 'I' else 1386.5)
        return shapes.shuttle_elevons(name, angle, hinge, tilt)
    return shapes.shuttle_body_flap(name, angle, tilt)


def variants(name):
    return MAIN.get(name, ('drawing',)) + EXTRA.get(name, ())


def key(name, part, angle, variant, alpha):
    return f'{name}|{part}|{angle}|{variant}|{alpha:.4f}'


def theta(shape, alpha):
    """Angle between the flow and the windward face of the first flap [deg]; negative on the leeward side."""
    f = shape['flaps'][0]
    k = [b - a for a, b in zip(*f['hinge'])]
    size = math.sqrt(sum(c * c for c in k))
    k = [c / size for c in k]
    c0 = [b - a for a, b in zip(f['hinge'][0], f['tip'][0])]
    t = math.radians(f['angle_deg'])
    cross = lambda u, v: [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
    dot = lambda u, v: sum(a * b for a, b in zip(u, v))
    chord = [w * math.cos(t) + x * math.sin(t) + n * dot(k, c0) * (1 - math.cos(t)) for w, x, n in zip(c0, cross(k, c0), k)]
    n = cross(k, chord)
    a = math.radians(alpha)
    s = -dot(n, (math.cos(a), 0.0, math.sin(a))) / math.sqrt(dot(n, n))
    return math.degrees(math.asin(max(-1.0, min(1.0, s))))


def requests(items):
    out = {}
    for it in items:
        name, part = it['shape']
        for variant in variants(name):
            if 'angles' in it:
                wanted = [(angle, it['alpha']) for angle in it['angles']]
            else:
                wanted = [(None, it['alpha'] + d) for d in (-SLOPE_STEP, 0.0, SLOPE_STEP)]
            for angle, alpha in wanted:
                shape = shape_of(name, part, angle, variant)
                out[key(name, part, angle, variant, alpha)] = {**{k: shape[k] for k in ('body', 'flaps', 'plates', 'reference') if k in shape}, 'alpha_deg': alpha}
    return out


def coefficients(results, name, part, angle, variant, alpha, mach, corrected=False):
    """CA, CN, Cm of the panel program in the report's own reference quantities."""
    shape = shape_of(name, part, angle, variant)
    fx, fz, my = results[key(name, part, angle, variant, alpha)]
    if corrected and shape.get('no_axial'):
        fx = 0.0
    q = pitot_cp(mach) / shape['area']
    return (fx * q, fz * q, my * q / shape['moment_length'])


def body_value(results, it, variant, alpha, corrected):
    name, part = it['shape']
    c = coefficients(results, name, part, None, variant, alpha, pairs.MACH[name], corrected)
    if it['item'] != 'CP':
        return c[COMPONENT[it['item']]]
    shape = shape_of(name, part, None, variant)
    return -c[2] / c[1] * shape['moment_length'] / shape['length']


def evaluate(it, results, variant, corrected=False):
    """The item with the computed value, total error, angle for the segments and its status under rulings 49 to 52."""
    name, part = it['shape']
    alpha, errors = it['alpha'], it['errors']
    if 'angles' not in it:
        at = lambda a: body_value(results, it, variant, a, corrected)
        value = at(alpha)
        steepness = (at(alpha + SLOPE_STEP) - at(alpha - SLOPE_STEP)) / (2 * SLOPE_STEP)
        error = pairs.norm(errors['source'], errors['reading'], errors['alpha'] * steepness)
        angle, shadowed = alpha, False
        area_ratio = None
    else:
        mach = it.get('mach', pairs.MACH.get(name))
        first, second = (coefficients(results, name, part, a, variant, alpha, mach) for a in it['angles'])
        value = (second[COMPONENT[it['item']]] - first[COMPONENT[it['item']]])
        error = pairs.norm(*errors.values())
        angle = max(theta(shape_of(name, part, a, variant), alpha) for a in it['angles'] if a is not None)
        shadowed = angle < LOWEST_THETA
        shape = shape_of(name, part, it['angles'][1], variant)
        area_ratio = shape['area'] / shape['flap_area']
    return {**it, 'calculated': value, 'error': error, 'angle': angle, 'area_ratio': area_ratio, 'variant': variant, **judge(it, value, error, shadowed)}


def judge(it, value, error, shadowed):
    measured = it['value']
    if it['item'] == 'CP':
        return {'result': value - measured, 'kept': error <= SHIFT_POINT_ERROR, 'beyond': False}
    ratio = value / measured if measured else math.inf
    small = abs(measured) < ERROR_MULTIPLE * error
    agrees = abs(value - measured) <= ERROR_MULTIPLE * error
    kept = not (shadowed or it.get('report_only') or (small and agrees))
    beyond = kept and small and (abs(measured) < error or ratio < 0)
    return {'result': ratio, 'kept': kept, 'beyond': beyond}


def outward(low, high, neutral, step):
    down = lambda x: math.floor(x / step + 1e-9) * step
    up = lambda x: math.ceil(x / step - 1e-9) * step
    return round(min(down(low), neutral), 4), round(max(up(high), neutral), 4)


def segment_ranges(rows, shift):
    """Lowest and highest point of each 15-30, 30-60, 60-90 deg segment, rounded outward and extended to no error."""
    out = []
    for low, high in SEGMENTS:
        inside = [r['result'] for r in rows if low - pairs.EDGE <= r['angle'] <= high + pairs.EDGE]
        out.append(outward(min(inside), max(inside), 0.0 if shift else 1.0, SHIFT_STEP if shift else RATIO_STEP) if inside else None)
    return out


def verdict(rows, shift):
    kept = [r for r in rows if r['kept']]
    if not kept:
        return 'report only'
    if any(r['beyond'] for r in kept):
        return 'beyond 0.5-2 (a point below its own error or of opposite sign): stop'
    if len(kept) < FEWEST_POINTS:
        return 'fewer than 3 points: to the supervisor'
    mean = sum(r['result'] for r in kept) / len(kept)
    if shift:
        return 'usable' if abs(mean) <= SHIFT_USABLE else 'stop' if abs(mean) <= SHIFT_STOP else 'not usable'
    if USABLE[0] <= mean <= USABLE[1]:
        return 'usable'
    return 'stop' if STOP[0] <= mean <= STOP[1] else 'not usable'


def summary(rows):
    shift = rows[0]['item'] == 'CP'
    kept = [r for r in rows if r['kept']]
    measured = sum(r['value'] for r in rows)
    total = None if shift else sum(r['calculated'] for r in rows) / measured if measured else None
    return {'points': len(rows), 'kept': len(kept), 'mean': sum(r['result'] for r in kept) / len(kept) if kept else None,
            'verdict': verdict(rows, shift), 'sum_ratio': total, 'sum_flag': total is not None and not USABLE[0] <= total <= USABLE[1],
            'outside_error': sum(abs(r['calculated'] - r['value']) > r['error'] for r in rows),
            'opposite_sign': 0 if shift else sum(r['result'] < 0 for r in rows), 'ranges': segment_ranges(kept, shift)}


def grouped(rows, *names):
    groups = {}
    for r in rows:
        groups.setdefault(tuple(r[n] for n in names), []).append(r)
    return {' '.join(map(str, k)): summary(v) for k, v in groups.items()}


def is_doubtful_f(it):
    return it['set'] == 'F' and it['config'] == 'fig. 9' and it.get('angles') == (-10, 10) and abs(it['alpha'] - 50) < 1


def in_reynolds_band(it):
    return abs(it['reynolds_ratio'] - 1) <= pairs.REYNOLDS_BAND and not pairs.UNCLEAR_REYNOLDS & set(it['runs'])


def collect(corrected=False):
    points = pairs.load_points(corrected)
    flaps, unpaired = pairs.figure_flap_items(points)
    main = pairs.body_items(points) + flaps + pairs.items_i(pairs.I_TOLERANCE, True) + pairs.items_j(True)
    listed = {'I within 0.1 deg, not corrected': pairs.items_i(pairs.I_NARROW, False), 'J mean of all times': pairs.items_j(False)}
    return main, listed, unpaired


def prepare(folder, corrected=False):
    main, listed, unpaired = collect(corrected)
    everything = main + [it for items in listed.values() for it in items]
    with open(os.path.join(folder, 'requests.json'), 'w') as f:
        json.dump(requests(everything), f)
    counts = {}
    for it in main:
        counts[f"{it['set']} {it['item']}"] = counts.get(f"{it['set']} {it['item']}", 0) + 1
    print(counts)
    print('without partner:', unpaired)


def report(folder, corrected=False):
    with open(os.path.join(folder, 'results.json')) as f:
        results = json.load(f)
    main, listed, unpaired = collect(corrected)
    run = lambda items, extra=False: [evaluate(it, results, v, corrected) for it in items for v in (EXTRA.get(it['set'], ()) if extra else MAIN.get(it['set'], ('drawing',)))]
    rows = run(main)
    out = {'note': 'Model error of the panel program, not a validation (supervisor rulings 49 to 52). Ratios are calculated / measured; CP is calculated - measured in body lengths.',
           'by set': grouped(rows, 'set', 'variant', 'item'), 'by control and set': grouped(rows, 'set', 'variant', 'config', 'item'),
           'listed only': {'open dimensions': grouped(run(main, True), 'set', 'variant', 'item'),
                           'F without fig. 9 +10 deg at 50 deg': grouped([r for r in rows if r['set'] == 'F' and not is_doubtful_f(r)], 'set', 'item'),
                           'I with printed RN/L within 10 %': grouped([r for r in rows if r['set'] == 'I' and in_reynolds_band(r)], 'variant', 'item'),
                           **{name: grouped(run(items), 'variant', 'item') for name, items in listed.items()}},
           'repeats of set I': pairs.repeats_i(), 'without partner': unpaired, 'points': rows}
    with open(OUTPUT_CORRECTED if corrected else OUTPUT, 'w') as f:
        json.dump(out, f, indent=1, default=str)
        f.write('\n')
    for part in ('by set', *out['listed only']):
        print('\n' + part)
        for name, s in (out.get(part) or out['listed only'][part]).items():
            mean, total = (f'{s[k]:.3f}' if s[k] is not None else '-' for k in ('mean', 'sum_ratio'))
            print(f"  {name}: {s['kept']}/{s['points']} mean {mean} sum {total}{' FLAG' if s['sum_flag'] else ''} ranges {s['ranges']} outside error {s['outside_error']} -> {s['verdict']}")


if __name__ == '__main__':
    {'prepare': prepare, 'report': report}[sys.argv[1]](sys.argv[2], sys.argv[3:] == ['corrected'])
