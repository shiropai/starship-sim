"""Centre of mass and moments of inertia of the full stack while the booster empties, C111 (docs/findings/C111_ascent_control_method.md, section 2.1).

    python3 tools/c111_stack_mass.py            writes data/reference/c111/stack_mass.json
    python3 tools/c111_stack_mass.py --check    recomputes, compares, and runs the checks

x: height above the base of the booster [m]. A range, not an estimate: the places of the tanks and of the structure have no source, so each group
sits once as low and once as high as it can. To be replaced by the varying mass properties of C106 (D-27); until then no formal calculation of C111.
"""
import itertools
import json
import math
import sys
from pathlib import Path

import yaml

import c136_cg_range as ship_range

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / 'data/reference/c111/stack_mass.json'
INPUTS = ROOT / 'data/reference/c111/stack_mass_inputs.yaml'
ENDS = ('low', 'high')
SIDE = {'low': 'rear', 'high': 'front'}
FLAGS = ('range, not an estimate: tanks and structure without a source at both ends', 'domes, slosh, engines swinging and the propellant in the lines are left out',
         'liquid turns with the vehicle in one case and not at all in the other', 'which booster tank is on top is inferred; the other order is reported only')


def load():
    vehicle = yaml.safe_load((ROOT / 'data/vehicle.yaml').read_text())
    own = {k: v['value'] for k, v in yaml.safe_load(INPUTS.read_text())['inputs'].items()}
    ship = ship_range.load()
    booster, engine = vehicle['super_heavy'], vehicle['raptor']['raptor3']
    return {'ship': ship, 'booster_length': booster['height_block3']['value'], 'oxygen': booster['lox_mass_block3']['value'], 'methane': booster['ch4_mass_block3']['value'],
            'booster_dry': booster['dry_mass_block3']['value'], 'booster_engines': booster['engine_count']['value'] * engine['dry_mass']['value'], **own}


def column(mass, density, bottom, section, radius):
    """A liquid column: mass, middle, own moment across and along the axis."""
    length = mass / density / section
    return {'mass': mass, 'x': bottom + length / 2, 'across': mass * (length**2 / 12 + radius**2 / 4), 'along': mass * radius**2 / 2, 'liquid': True}


def shell(mass, low, high, radius):
    """Mass spread evenly over a thin cylinder wall."""
    return {'mass': mass, 'x': (low + high) / 2, 'across': mass * ((high - low)**2 / 12 + radius**2 / 2), 'along': mass * radius**2, 'liquid': False}


def booster_tanks(g, methane_on_top=True):
    """Bottoms of the oxygen and the methane column at both ends, and the station between the two tanks."""
    s = g['ship']
    oxygen, methane = (g[k] / s[f'density_{k}'] / s['section'] for k in ('oxygen', 'methane'))
    room = g['booster_length'] - oxygen - methane
    if room < 0:
        raise ValueError('the propellant does not fit into the booster')
    below = oxygen if methane_on_top else methane
    return {end: {'oxygen': start if methane_on_top else start + methane, 'methane': start + oxygen if methane_on_top else start, 'between': start + below}
            for end, start in zip(ENDS, (0.0, room))}


def booster_liquid(g, tank, left):
    s = g['ship']
    return [column(g[k] * left, s[f'density_{k}'], tank[k], s['section'], s['radius']) for k in ('oxygen', 'methane') if left > 0]


def booster_dry(g, tank, end):
    """Engines at their place, skin over the whole wall, the rest over the section below or above the common dome [inferred, as for the Ship]."""
    s, length = g['ship'], g['booster_length']
    skin = 2 * math.pi * s['radius'] * length * s['skin_mass_per_area']
    rest = g['booster_dry'] - g['booster_engines'] - skin
    if rest < 0:
        raise ValueError('engines and skin alone exceed the dry mass of the booster')
    section = (0.0, tank['between']) if end == 'low' else (tank['between'], length)
    return [shell(g['booster_engines'], 0.0, s['engine_length'], s['radius']), shell(skin, 0.0, length, s['radius']), shell(rest, *section, s['radius'])]


