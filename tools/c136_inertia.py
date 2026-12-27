"""Moments of inertia of the Ship that belong to the ranges of its centre of mass (C136 closed loop; docs/findings/C136_closed_loop_method.md, section 4).

    python3 tools/c136_inertia.py            writes data/reference/c136/inertia.json
    python3 tools/c136_inertia.py --check    recomputes and compares, and runs the checks

No source gives the inertia. The parts and their two ends are those of c136_cg_range.py, spread layer [inferred]: every mass has five arrangements:
rear or front times low or high, and the one with the largest pitch inertia (ruling 117), each with its own centre of mass and its own inertia. NOT a measurement, not an estimate.
Axes: x to the nose, z to the windward side, origin in the centre of mass. Kept: Ixx, Iyy, Izz and the integral of x z dm [kg m2].
"""
import itertools
import json
import math
import sys

import c136_cg_range as cg

TARGET = cg.ROOT / 'data/reference/c136/inertia.json'
SLICES = 1000
SHARES = 20                     # steps of the share that lies at the rear


def ring(mass, x, length, radius, side=0):
    """Thin wall between two stations: (mass, x, z, and the second moments xx, yy, zz, xz about the origin on the axis).
    side 0: all around; +1 or -1: the windward or the leeward half, spread evenly."""
    z, xx = side * 2 / math.pi * radius, x * x + length * length / 12
    return mass, x, z, xx, radius**2 / 2, radius**2 / 2, x * z


def solid(mass, x, length, radius):
    """Cylinder on the axis."""
    return mass, x, 0.0, x * x + length * length / 12, radius**2 / 4, radius**2 / 4, 0.0


def line(mass, x, length, z):
    """Liquid along the wall below."""
    return mass, x, z, x * x + length * length / 12, 0.0, z * z, x * z


def wall(g, mass, low, high, side):
    step = (high - low) / SLICES
    places = [(low + (i + 0.5) * step) for i in range(SLICES)]
    radii = [cg.radius_at(g['profile'], g['length'] - x) for x in places]
    whole = sum(radii)
    return [ring(mass * r / whole, x, step, r, side) for x, r in zip(places, radii)]


def tensor(parts):
    """Centre of mass and inertia about it, from the second moments of the parts."""
    total = sum(p[0] for p in parts)
    x, z = (sum(p[0] * p[i] for p in parts) / total for i in (1, 2))
    xx, yy, zz, xz = (sum(p[0] * p[i] for p in parts) for i in (3, 4, 5, 6))
    xx, zz, xz = xx - total * x * x, zz - total * z * z, xz - total * x * z
    return {'mass': total, 'x': x, 'z_leeward': -z, 'Ixx': yy + zz, 'Iyy': xx + zz, 'Izz': xx + yy, 'Ixz': xz}


def liquid(g, mass, density, x, low):
    """Propellant of the main tanks: a cylinder of its length, on the axis or gathered at the wall below."""
    length = mass / density / g['section']
    return line(mass, x, length, g['radius']) if low else solid(mass, x, length, g['radius'])


def header(g, mass, density, x, low):
    """Propellant of the header tanks as a ball of its volume; low: at the wall."""
    own, z = 0.2 * (3 * mass / density / (4 * math.pi))**(2 / 3), g['radius'] if low else 0.0
    return mass, x, z, x * x + own, own, z * z + own, x * z


def arrangement(g, capacity, engines, dry_mass, left, end, low):
    tank = cg.tanks(g, capacity)
    common, top = tank['start'][0] + tank['oxygen'], tank['start'][1] + tank['oxygen'] + tank['methane']
    section = (0.0, common) if end == 'rear' else (top, g['length'])
    skin = cg.wall(g, 0.0, g['length'])[0] * g['skin_mass_per_area']
    unknown = max(0.0, dry_mass - cg.known(g, engines))
    parts = [(engines, x, 0.0, x * x, 0.0, 0.0, 0.0) for x in [0.0 if end == 'rear' else g['engine_length']]]
    parts += wall(g, skin, 0.0, g['length'], 0) + wall(g, g['tile_mass'], 0.0, g['length'], 1 if low else 0)
    parts += wall(g, unknown, *section, 1 if low else -1) if unknown > 0 else []
    densities = (g['density_oxygen'], g['density_methane'])
    parts += [header(g, m, d, x, low) for (m, x), d in zip(cg.headers(g, tank, end), densities)]
    parts += [liquid(g, m, d, x, low) for (m, x), d in zip(cg.residual(g, tank, left, end, 'spread'), densities)]
    return {'end': end, 'height': 'low' if low else 'high', **tensor(parts)}


