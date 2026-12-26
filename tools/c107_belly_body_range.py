"""Normal force, its centre and the axial differences of the Ship body alone at 30 to 90 deg below Mach 5, as wide as the measurements
(C107 part 2b, section 11 of docs/findings/C107_2b_belly_method.md, ruling 94). NOT a validation: the formula stopped in every cell.

    python3 tools/c107_belly_body_range.py            writes data/reference/c107/belly/body/starship_range.json
    python3 tools/c107_belly_body_range.py --check    checks the stored table

C_N on the area of the 9 m circle; centre in metres above the base of the Ship. Every end of the force goes with every end of the centre.
C_A of the Ship = C_A(0) cos^2 alpha + either of the `axial` differences; C_A(0) is the curve of core/src/mission/ship.rs and is not stored here.
"""
import functools
import json
import math
import multiprocessing
import sys

import numpy as np

import c107_ascent_formula as formula
import c107_ascent_starship as starship
import c107_belly_body as body
import c107_belly_body_points as readings
import c107_belly_body_run as run

TARGET = readings.FOLDER / 'starship_range.json'
MACHS = tuple(round(m, 3) for m in (0.2, 0.3, *(0.4 + 0.01 * i for i in range(21)), *(0.625 + 0.025 * i for i in range(16)), *(1.05 + 0.05 * i for i in range(20)), *(2.1 + 0.1 * i for i in range(7)),
                                    2.86, 3.0, 3.25, 3.5, 3.75, 4.0, 4.5, 5.0))         # close together where the crossflow drag turns
ALPHAS = (30.0, 32.5, 35.0, 37.5, 40.0, 42.5, 45.0, 47.5, 50.0, 52.5, 55.0, 57.5, 60.0, 62.5, 65.0, 67.5, 70.0, 72.5, 75.0, 77.5, 80.0, 82.5, 85.0, 87.5, 90.0)
# Reynolds number across the body on the diameter: the ends of a row cover the whole range of its name
REGIMES = {'below 2e5': (1e5, 2e5 * (1 - 1e-9)), '2e5 to 2e6': (2e5, 2e6 * (1 - 1e-9)), 'above 2e6': (2e6, 1e8)}
REYNOLDS_STEPS = 21
COLUMNS = ('mach', 'alpha', 'C_N least', 'C_N most', 'centre lowest', 'centre highest', 'axial difference least', 'axial difference most', 'flags')
PROCESSES = 8
FINER = 6                        # parts of every step in which the straight lines are checked
REPORT_ONLY_TO = body.MACH_BANDS[1][1]          # ruling 94: at 30 to 60 deg and Mach 1.2 or less nothing may rest on the values
FLAG = 'the formula did not pass its stop rule; the range is set by the measurements; not a validation; decided after the results were seen'
NOTES = ('another shape may lie outside: without the shapes X the centre of 60 of 62 of their points at Mach 2.86 to 5 and 60 to 90 deg is outside, without B the '
         'normal force of 20 of 21 of its points at Mach 1.2 to 2.86 and 30 to 60 deg (ruling 94); the Ship is another shape',
         'axial differences come from the solid rocket booster only (V, W), and its C_A contains the base with its skirt',
         'base force: only W prints it, 0.186 to 0.223 at Mach 2.74 and 31 to 53 deg on its own area and skirt; no report gives it elsewhere',
         'flags belong to the point asked for: compute them there (`flags`), never take them from a row', 'no flaps, no side force of asymmetric vortices, no engine jets, no turning', 'the Reynolds number of the Ship is beyond every measurement; no trend is continued')


@functools.lru_cache(maxsize=1)
def limits():
    """{(Mach band, angle band): {ratios, shift, axial}} over every single point, with both errors, the report-only points included.
    A point on a common edge counts in the cells on both sides (ruling 96)."""
    points = json.loads((readings.FOLDER / 'points.json').read_text())
    return limits_of(points)


def limits_of(points):
    out = {}
    for m in body.MACH_BANDS:
        for a in body.ALPHA_BANDS:
            found = [q for p in points if m in touching(p['mach'], body.MACH_BANDS) and a in touching(p['alpha'], body.ALPHA_BANDS) for q in (p, body.smaller_errors(p))]
            rows = [body.normal_row(p) for p in found]
            if not rows or any(r['ratio'] is None for r in rows):
                raise ValueError(f'Mach {m}, {a} deg: a cell without points or a point without a ratio')
            along = [body.axial_row(p)['difference'] for p in found if 'ca' in p]
            out[m, a] = {'ratios': (min(1.0, *(r['ratio'] for r in rows)), max(1.0, *(r['ratio'] for r in rows))), 'shift': max(abs(r['shift']) for r in rows if r['shift'] is not None),
                         'axial': (min(along), max(along))}
    return out


