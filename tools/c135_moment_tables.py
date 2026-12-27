"""What the moments of the booster's return need besides the forces (C135 part 1, sections 5 and 8 of docs/findings/C135_booster_return_method.md).

    python3 tools/c135_moment_tables.py [--check]     writes data/reference/c135/return_moments.json and return_moment_points.json

NOT VALIDATED. No new rule: the centre of mass of the booster alone is that of c111_stack_mass.py without the Ship (same inputs, same two ends),
the centres of force are those of c107_booster_ends.eight, the fins stand where c107_booster_shapes has them. C8 is a measured cylinder of the same
length to diameter ratio, for one comparison only (ruling 86).
"""
import itertools
import json
import math
import sys
from pathlib import Path

import numpy as np

import c107_booster as booster
import c107_booster_ends as ends
import c107_booster_fin_axial as fin_axial
import c107_booster_shapes as shapes
import c107_booster_slow as slow
import c111_stack_mass as stack
from c107_booster_run import FOLDER

TARGET = Path(__file__).resolve().parents[1] / 'data/reference/c135'
ANGLES = (10.0, 19.0)
SEED, POINTS = 1351, 400


def alone(g, methane_on_top=True):
    """The four boosters without a Ship: dry mass and its moment about the engine end; each liquid full, its bottom and its length when full."""
    s, tanks = g['ship'], stack.booster_tanks(g, methane_on_top)
    out = []
    for tank_end, structure_end in itertools.product(stack.ENDS, stack.ENDS):
        dry = stack.combined(stack.booster_dry(g, tanks[tank_end], structure_end), False)
        liquids = [{'full_kg': g[k], 'bottom_m': tanks[tank_end][k], 'length_m': g[k] / s[f'density_{k}'] / s['section']} for k in ('oxygen', 'methane')]
        out.append({'tanks': tank_end, 'structure': structure_end, 'dry_kg': dry['mass'], 'dry_x_m': dry['x'], 'liquids': liquids})
    return out


def centre(g, case, left):
    """The centre of mass as c111_stack_mass has it, for the check of the Rust code."""
    tank = stack.booster_tanks(g)[case['tanks']]
    return stack.combined(stack.booster_dry(g, tank, case['structure']) + stack.booster_liquid(g, tank, left), True)


def shifts():
    """[Mach below which it holds, metres] the centre of the body's force is moved either way."""
    found = json.loads((FOLDER / 'ends_result.json').read_text())['largest shift']
    bands = [(high, found[f'{low}-{high}']) for low, high in booster.BODY_BANDS]
    return [[m, s * shapes.BOOSTER['length']] for m, s in [(slow.TOP, slow.widening()[1]), *bands]]


def measured():
    """C8 at the angles that are flown: straight between the measured angles, [C_N, station from the engine end in m]."""
    points = json.loads((FOLDER / 'ends_points.json').read_text())['C8']
    out = []
    for mach in sorted({p['mach'] for p in points}):
        here = sorted((p['angle'], p['cn'], p['cm']) for p in points if p['mach'] == mach)
        at = lambda angle, k: float(np.interp(angle, [p[0] for p in here], [p[k] for p in here]))
        out.append([mach, [[at(a, 1), shapes.BOOSTER['length'] / 2 - at(a, 2) / at(a, 1) * shapes.BOOSTER_DIAMETER] for a in ANGLES]])
    return out


def table(g):
    return {
        'note': 'Centre of mass of the booster alone and centres of force, for the moments of the return. NOT VALIDATED. Stations in m from the engine end. Made by tools/c135_moment_tables.py.',
        'flags': [*stack.FLAGS[:2], 'propellant settled at the bottom of its tank', 'fins: station and arm are photo estimates; where the three fins stand is not official',
                  'C8: comparison only; Reynolds number far too low, no engines, jets or fins'],
        'booster alone': alone(g), 'booster alone, oxygen on top (reported only)': alone(g, methane_on_top=False),
        'length_m': shapes.BOOSTER['length'], 'body_middle_m': shapes.BOOSTER['x_plan'], 'shift_m below mach': shifts(),
        'fin_station_m': shapes.FIN_STATION, 'fin_arm_m': max(fin_axial.arm(size) for size in shapes.BOOSTER_FINS), 'C8': measured()}


def points(g):
    """Fixed places: centre of mass, and the two ends of the body's moment about the engine end over its eight cases, on area x metre."""
    pick = lambda name: {b: json.loads((FOLDER / 'ends_result.json').read_text())[name][f'{b[0]}-{b[1]}'] for b in booster.BODY_BANDS}
    ranges, moved, random, out = pick('released'), pick('largest shift'), np.random.default_rng(SEED), []
    boosters = alone(g)
    for i in range(POINTS):
        mach, log_re, left = float(random.uniform(0.02, 3.48)), float(random.uniform(6.5, 8.5)), float(random.uniform(0, 1))
        angle = ANGLES[i % 2]
        found = slow.shallow(mach, angle) if mach < slow.TOP else ends.superheavy(ranges, moved, 10**log_re / shapes.BOOSTER_DIAMETER, mach, angle)
        about = [cn * x for cn, x in found.values()]
        whole = [centre(g, b, left) for b in boosters]
        out.append([mach, 10**log_re, angle, min(about), max(about), whole[0]['mass'], *(w['x'] for w in whole)])
    return {'columns': 'mach, reynolds on the diameter, angle deg, least and most sum of C_N x station m, mass kg, centre of mass of the four boosters m', 'rows': out}


def same(a, b):
    if isinstance(a, dict):
        return a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    if isinstance(a, list):
        return len(a) == len(b) and all(map(same, a, b))
    return math.isclose(a, b, rel_tol=1e-12, abs_tol=1e-12) if isinstance(a, float) else a == b


def main():
    g = stack.load()
    for name, found in (('return_moments.json', table(g)), ('return_moment_points.json', points(g))):
        plain = json.loads(json.dumps(found))
        if '--check' in sys.argv:
            assert same(plain, json.loads((TARGET / name).read_text())), f'{name}: the stored file differs'
        else:
            (TARGET / name).write_text(json.dumps(plain, ensure_ascii=False, indent=None if 'rows' in plain else 1) + '\n')
    print('ok')


if __name__ == '__main__':
    main()
