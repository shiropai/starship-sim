"""The 400 cases for the check of the closed loop (C136; docs/findings/C136_closed_loop_method.md, section 5), drawn once with seed 1034.

    python3 tools/c136_check_cases.py [--check]     writes data/reference/c136/check_cases.json, or recomputes and compares

Evenly spread to fill the ranges: NOT a probability. Every case has its own five inertias (c136_inertia.py). The Rust program refuses to fly them before
the rules are final.
"""
import json
import sys

import c136_cg_range as cg
import c136_inertia as inertia

TARGET = cg.ROOT / 'data/reference/c136/check_cases.json'
SEED, CASES, FIRST_NUMBER = 1034, 400, 2000
RESIDUAL = 70000.0              # kg, upper end (ruling 31)
FIRST_ANGLES = (64.0, 28.0, 38.0)
BELLY = (62.5, 90.0)
CHANGES = (5.0, 1.2)            # Mach; from 28 deg only 5: the table below begins at 30 deg
MASK = (1 << 64) - 1


class SplitMix64:
    """The generator of core/src/determinism.rs."""

    def __init__(self, state):
        self.state = state

    def uniform(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) & MASK
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        return ((z ^ (z >> 31)) >> 11) / (1 << 53)


def between(low, high, u):
    return low + (high - low) * u


def draw(g, source, number):
    """Eleven numbers for every case, used or not."""
    ship, dry, left, first, belly, change, *place, side = [source.uniform() for _ in range(11)]
    name, block = (('Block 2', 'block2'), ('V3', 'v3'))[int(2 * ship)]
    dry_mass = between(cg.known(g, g[f'engines_{block}']), g[f'dry_mass_top_{block}'], dry)
    residual = between(0.0, RESIDUAL, left)
    first_angle = FIRST_ANGLES[int(3 * first)]
    return {'number': number, 'ship': name, 'dry_mass': dry_mass, 'main_tank_residual': residual, 'entry_mass': dry_mass + g['header_mass'] + residual,
            'alpha_first': first_angle, 'alpha_belly': between(*BELLY, belly), 'belly_below_mach': 5.0 if first_angle == 28.0 else CHANGES[int(2 * change)],
            'place_above': place[:2], 'place_below': place[2:], 'side': 1 if side < 0.5 else -1, 'arrangements': inertia.ship(g, name, dry_mass, residual)}


def result(g):
    source = SplitMix64(SEED)
    return {'note': 'Evenly spread inside the ranges, not a probability. place: 0 is the lower end of C_N, C_A, 1 the upper.', 'seed': SEED, 'cases': [draw(g, source, FIRST_NUMBER + i) for i in range(CASES)]}


if __name__ == '__main__':
    found = inertia.rounded(result(cg.load()))
    if '--check' in sys.argv:
        assert json.loads(TARGET.read_text()) == json.loads(json.dumps(found)), 'the stored cases differ'
    else:
        TARGET.write_text(json.dumps(found, separators=(',', ':')) + '\n')
    rows = found['cases']
    count = lambda k: {v: sum(r[k] == v for r in rows) for v in sorted({r[k] for r in rows})}
    print(len(rows), count('ship'), count('alpha_first'), count('belly_below_mach'), count('side'), min(r['entry_mass'] for r in rows), max(r['entry_mass'] for r in rows))
