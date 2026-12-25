"""Normal force of the full stack at low speed and large angle, C111 (rulings 99 and 102; docs/findings/C111_ascent_control_method.md, sections 2 and 4).

    python3 tools/c111_low_speed.py            writes data/reference/c111/low_speed.json
    python3 tools/c111_low_speed.py --check    recomputes, compares, and runs the checks

slow   below Mach 0.3, 0 to 105 deg: the formula of part 2d, bare body, both ends. Past 90 deg the stream comes from the tail: the crossflow term is that
       of 180 deg - angle at the centre of the side area; the slender-body term is gone, or as large and at the tail (x = 0). Both are run.
wide   Mach 0.3 to 0.4, 15 to 30 deg: the same formula, with the corrections of the main table at 15 deg and the same Mach number, which only widen.
flaps  least 0, most: upper end of the plate x area; in `wide` no less than the main table at 15 deg.
Nothing measured to compare with. Fixed before any trim, margin or trajectory of C111.
"""
import json
import math
import random
import sys
from pathlib import Path

import c107_ascent_formula as formula
import c107_ascent_starship as starship
import c107_plates as plates

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / 'data/reference/c111/low_speed.json'
MAIN = ROOT / 'data/reference/c107/ascent/starship_table.json'
SLOW_MACHS, WIDE_MACHS = (0.1, 0.2, 0.3), (0.3, 0.4)
SLOW_ANGLES = (0.0, 0.25, 0.5, 1.0, 1.5, 2.0, 2.5, *(float(i) for i in range(3, 11)), 12.5, 15.0, 17.5, *(5.0 * i for i in range(4, 22)))
WIDE_ANGLES, WIDE_FLAP_ANGLES = (15.0, 17.5, 20.0, 22.5, 25.0, 27.5, 30.0), tuple(2.5 * i for i in range(13))
JOINT, SQUARE = 15.0, 90.0
TAILS = ('gone', 'at the tail')
SEED, POINTS, NARROWER = 102, 2000, 0.005


def split(shape, mach, angle):
    """{end: (crossflow term, slender-body term)} up to 90 deg, from the values of part 2d."""
    slender = formula.at_zero(shape, mach)[0] / 2 * math.sin(2 * math.radians(angle)) * math.cos(math.radians(angle) / 2)
    return {end: (cn - slender, slender) for end, (cn, _) in starship.lowest_and_highest(shape, mach, angle).items()}


def body(shape, mach, angle, tail):
    """{end: (C_N, height above the base)}; at 0 deg C_N is 0 and the height that of the slender-body term."""
    top, side = shape['length'] - shape['x_potential'], shape['length'] - shape['x_plan']
    if angle == 0.0:
        return {end: (0.0, top) for end in formula.ENDS}
    out = {}
    for end, (cross, slender) in split(shape, mach, min(angle, 180.0 - angle)).items():
        if angle > SQUARE:
            slender, top = (slender if tail == TAILS[1] else 0.0), 0.0
        out[end] = (cross + slender, (cross * side + slender * top) / (cross + slender))
    return out


def main_joint(main, mach, nose, end):
    """Main table at 15 deg: (factors on C_N, shifts of the station), never inwards."""
    e = main['body'][f'{mach:g}'][f'{JOINT:g}'][nose][end]
    factors, shifts = [v / e['C_N'] for v in e['C_N limits']], [v - e['station'] for v in e['station limits']]
    return (min(1.0, factors[0]), max(1.0, factors[1])), (min(0.0, shifts[0]), max(0.0, shifts[1]))


def flap_most(which, mach, angle):
    """Both flaps on 63.6 m2: every measured geometry, each flap alone or mirrored in the body, blown across or along its span."""
    seen = min(angle, 180.0 - angle)
    if seen == 0.0:
        return 0.0
    area, out = starship.stack('one')['area'], 0.0
    for case in starship.flap_cases(which):
        panels, alone = starship.wing_of(case)['panels'], 2 * case['span'] / (case['chord'] + case['tip'])
        out = max(out, *(plates.plate(a, mach, seen)[1] * panels / area for a in (alone, 2 * alone, 1 / alone, 1 / (2 * alone))))
    return out


