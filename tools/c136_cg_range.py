"""Range of the Ship's centre of mass for the belly flight, C136 (docs/findings/C136_cg_range_method.md, ruling 87 section 4).

    python3 tools/c136_cg_range.py            writes data/reference/c136/cg_range.json
    python3 tools/c136_cg_range.py --check    recomputes and compares, and runs the checks

x: distance from the engine end [m]; z: away from the windward side [m], 0 on the axis. Two layers. Strict: whatever has no source may sit at either
end of the vehicle. Spread [inferred]: skin, tiles and engines at their places, the rest spread evenly over the aft or over the front section.
No flight, no trim result and no aerodynamic coefficient enters. Ruling 89: the spread layer has to be run, the strict one is only listed.
"""
import itertools
import json
import math
import sys
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / 'data/reference/c136/cg_range.json'
INPUTS = ROOT / 'data/reference/c136/cg_inputs.yaml'
STEPS = 2000


def load():
    given = {k: v['value'] for k, v in yaml.safe_load(INPUTS.read_text())['inputs'].items()}
    nose = yaml.safe_load((ROOT / 'data/models/ship_nose_profile.yaml').read_text())
    metre = nose['scale_m'] / nose['scale_px']
    profile = [(0.0, 0.0)] + [((row - nose['tip_row']) * metre, r) for row, r in zip(nose['rows_px'], nose['radius_m'])]
    return {**given, 'profile': profile, 'nose_length': profile[-1][0], 'section': math.pi * given['radius']**2}


def radius_at(profile, depth):
    for (a, p), (b, q) in zip(profile, profile[1:]):
        if a <= depth <= b:
            return p + (q - p) * (depth - a) / (b - a)
    return profile[-1][1]


def fill_from_tip(g, volume, start=0.0):
    """(mean depth, end depth) of a volume that fills the whole nose from `start` on; depth from the tip."""
    step, depth, done, moment = g['nose_length'] / STEPS, start, 0.0, 0.0
    while done < volume:
        part = min(math.pi * radius_at(g['profile'], depth + step / 2)**2 * step, volume - done)
        done, moment, depth = done + part, moment + part * (depth + step / 2), depth + step
    return moment / volume, depth


def sphere_in_nose(g, volume):
    """Depth of the centre of the foremost sphere of this volume that fits into the nose."""
    r = (3 * volume / (4 * math.pi))**(1 / 3)
    step = g['nose_length'] / STEPS
    for i in range(1, STEPS):
        depth = i * step
        if depth >= r and all(math.hypot(d - depth, radius_at(g['profile'], d)) >= r for d in (j * step for j in range(STEPS))):
            return depth, r
    raise ValueError('the sphere does not fit into the nose')


def tanks(g, capacity):
    """Lengths of the main tanks as cylinders: volume from mass and the saturated (largest) volume per mass."""
    ratio = g['mixture_ratio']
    oxygen = capacity * ratio / (1 + ratio) / g['density_oxygen'] / g['section']
    methane = capacity / (1 + ratio) / g['density_methane'] / g['section']
    room = g['length'] - g['nose_length'] - oxygen - methane
    if room < 0:
        raise ValueError('the main tanks do not fit into the cylinder')
    return {'oxygen': oxygen, 'methane': methane, 'start': (0.0, room)}


def headers(g, tank, side):
    """[(mass, x)] of the 31 t; oxygen in the tip of the nose, methane behind it (Block 2) or at the common dome (Block 1)."""
    ratio = g['mixture_ratio']
    oxygen, methane = g['header_mass'] * ratio / (1 + ratio), g['header_mass'] / (1 + ratio)
    if side == 'front':
        first, end = fill_from_tip(g, oxygen / g['density_oxygen'])
        second, _ = fill_from_tip(g, methane / g['density_methane'], end)
        return [(oxygen, g['length'] - first), (methane, g['length'] - second)]
    depth, _ = sphere_in_nose(g, oxygen / g['density_oxygen'])
    r = (3 * methane / g['density_methane'] / (4 * math.pi))**(1 / 3)
    return [(oxygen, g['length'] - depth), (methane, tank['start'][0] + tank['oxygen'] - r)]


