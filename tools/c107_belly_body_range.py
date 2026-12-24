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
import sys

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
REPORT_ONLY_TO = body.MACH_BANDS[1][1]          # ruling 94: at 30 to 60 deg and Mach 1.2 or less nothing may rest on the values
FLAG = 'the formula did not pass its stop rule; the range is set by the measurements; not a validation; decided after the results were seen'
NOTES = ('another shape may lie outside: without the shapes X the centre of 60 of 62 of their points at Mach 2.86 to 5 and 60 to 90 deg is outside, without B the '
         'normal force of 20 of 21 of its points at Mach 1.2 to 2.86 and 30 to 60 deg (ruling 94); the Ship is another shape',
         'axial differences come from the solid rocket booster only (V, W), and its C_A contains the base with its skirt',
         'base force: only W prints it, 0.186 to 0.223 at Mach 2.74 and 31 to 53 deg on its own area and skirt; no report gives it elsewhere',
         'no flaps, no side force of asymmetric vortices, no engine jets, no turning', 'the Reynolds number of the Ship is beyond every measurement; no trend is continued')


@functools.lru_cache(maxsize=1)
def limits():
    """{(Mach band, angle band): {ratios, shift, axial}} over every single point, with both errors, the report-only points included."""
    points = json.loads((readings.FOLDER / 'points.json').read_text())
    return limits_of(points)


def limits_of(points):
    out = {}
    for m in body.MACH_BANDS:
        for a in body.ALPHA_BANDS:
            found = [q for p in points if body.cell(p) == (m, a) for q in (p, body.smaller_errors(p))]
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


def entry(table, mach, alpha, regime):
    pair, stations = across_regime(mach, alpha, regime)
    limit, height = limits_at(table, mach, alpha), starship.dimensions()[0]['ship.height']
    force, centre = widened(pair, stations, limit)
    above = lambda ends: [round(height * (1 - x), 2) for x in reversed(ends)]
    return [mach, alpha, *(round(v, 4) for v in force), *above(centre), *(round(v, 4) for v in limit['axial']), *flags(mach, alpha)]


def with_cylinder(point):
    """Only listed, narrows nothing: the shapes that have a cylinder behind the nose."""
    return point['group'] != 'X' or not point['shape'].endswith('+0')


def build():
    table = limits()
    named = lambda t: {run.name(k): {n: [round(x, 4) for x in v] if isinstance(v, tuple) else round(v, 4) for n, v in c.items()} for k, c in t.items()}
    size, _ = starship.dimensions()
    return {'note': FLAG, 'notes': NOTES, 'units': 'C_N on 63.6 m2; centre in m above the base of the Ship; axial: differences to add to C_A(0) cos^2 alpha', 'height': size['ship.height'],
            'limits': named(table), 'limits without the noses alone (listed, not used)': named(limits_of([p for p in json.loads((readings.FOLDER / 'points.json').read_text()) if with_cylinder(p)])),
            'regimes': {k: [float(f'{x:.3g}') for x in v] for k, v in REGIMES.items()},
            'columns': COLUMNS, 'table': {r: [entry(table, m, a, r) for m in MACHS for a in ALPHAS] for r in REGIMES}}


def written(record):
    head = json.dumps({k: v for k, v in record.items() if k != 'table'}, indent=1)
    rows = ',\n'.join(f' {json.dumps(r)}: [\n' + ',\n'.join(json.dumps(e) for e in v) + '\n ]' for r, v in record['table'].items())
    return head[:-2] + ',\n "table": {\n' + rows + '\n }\n}\n'


if __name__ == '__main__':
    text = written(build())
    if sys.argv[1:] == ['--check']:
        raise SystemExit(0 if TARGET.read_text() == text else 'the stored table is not what the program gives')
    TARGET.write_text(text)