def ship_parts(g, dry_mass, end):
    """The Ship with full tanks. Header propellant is part of the capacity: in the nose at the high end, in the main tanks at the low end."""
    s, side = g['ship'], SIDE[end]
    tank, base, ratio = ship_range.tanks(s, s['capacity_v3']), g['booster_length'], s['mixture_ratio']
    main = s['capacity_v3'] - (s['header_mass'] if end == 'high' else 0.0)
    start = tank['start'][ENDS.index(end)]
    out = [column(main * ratio / (1 + ratio), s['density_oxygen'], base + start, s['section'], s['radius']),
           column(main / (1 + ratio), s['density_methane'], base + start + tank['oxygen'], s['section'], s['radius'])]
    points = ship_range.dry(s, tank, dry_mass, s['engines_v3'], side, 'spread') + (ship_range.headers(s, tank, side) if end == 'high' else [])
    # the Ship tool gives points only: a ring there has the least own moment across the axis, the same mass over the whole Ship the most
    rings = [shell(m, base + x, base + x, s['radius']) for m, x in points]
    return out + [{**ring, 'across_most': shell(ring['mass'], 0.0, s['length'], s['radius'])['across']} for ring in rings]


def combined(parts, liquid_turns):
    """liquid_turns: the end with the most inertia (liquid as a solid, structure of the Ship spread out); otherwise the least."""
    mass = sum(p['mass'] for p in parts)
    centre = sum(p['mass'] * p['x'] for p in parts) / mass
    def own(p, k):
        if liquid_turns:
            return p.get(f'{k}_most', p[k])
        return 0.0 if p['liquid'] else p[k]
    return {'mass': mass, 'x': centre, 'across': sum(p['mass'] * (p['x'] - centre)**2 + own(p, 'across') for p in parts), 'along': sum(own(p, 'along') for p in parts)}


def lateral_offset(g, dry_mass, stack_mass):
    """(least, most) distance of the centre of mass from the axis: the z range of the Ship alone at entry (ruling 99), carried over by its mass.
    That range has liquid lying on the wall, which full tanks have not, so it is wider than needed."""
    s = g['ship']
    z = ship_range.heights(s, {'layer': 'spread', 'engines': s['engines_v3'], 'dry_mass': dry_mass, 'main_tank_residual': 0.0, 'entry_mass': dry_mass + s['header_mass']})
    return [v * (dry_mass + s['header_mass']) / stack_mass for v in z]


def cases(g, methane_on_top=True):
    s, tanks = g['ship'], booster_tanks(g, methane_on_top)
    out = []
    for dry_mass, tank_end, booster_end, ship_end in itertools.product((ship_range.known(s, s['engines_v3']), s['dry_mass_dlr'], g['ship_dry_mass_top']), ENDS, ENDS, ENDS):
        fixed = booster_dry(g, tanks[tank_end], booster_end) + ship_parts(g, dry_mass, ship_end)
        rows = []
        for i in range(g['levels']):
            left = 1 - i / (g['levels'] - 1)
            parts = fixed + booster_liquid(g, tanks[tank_end], left)
            solid, loose = combined(parts, True), combined(parts, False)
            rows.append([left, solid['mass'], solid['x'], solid['across'], loose['across'], solid['along'], loose['along'], *lateral_offset(g, dry_mass, solid['mass'])])
        out.append({'ship_dry_mass': dry_mass, 'booster tanks': tank_end, 'booster structure': booster_end, 'ship': ship_end, 'rows': rows})
    return out


COLUMNS = ('booster propellant left', 'mass kg', 'x m', 'I across most kg m2 (liquid turns)', 'I across least (liquid still)', 'I along most', 'I along least', 'offset least m', 'offset most m')


def spread(found):
    """At every level: lowest and highest centre, and how much of that comes from the dry mass of the Ship alone."""
    out = []
    for i, level in enumerate(found[0]['rows']):
        xs = [c['rows'][i][2] for c in found]
        by_mass = [max(v) - min(v) for v in zip(*([c['rows'][i][2] for c in found if c['ship_dry_mass'] == m] for m in sorted({c['ship_dry_mass'] for c in found})))]
        out.append([level[0], min(xs), max(xs), max(by_mass), min(c['rows'][i][4] for c in found), max(c['rows'][i][3] for c in found)])
    return out