def residual(g, tank, mass, side, layer):
    """[(mass, x)] of what is left in the main tanks, packed against one end of a tank (belly down it lies somewhere between)."""
    if mass == 0:
        return []
    start = tank['start'][0 if side == 'rear' else 1]
    common, top = start + tank['oxygen'], start + tank['oxygen'] + tank['methane']

    def packed(part, density, low, high):
        half = part / density / g['section'] / 2
        return part, (low + half if side == 'rear' else high - half)
    if layer == 'strict':
        return [packed(mass, g['density_oxygen'], 0.0, common) if side == 'rear' else packed(mass, g['density_oxygen'], common, top)]
    ratio = g['mixture_ratio']
    return [packed(mass * ratio / (1 + ratio), g['density_oxygen'], start, common), packed(mass / (1 + ratio), g['density_methane'], common, top)]


def wall(g, low, high):
    """(area, mean x) of the outer wall between two stations."""
    step = (high - low) / STEPS
    area = moment = 0.0
    for i in range(STEPS):
        x = low + (i + 0.5) * step
        part = 2 * math.pi * radius_at(g['profile'], g['length'] - x) * step
        area, moment = area + part, moment + part * x
    return area, moment / area


def known(g, engines):
    """Engines, skin and tiles: the least a Ship of the spread layer can weigh (ruling 89)."""
    return engines + wall(g, 0.0, g['length'])[0] * g['skin_mass_per_area'] + g['tile_mass']


def dry(g, tank, mass, engines, side, layer):
    """[(mass, x)] of the dry Ship. Strict layer, lower end (engines only): nothing is left to place."""
    place = [(engines, 0.0 if side == 'rear' else g['engine_length'])]
    left = mass - engines
    if left <= 0:
        return place
    if layer == 'strict':
        return place + [(left, 0.0 if side == 'rear' else g['length'])]
    area, middle = wall(g, 0.0, g['length'])
    skin = area * g['skin_mass_per_area']
    left -= skin + g['tile_mass']
    if left < -1e-6:
        raise ValueError('skin, tiles and engines alone exceed the dry mass')
    common, top = tank['start'][0] + tank['oxygen'], tank['start'][1] + tank['oxygen'] + tank['methane']
    section = (0.0, common) if side == 'rear' else (top, g['length'])
    return place + [(skin, middle), (g['tile_mass'], middle), (left, wall(g, *section)[1])]


def mean(parts):
    return sum(m * x for m, x in parts) / sum(m for m, _ in parts)


def cases(g):
    ships = {'Block 2': (g['capacity_block2'], g['engines_block2'], (g['engines_block2'], g['dry_mass_dlr'], g['dry_mass_top_block2'])),
             'V3': (g['capacity_v3'], g['engines_v3'], (g['engines_v3'], g['dry_mass_dlr'], g['dry_mass_top_v3']))}
    out = []
    for (ship, (capacity, engines, masses)), left, layer in itertools.product(ships.items(), (0.0, g['residual_mass']), ('strict', 'spread')):
        tank = tanks(g, capacity)
        for mass in (masses if layer == 'strict' else (known(g, engines), *masses[1:])):
            ends = [mean(dry(g, tank, mass, engines, s, layer) + headers(g, tank, s) + residual(g, tank, left, s, layer)) for s in ('rear', 'front')]
            out.append({'ship': ship, 'engines': engines, 'dry_mass': mass, 'main_tank_residual': left, 'layer': layer, 'entry_mass': mass + g['header_mass'] + left, 'x': ends})
    return out