def largest(g, capacity, engines, dry_mass, left):
    """Arrangement with the largest pitch inertia (ruling 117): whatever has no source for its place is shared between the rear and the front end; the
    engines lie on the skin. The unknown dry mass, the propellant left in the main tanks and that of the header tanks each have their own share."""
    tank = cg.tanks(g, capacity)
    common, top = tank['start'][0] + tank['oxygen'], tank['start'][1] + tank['oxygen'] + tank['methane']
    skin = cg.wall(g, 0.0, g['length'])[0] * g['skin_mass_per_area']
    unknown = max(0.0, dry_mass - cg.known(g, engines))
    densities = (g['density_oxygen'], g['density_methane'])
    ends = ('rear', 'front')
    steps = [i / SHARES for i in range(SHARES + 1)]
    best = None
    for low in (True, False):
        side = 1 if low else -1
        fixed = [engines_on_skin(g, engines, x) for x in (0.0,)] + wall(g, skin, 0.0, g['length'], 0) + wall(g, g['tile_mass'], 0.0, g['length'], 1 if low else 0)
        groups = [[wall(g, unknown, *section, side) if unknown > 0 else [] for section in ((0.0, common), (top, g['length']))],
                  [[liquid(g, m, d, x, low) for (m, x), d in zip(cg.residual(g, tank, left, end, 'spread'), densities)] for end in ends],
                  [[header(g, m, d, x, low) for (m, x), d in zip(cg.headers(g, tank, end), densities)] for end in ends]]
        base = lump(fixed)
        lumps = [[lump(parts) for parts in pair] for pair in groups]
        choices = [steps if pair[0] or pair[1] else [1.0] for pair in groups]
        for shares in itertools.product(*choices):
            parts = [base] + [scaled(p, f) for pair, share in zip(lumps, shares) for p, f in zip(pair, (share, 1 - share)) if p and f > 0]
            found = tensor(parts)
            if best is None or found['Iyy'] > best['Iyy']:
                best = {'end': 'largest inertia', 'height': 'low' if low else 'high', 'share_at_the_rear': dict(zip(('unknown_dry_mass', 'main_tanks', 'header_tanks'), shares)), **found}
    return best


def engines_on_skin(g, mass, x):
    return mass, x, 0.0, x * x, g['radius']**2 / 2, g['radius']**2 / 2, 0.0


def lump(parts):
    """The same first and second moments in one part."""
    total = sum(p[0] for p in parts)
    return (total, *(sum(p[0] * p[i] for p in parts) / total for i in range(1, 7))) if total else None


def scaled(part, share):
    return (part[0] * share, *part[1:])


def ship(g, name, dry_mass, left):
    block = 'block2' if name == 'Block 2' else 'v3'
    capacity, engines = g[f'capacity_{block}'], g[f'engines_{block}']
    return [arrangement(g, capacity, engines, dry_mass, left, end, low) for end, low in itertools.product(('rear', 'front'), (True, False))] + [largest(g, capacity, engines, dry_mass, left)]