def main_flap(main, which, plane, angle_open, mach, angle):
    """Upper limit of the main table at this angle, at most 15 deg."""
    rows = main['flaps'][which][angle_open][plane][f'{mach:g}']
    points = [(float(a), 0.0 if a == '0' else max(e['C_N limits'][1] for e in roots.values())) for a, roots in rows.items()]
    return plates.interpolate(points, min(angle, JOINT))


def slow_table(shapes):
    def grid(tail, end, which, pick):
        return [[pick(body(shape, m, a, tail)[end][which] for shape in shapes.values()) for a in SLOW_ANGLES] for m in SLOW_MACHS]
    names = {'C_N least': (0, min), 'C_N most': (0, max), 'station rearmost': (1, min), 'station foremost': (1, max)}
    return {'mach': SLOW_MACHS, 'angle deg': SLOW_ANGLES, 'body': {tail: {end: {n: grid(tail, end, *how) for n, how in names.items()} for end in formula.ENDS} for tail in TAILS},
            'flaps most': {w: [[flap_most(w, m, a) for a in SLOW_ANGLES] for m in SLOW_MACHS] for w in ('forward', 'aft')}}


def wide_table(shapes, main):
    def entry(mach, angle, end):
        every = []
        for nose, shape in shapes.items():
            (cn, station), (factors, shifts) = body(shape, mach, angle, TAILS[0])[end], main_joint(main, mach, nose, end)
            every.append((cn * factors[0], cn * factors[1], station + shifts[0], station + shifts[1]))
        least, most, rear, fore = zip(*every)
        return min(least), max(most), min(rear), max(fore)
    names = ('C_N least', 'C_N most', 'station rearmost', 'station foremost')
    grid = {end: [[entry(m, a, end) for a in WIDE_ANGLES] for m in WIDE_MACHS] for end in formula.ENDS}
    flaps = {w: {o: {p: [[max(flap_most(w, m, a), main_flap(main, w, p, o, m, a)) for a in WIDE_FLAP_ANGLES] for m in WIDE_MACHS] for p in starship.PLANES}
                 for o in main['flaps'][w]} for w in ('forward', 'aft')}
    return {'mach': WIDE_MACHS, 'angle deg': WIDE_ANGLES, 'flap angle of attack deg': WIDE_FLAP_ANGLES,
            'body': {end: {n: [[e[i] for e in row] for row in rows] for i, n in enumerate(names)} for end, rows in grid.items()}, 'flaps most': flaps}


def rounded(value):
    if isinstance(value, dict):
        return {k: rounded(v) for k, v in value.items()}
    return [rounded(v) for v in value] if isinstance(value, (list, tuple)) else round(value, 5) if isinstance(value, float) else value


def result():
    shapes, main = {n: starship.stack(n) for n in starship.NOSES}, json.loads(MAIN.read_text())
    return rounded({'note': 'Formula, not validated. Coefficients on 63.6 m2, station in m above the base of the booster. Conclusions that use it: at most "not verified".',
                    'flags': ['nothing measured to compare with', 'no grid fins', 'past 90 deg: slender-body term gone or at the tail, run both',
                              'launch tower and ground (shelter or speed-up of the wind), side force of one-sided vortices and the hold-down clamps left out'],
                    'slow': slow_table(shapes), 'wide': wide_table(shapes, main)})


def at(table, machs, angles, mach, angle):
    column = lambda row: plates.interpolate(list(zip(angles, row)), angle)
    return plates.interpolate([(m, column(row)) for m, row in zip(machs, table)], mach)