def touching(value, bands):
    """The bands that hold the value, both at a common edge; below the first measurement still the first."""
    return [b for b in bands if b[0] <= value <= b[1]]


def limits_at(table, mach, alpha):
    cells = [table[m, a] for m in touching(mach, body.MACH_BANDS) for a in touching(alpha, body.ALPHA_BANDS)]
    if not cells or mach < body.LEAST_MACH:
        raise ValueError(f'Mach {mach}, {alpha} deg: outside the range')
    return {'ratios': (min(c['ratios'][0] for c in cells), max(c['ratios'][1] for c in cells)), 'shift': max(c['shift'] for c in cells),
            'axial': (min(c['axial'][0] for c in cells), max(c['axial'][1] for c in cells))}


def flags(mach, alpha):
    found = ['report_only'] if alpha <= body.ALPHA_BANDS[0][1] and mach <= REPORT_ONLY_TO else []
    return found + (['no_measurement'] if mach < body.MEASURED_FROM else [])


def widened(pair, stations, limit):
    """C_N times the ratios, outward only; the centre [lengths from the nose] by the largest shift both ways."""
    return ((pair[0] * limit['ratios'][0], pair[1] * limit['ratios'][1]), (stations[0] - limit['shift'], stations[1] + limit['shift']))


def ranges(table, shape, mach, alpha, reynolds):
    """((C_N), (centre)) of any shape at one Reynolds number on the diameter."""
    return widened(*body.calculated(shape, mach, alpha, reynolds), limits_at(table, mach, alpha))


def outside_own_range(table, points):
    """Points of the comparison that do not lie in the range of their own shape: there may be none. It only finds errors of the program."""
    slack, wrong = 1e-9, []
    for p in points:
        force, centre = ranges(table, p['shape'], p['mach'], p['alpha'], p['re'])
        axial = [p['ca_zero'] * math.cos(math.radians(p['alpha']))**2 + d for d in limits_at(table, p['mach'], p['alpha'])['axial']] if 'ca' in p else None
        clear = abs(p['cn']) > body.CLEAR * p['sigma']
        if not force[0] - slack <= p['cn'] <= force[1] + slack or clear and 'x' in p and not centre[0] - slack <= p['x'] <= centre[1] + slack \
                or axial and not axial[0] - slack <= p['ca'] <= axial[1] + slack:
            wrong.append(p)
    return wrong


@functools.lru_cache(maxsize=None)
def ship(nose):
    size, _ = starship.dimensions()
    radius, height = size['ship.diameter'] / 2, size['ship.height']
    return formula.body(starship.blunted_ogive(*starship.NOSES[nose], radius) + [(height, radius)], math.pi * radius**2, 2 * radius, pointed=False)


def across_regime(mach, alpha, regime):
    """Both ends over both noses and every Reynolds number of the regime."""
    low, high = map(math.log10, REGIMES[regime])
    numbers = [10**(low + (high - low) * i / (REYNOLDS_STEPS - 1)) / math.sin(math.radians(alpha)) for i in range(REYNOLDS_STEPS)]
    every = [body.calculated(shape, mach, alpha, re) for shape in map(ship, starship.NOSES) for re in numbers]
    return tuple((min(e[i][0] for e in every), max(e[i][1] for e in every)) for i in (0, 1))


def direct(mach, alpha, regime):
    """(C_N least, most, centre lowest, highest [m above the base]) computed at this very point."""
    height = starship.dimensions()[0]['ship.height']
    force, centre = widened(*across_regime(mach, alpha, regime), limits_at(limits(), mach, alpha))
    return (*force, height * (1 - centre[1]), height * (1 - centre[0]))


def finer(steps):
    """Every step cut in FINER equal parts."""
    return np.unique(np.round(np.concatenate([np.linspace(a, b, FINER + 1) for a, b in zip(steps, steps[1:])]), 9))


def direct_row(given):
    mach, regime = given
    return [direct(float(mach), float(a), regime) for a in finer(ALPHAS)]


def straight(corners, u, v):
    """Straight-line interpolation in both directions; corners [Mach side][angle side]."""
    return (1 - u) * (1 - v) * corners[0, 0] + u * (1 - v) * corners[1, 0] + (1 - u) * v * corners[0, 1] + u * v * corners[1, 1]