def rounded(value):
    if isinstance(value, float):
        return float(f'{value:.6g}')
    if isinstance(value, dict):
        return {k: rounded(v) for k, v in value.items()}
    return [rounded(v) for v in value] if isinstance(value, (list, tuple)) else value


def result(g):
    found, other = cases(g), cases(g, methane_on_top=False)
    names = ('left', 'x lowest', 'x highest', 'of which by the dry mass of the Ship', 'I across least', 'I across most')
    return {'note': 'Fixed before any trim, margin or trajectory of C111. No validation.', 'flags': FLAGS, 'columns': COLUMNS, 'spread columns': names,
            'spread': spread(found), 'spread with oxygen on top (reported only)': spread(other), 'cases': found}


def checks(g):
    found = cases(g)
    full, empty = (combined(booster_liquid(g, booster_tanks(g)['low'], v), True) for v in (1.0, 0.5))
    s = g['ship']
    yield 'liquid mass is the capacity', math.isclose(full['mass'], g['oxygen'] + g['methane'], rel_tol=1e-12) and math.isclose(empty['mass'], full['mass'] / 2, rel_tol=1e-12)
    rod = combined([column(1000.0, 1.0, i * 1000.0 / s['section'], s['section'], 0.0) for i in range(4)], True)
    yield 'four columns in a row are one column', math.isclose(rod['across'], 4000.0 * (4000.0 / s['section'])**2 / 12, rel_tol=1e-9)
    yield 'low end below high end', all(a['rows'][i][2] < b['rows'][i][2] for a in found for b in found for i in range(g['levels'])
                                        if a['ship_dry_mass'] == b['ship_dry_mass'] and (a['booster tanks'], a['booster structure'], a['ship']) == ('low',) * 3
                                        and (b['booster tanks'], b['booster structure'], b['ship']) == ('high',) * 3)
    yield 'inside the stack', all(0 < r[2] < g['booster_length'] + s['length'] for c in found for r in c['rows'])
    yield 'liquid that stays still never adds', all(r[4] <= r[3] and r[6] <= r[5] for c in found for r in c['rows'])
    yield 'the centre rises as the booster empties', all(c['rows'][-1][2] > c['rows'][0][2] for c in found)
    yield 'offset on both sides of the axis or on it', all(r[7] < 0 <= r[8] for c in found for r in c['rows'])


if __name__ == '__main__':
    given = load()
    outcome = [(n, bool(ok)) for n, ok in checks(given)]
    print('\n'.join(f"{'ok ' if ok else 'NOT'} {n}" for n, ok in outcome))
    record = rounded(result(given))
    if '--levels' in sys.argv:  # a finer table for the check of ruling 109, never stored in the repository
        levels, target = sys.argv[sys.argv.index('--levels') + 1:][:2]
        json.dump(rounded(result({**given, 'levels': int(levels)})), open(target, 'x'))
        raise SystemExit(not all(ok for _, ok in outcome))
    if '--check' in sys.argv:
        assert json.loads(TARGET.read_text()) == json.loads(json.dumps(record)), 'the stored result differs'
    else:
        head = json.dumps({k: v for k, v in record.items() if k != 'cases'}, ensure_ascii=False, indent=1)
        TARGET.write_text(head[:-2] + ',\n "cases": [\n' + ',\n'.join('  ' + json.dumps(c, ensure_ascii=False) for c in record['cases']) + '\n ]\n}\n')
    for row in record['spread'][::4]:
        print(row)
    print('oxygen on top', record['spread with oxygen on top (reported only)'][0], record['spread with oxygen on top (reported only)'][-1])
    print({k: v for k, v in booster_tanks(given).items()}, record['cases'][0]['rows'][0], record['cases'][-1]['rows'][0])
    raise SystemExit(not all(ok for _, ok in outcome))