def heights(g, case):
    """(lowest, highest) z of the centre of mass. Strict: everything but the engines at the wall. Spread: what has no source on the windward or
    on the leeward half of the wall; tiles on the windward half and liquid at the wall below, both on the axis for the upper end."""
    total, half = case['entry_mass'], 2 / math.pi * g['radius']
    if case['layer'] == 'strict':
        most = g['radius'] * (total - case['engines']) / total
        return -most, most
    unknown = max(0.0, case['dry_mass'] - known(g, case['engines'])) * half
    liquid = (g['header_mass'] + case['main_tank_residual']) * g['radius']
    return -(unknown + g['tile_mass'] * half + liquid) / total, unknown / total


def result(g):
    rows = [{**c, 'z': heights(g, c)} for c in cases(g)]
    envelope = {layer: (min(r['x'][0] for r in rows if r['layer'] == layer), max(r['x'][1] for r in rows if r['layer'] == layer)) for layer in ('strict', 'spread')}
    return {'note': 'Range, not an estimate. Fixed before any trim result. x from the engine end, z away from the windward side.',
            'flags': ['spread layer is inferred and has to be run; strict layer is listed only', 'strict layer, lower dry mass: six engines only, a bound for calculation, not a possible Ship', 'position of the V3 header tanks not found'],
            'cases': rows, 'envelope_x': envelope}


def rounded(value):
    if isinstance(value, float):
        return round(value, 3)
    if isinstance(value, dict):
        return {k: rounded(v) for k, v in value.items()}
    return [rounded(v) for v in value] if isinstance(value, (list, tuple)) else value


def checks(g):
    found = cases(g)
    by = {(c['ship'], c['dry_mass'], c['main_tank_residual'], c['layer']): c['x'] for c in found}
    yield 'rear end behind front end', all(c['x'][0] < c['x'][1] for c in found)
    yield 'strict holds spread', all(by[k[:3] + ('strict',)][0] <= v[0] and v[1] <= by[k[:3] + ('strict',)][1] for k, v in by.items() if k[3] == 'spread' and k[:3] + ('strict',) in by)
    yield 'inside the vehicle', all(0 < x < g['length'] for c in found for x in c['x'])
    yield 'lightest spread Ship: only liquid and engines move it', all(c['x'][1] - c['x'][0] < 12 for c in found if c['layer'] == 'spread' and c['main_tank_residual'] == 0 and c['dry_mass'] < 1e5)
    yield 'z reaches both sides once there is unknown structure', all(heights(g, c)[0] < 0 < heights(g, c)[1] for c in found if c['layer'] == 'spread' and c['dry_mass'] > 1e5)
    yield 'even cylinder balances at its middle', math.isclose(wall(g, 0.0, 30.0)[1], 15.0, rel_tol=1e-6)
    volume = 20.0
    depth, end = fill_from_tip(g, volume)
    yield 'liquid in the tip lies before its end', 0 < depth < end < g['nose_length'] and sphere_in_nose(g, volume)[0] > depth
    cone = {**g, 'profile': [(0.0, 0.0), (10.0, 4.5)], 'nose_length': 10.0}
    yield 'cone: three quarters of its depth', math.isclose(fill_from_tip(cone, math.pi * 4.5**2 * 10 / 3 * 0.999)[0], 7.5, rel_tol=2e-3)


if __name__ == '__main__':
    given = load()
    outcome = [(n, bool(ok)) for n, ok in checks(given)]
    print('\n'.join(f"{'ok ' if ok else 'NOT'} {n}" for n, ok in outcome))
    found = rounded(result(given))
    if '--check' in sys.argv:
        assert json.loads(TARGET.read_text()) == json.loads(json.dumps(found)), 'the stored result differs'
    else:
        TARGET.write_text(json.dumps(found, indent=1, ensure_ascii=False) + '\n')
    for r in found['cases']:
        print(r['ship'], r['dry_mass'], r['main_tank_residual'], r['layer'], r['x'], r['z'])
    print(found['envelope_x'], tanks(given, given['capacity_v3']), tanks(given, given['capacity_block2']))
    raise SystemExit(not all(ok for _, ok in outcome))