def pushed_outward(fine):
    """Values at the rows of the table, each moved outward by the most that straight lines inside a cell beside it would be too narrow (ruling 96).
    `fine`: [Mach][angle][C_N least, most, centre lowest, highest] on the finer steps."""
    rows, outward = fine[::FINER, ::FINER].copy(), np.array([-1.0, 1.0, -1.0, 1.0])
    parts, extra = np.linspace(0, 1, FINER + 1), np.zeros_like(rows)
    u, v = (g[..., None] for g in np.meshgrid(parts, parts, indexing='ij'))
    for i in range(rows.shape[0] - 1):
        for j in range(rows.shape[1] - 1):
            inside = fine[i * FINER:(i + 1) * FINER + 1, j * FINER:(j + 1) * FINER + 1]
            short = np.maximum((outward * (inside - straight(rows[i:i + 2, j:j + 2], u, v))).max(axis=(0, 1)), 0.0)
            extra[i:i + 2, j:j + 2] = np.maximum(extra[i:i + 2, j:j + 2], short)
    return rows + outward * extra, extra


def lookup(record, mach, alpha, regime):
    """{'values': C_N least, most, centre lowest, highest, axial least, most; 'flags'}: straight lines between the rows, the flags of the point itself."""
    i, j = (min(max(int(np.searchsorted(steps, x, side='right')) - 1, 0), len(steps) - 2) for steps, x in ((MACHS, mach), (ALPHAS, alpha)))
    if not (MACHS[0] <= mach <= MACHS[-1] and ALPHAS[0] <= alpha <= ALPHAS[-1]):
        raise ValueError(f'Mach {mach}, {alpha} deg: outside the table')
    rows, wide = record['table'][regime], len(ALPHAS)
    corners = np.array([[rows[(i + m) * wide + j + a][2:8] for a in (0, 1)] for m in (0, 1)])
    values = straight(corners, (mach - MACHS[i]) / (MACHS[i + 1] - MACHS[i]), (alpha - ALPHAS[j]) / (ALPHAS[j + 1] - ALPHAS[j]))
    return {'values': [float(x) for x in values], 'flags': flags(mach, alpha)}


def rows_of(regime, pool):
    values, extra = pushed_outward(np.array(pool.map(direct_row, [(m, regime) for m in finer(MACHS)])))
    rows = [[m, a, *(round(float(x), 4) for x in values[i, j]), *(round(x, 4) for x in limits_at(limits(), m, a)['axial']), *flags(m, a)] for i, m in enumerate(MACHS) for j, a in enumerate(ALPHAS)]
    return rows, [round(float(x), 4) for x in extra.max(axis=(0, 1))]


def with_cylinder(point):
    """Only listed, narrows nothing: the shapes that have a cylinder behind the nose."""
    return point['group'] != 'X' or not point['shape'].endswith('+0')


def build():
    table = limits()
    with multiprocessing.Pool(PROCESSES) as pool:
        made = {r: rows_of(r, pool) for r in REGIMES}
    named = lambda t: {run.name(k): {n: [round(x, 4) for x in v] if isinstance(v, tuple) else round(v, 4) for n, v in c.items()} for k, c in t.items()}
    size, _ = starship.dimensions()
    return {'note': FLAG, 'notes': NOTES, 'units': 'C_N on 63.6 m2; centre in m above the base of the Ship; axial: differences to add to C_A(0) cos^2 alpha', 'height': size['ship.height'],
            'limits': named(table), 'limits without the noses alone (listed, not used)': named(limits_of([p for p in json.loads((readings.FOLDER / 'points.json').read_text()) if with_cylinder(p)])),
            'regimes': {k: [float(f'{x:.3g}') for x in v] for k, v in REGIMES.items()},
            'columns': COLUMNS, 'rows moved outward by at most (C_N least, most, centre lowest, highest)': {r: v[1] for r, v in made.items()},
            'table': {r: v[0] for r, v in made.items()}}


def written(record):
    head = json.dumps({k: v for k, v in record.items() if k != 'table'}, indent=1)
    rows = ',\n'.join(f' {json.dumps(r)}: [\n' + ',\n'.join(json.dumps(e) for e in v) + '\n ]' for r, v in record['table'].items())
    return head[:-2] + ',\n "table": {\n' + rows + '\n }\n}\n'


if __name__ == '__main__':
    text = written(build())
    if sys.argv[1:] == ['--check']:
        raise SystemExit(0 if TARGET.read_text() == text else 'the stored table is not what the program gives')
    TARGET.write_text(text)