def result(g):
    stored = [c for c in json.loads(cg.TARGET.read_text())['cases'] if c['layer'] == 'spread']
    exact = [c for c in cg.cases(g) if c['layer'] == 'spread']
    assert all(abs(a['entry_mass'] - b['entry_mass']) < 1e-3 for a, b in zip(stored, exact)) and len(stored) == len(exact)
    rows = [{'ship': c['ship'], 'dry_mass': s['dry_mass'], 'main_tank_residual': c['main_tank_residual'], 'entry_mass': s['entry_mass'],
             'arrangements': ship(g, c['ship'], c['dry_mass'], c['main_tank_residual'])} for c, s in zip(exact, stored)]
    return {'note': 'Derived from the inferred spread layer; no source gives an inertia. Both ends of every arrangement, no middle value.',
            'left_out': ['size of the engine group about its own centre', 'sloshing: the liquid turns with the Ship; neither an upper nor a lower end'], 'cases': rows}


def checks(g):
    stored = [c for c in json.loads(cg.TARGET.read_text())['cases'] if c['layer'] == 'spread']
    rows = result(g)['cases']
    tube = tensor([ring(100.0 / SLICES, (i + 0.5) * 50 / SLICES, 50 / SLICES, 4.5) for i in range(SLICES)])
    yield 'even tube: m r2 and m (r2/2 + L2/12)', math.isclose(tube['Ixx'], 100 * 4.5**2, rel_tol=1e-12) and math.isclose(tube['Iyy'], 100 * (4.5**2 / 2 + 50**2 / 12), rel_tol=1e-12) and math.isclose(tube['Izz'], tube['Iyy'], rel_tol=1e-12)
    rod = tensor([solid(100.0, 7.0, 50.0, 4.5)])
    yield 'even cylinder: m r2/2 and m (r2/4 + L2/12)', math.isclose(rod['Ixx'], 100 * 4.5**2 / 2, rel_tol=1e-12) and math.isclose(rod['Iyy'], 100 * (4.5**2 / 4 + 50**2 / 12), rel_tol=1e-12)
    worst = max(abs(a['x'] - x) for c, r in zip(stored, rows) for a in r['arrangements'][:4] for x in [c['x'][0 if a['end'] == 'rear' else 1]])
    yield f'x of the centre of mass is that of cg_range.json ({worst:.3f} m)', worst < 0.01
    # cg_range.py takes the full radius for the half walls also in the nose, so its range is a little wider
    yield 'z lies within cg_range.json', all(c['z'][0] - 1e-3 <= a['z_leeward'] <= c['z'][1] + 1e-3 for c, r in zip(stored, rows) for a in r['arrangements'])
    yield 'the fifth lies between the ends of x and has the largest Iyy', all(c['x'][0] - 1e-3 <= r['arrangements'][4]['x'] <= c['x'][1] + 1e-3 and r['arrangements'][4]['Iyy'] >= max(a['Iyy'] for a in r['arrangements'][:4]) for c, r in zip(stored, rows))
    yield 'possible bodies: no moment above the sum of the others', all(a[i] <= a[j] + a[k] for r in rows for a in r['arrangements'] for i, j, k in (('Ixx', 'Iyy', 'Izz'), ('Iyy', 'Ixx', 'Izz'), ('Izz', 'Ixx', 'Iyy')))


def rounded(value):
    if isinstance(value, float):
        return float(f'{value:.7g}')
    if isinstance(value, dict):
        return {k: rounded(v) for k, v in value.items()}
    return [rounded(v) for v in value] if isinstance(value, (list, tuple)) else value


if __name__ == '__main__':
    given = cg.load()
    outcome = [(n, bool(ok)) for n, ok in checks(given)]
    print('\n'.join(f"{'ok ' if ok else 'NOT'} {n}" for n, ok in outcome))
    found = rounded(result(given))
    if '--check' in sys.argv:
        assert json.loads(TARGET.read_text()) == json.loads(json.dumps(found)), 'the stored result differs'
    else:
        TARGET.write_text(json.dumps(found, indent=1, ensure_ascii=False) + '\n')
    for r in found['cases']:
        print(r['ship'], r['dry_mass'], r['main_tank_residual'], *(f"{a['end']}/{a['height']} x {a['x']:.2f} z {a['z_leeward']:.2f} Ixx {a['Ixx']:.3g} Iyy {a['Iyy']:.3g} Ixz {a['Ixz']:.3g};" for a in r['arrangements']))
    raise SystemExit(not all(ok for _, ok in outcome))