def narrowest(found):
    """Largest share by which the interpolated pair lies inside the pair of the formula, over random points."""
    rng, shapes, worst = random.Random(SEED), {n: starship.stack(n) for n in starship.NOSES}, 0.0
    slow, wide, main = found['slow'], found['wide'], json.loads(MAIN.read_text())
    for i in range(POINTS):
        end, is_wide = rng.choice(formula.ENDS), i % 4 == 0
        part, machs, top = (wide, WIDE_MACHS, (15.0, 30.0)) if is_wide else (slow, SLOW_MACHS, (0.0, 105.0))
        mach, angle, tail = rng.uniform(machs[0], machs[-1]), rng.uniform(*top), rng.choice(TAILS)
        table = part['body'][end] if is_wide else part['body'][tail][end]
        pairs = []
        for nose, shape in shapes.items():
            cn = body(shape, mach, angle, tail)[end][0]
            factors = [plates.interpolate([(m, main_joint(main, m, nose, end)[0][k]) for m in WIDE_MACHS], mach) for k in (0, 1)] if is_wide else (1.0, 1.0)
            pairs.append((cn * factors[0], cn * factors[1]))
        least, most = min(p[0] for p in pairs), max(p[1] for p in pairs)
        got = [at(table[k], machs, part['angle deg'], mach, angle) for k in ('C_N least', 'C_N most')]
        worst = max(worst, got[0] / least - 1 if end == 'low' else 0.0, 1 - got[1] / most if end == 'high' else 0.0)
    return worst


def checks(found):
    slow, wide, main = found['slow'], found['wide'], json.loads(MAIN.read_text())
    i90 = SLOW_ANGLES.index(90.0)
    gone, tail = (slow['body'][t] for t in TAILS)
    yield 'the stored slow rows of part 2d are the same', all(
        math.isclose(gone[end]['C_N most'][SLOW_MACHS.index(float(m))][SLOW_ANGLES.index(float(a))], max(e[end]['C_N'] for e in noses.values()), rel_tol=2e-4, abs_tol=2e-4)
        for m, rows in main['slow']['body'].items() for a, noses in rows.items() for end in formula.ENDS)
    yield 'up to 90 deg the tail makes no difference', all(gone[e][k][m][:i90 + 1] == tail[e][k][m][:i90 + 1] for e in formula.ENDS for k in gone[e] for m in range(len(SLOW_MACHS)))
    shape = starship.stack('one')
    near = [[body(shape, 0.2, a, t)['high'] for a in (90.0, 90.0 + 1e-6)] for t in TAILS]
    yield 'at 90 deg both ways past it start from the same force and place', all(math.isclose(a[i], b[i], rel_tol=1e-6) for a, b in near for i in (0, 1))
    yield 'crossflow is symmetric about 90 deg', all(math.isclose(split(shape, 0.2, 80.0)[e][0], body(shape, 0.2, 100.0, TAILS[0])[e][0], rel_tol=1e-9) for e in formula.ENDS)
    limits = lambda m, e, key, i, pick: pick(n[e][key][i] for n in main['body'][f'{m:g}']['15'].values())
    yield 'at 15 deg `wide` is the main table', all(
        math.isclose(wide['body'][e][k][j][0], limits(m, e, key, i, pick), rel_tol=5e-4) for j, m in enumerate(WIDE_MACHS) for e in formula.ENDS
        for k, key, i, pick in (('C_N least', 'C_N limits', 0, min), ('C_N most', 'C_N limits', 1, max), ('station rearmost', 'station limits', 0, min), ('station foremost', 'station limits', 1, max)))
    yield 'flaps: never less than the main table at 15 deg', all(row[-1] >= main_flap(main, w, p, o, m, 15.0) - 1e-5 for w, by in wide['flaps most'].items() for o, planes in by.items() for p, rows in planes.items() for m, row in zip(WIDE_MACHS, rows))
    worst = narrowest(found)
    yield f'between the rows no more than 0.5 % narrower than the formula ({100 * worst:.2f} %)', worst <= NARROWER


if __name__ == '__main__':
    record = result()
    outcome = [(n, bool(ok)) for n, ok in checks(record)]
    print('\n'.join(f"{'ok ' if ok else 'NOT'} {n}" for n, ok in outcome))
    if '--check' in sys.argv:
        assert json.loads(TARGET.read_text()) == json.loads(json.dumps(record)), 'the stored result differs'
    else:
        TARGET.write_text(json.dumps(record, ensure_ascii=False, separators=(',', ':')) + '\n')
    raise SystemExit(not all(ok for _, ok in outcome))
