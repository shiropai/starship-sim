"""Checks of the flap forces at 30 to 90 deg (C107 part 2b, rulings 62 and 65).

    python3 tools/c107_belly_flaps_check.py
"""
import cmath
import json
import math

import c107_ascent_starship as starship
import c107_belly_compare as compare
import c107_belly_flaps as flaps
import c107_belly_models as models
import c107_plates as plates

BAD = []


def check(name, holds, detail=''):
    print('ok ' if holds else 'BAD', name, detail)
    if not holds:
        BAD.append(name)


def close(a, b, tolerance=1e-9):
    return abs(a - b) <= tolerance * max(1.0, abs(b))


FLAT = {'radius': 4.5, 'span': 3.8, 'chord': 13.0, 'tip': 8.0, 'phi': 90.0, 'stand_off': 0.0}
AREA = 3.8 * 10.5


def check_plates():
    d = plates.data()
    pairs = [(a, m, t, plates.plate(a, m, t)) for a in (0.36, 0.72, 0.93, 1.39, 2.76, 5.0) for m in (0.3, 0.5, 0.65, 0.8, 0.9, 1.01, 1.1, 1.18, 1.4, 1.6, 2.5, 4.6, 5.0) for t in range(0, 91, 3)]
    check('plate: least never above most, never negative', all(0 <= p[0] <= p[1] for *_, p in pairs), len(pairs))
    check('plate: no force along the stream', all(p == (0.0, 0.0) for _, _, t, p in pairs if t == 0))
    check('plate: below the bound by pressure', all(p[1] <= plates.pressure_bound(m) + 1e-9 for _, m, _, p in pairs if m >= 1.18))
    known = all(plates.plate(c['aspect'], c['mach'], p[0])[0] - 1e-9 <= (p[1] + p[2]) / 2 <= plates.plate(c['aspect'], c['mach'], p[0])[1] + 1e-9
                for c in d['supersonic']['curves'] for p in c['points'])
    known &= all(plates.low_speed(c['aspect'], p[0])[0] - 1e-9 <= (p[1] + p[2]) / 2 <= plates.low_speed(c['aspect'], p[0])[1] + 1e-9
                 for c in d['low_speed']['curves'] for p in c['points'])
    known &= all(plates.transonic(c, p[0])[0] - 1e-9 <= (p[1] + p[2]) / 2 <= plates.transonic(c, p[0])[1] + 1e-9
                 for c in d['transonic']['curves'] for s in ('base', 'top') for p in c[s])
    check('plate: every reading lies between its two ends', known)
    readings = [abs(p[1] - p[2]) for g in ('low_speed', 'supersonic') for c in d[g]['curves'] for p in c['points']]
    readings += [abs(p[1] - p[2]) for c in d['transonic']['curves'] for s in ('base', 'top') for p in c[s]] + [abs(p[1] - p[2]) for p in d['infinite_span']['points']]
    check('plate: two readings of every point agree within 0.025', max(readings) < 0.025, f'{len(readings)} points, largest {max(readings):.3f}')
    try:
        plates.plate(1.0, 1.0, 91.0)
        check('plate: an angle beyond 90 deg is refused', False)
    except ValueError:
        check('plate: an angle beyond 90 deg is refused', True)


def check_forces():
    for mach in (0.3, 1.0, 3.0):
        for end in plates.ENDS:
            force, centroid, ahead = flaps.flap_force(FLAT, mach, 90.0, 90.0, 0.72, end, 'plain')
            front = plates.plate(0.72, mach, 90.0)[plates.ENDS.index(end)]
            check(f'Mach {mach} {end}: flap straight out at 90 deg is the plate face on', close(force.imag, front * AREA) and abs(force.real) < 1e-9)
            exact = front * 3.8 * (13.0**2 + 13.0 * 8.0 + 8.0**2) / 6
            check(f'Mach {mach} {end}: it acts at the centroid', close(centroid, exact, 1e-4) and close(ahead, centroid, 1e-9))
    for angle in (90.0, 45.0, 0.0):
        root, direction = flaps.flap_line(4.5, 95.1, 0.47, angle)
        force = flaps.flap_force({**FLAT, 'phi': 95.1, 'stand_off': 0.0}, 0.3, 70.0, angle, 0.72, 'low', 'plain')[0]
        check(f'angle {angle:.0f}: the force is along the normal of the plate', abs((force * direction.conjugate()).real) < 1e-9 * abs(force) and force.imag > 0)
    right = flaps.flap_force({**FLAT, 'phi': 95.1}, 0.3, 70.0, 45.0, 0.72, 'high', 'faster')[0]
    other = flaps.flap_force({**FLAT, 'phi': 95.1}, 0.3, 70.0, 135.0, 0.72, 'high', 'faster')[0]
    check('the flap turned to the wrong side gives another force', abs(right - other) > 0.2 * abs(right), f'{right:.1f} against {other:.1f}')
    fast = flaps.flap_force(FLAT, 0.3, 90.0, 90.0, 0.72, 'low', 'faster')[0].imag / flaps.flap_force(FLAT, 0.3, 90.0, 90.0, 0.72, 'low', 'plain')[0].imag
    n, total, weight = 4000, 0.0, 0.0
    for i in range(n):
        s = (i + 0.5) / n
        width = 13.0 - 5.0 * s
        total += (1 + 4.5**2 / (4.5 + 3.8 * s)**2)**2 * width
        weight += width
    check('faster flow beside the body: the known integral', close(fast, total / weight, 1e-3), f'{fast:.3f}')
    point = 4.5 * cmath.exp(0.7j)
    check('potential flow does not cross the surface', abs((flaps.crossflow(point, 4.5) * (point / abs(point)).conjugate()).real) < 1e-12)
    fairing = {**FLAT, 'stand_off': 0.47}
    bare = flaps.flap_force({**fairing, 'span': 0.47}, 0.3, 90.0, 90.0, 0.72, 'low', 'plain')[0].imag
    tiny = flaps.flap_force({**fairing, 'span': 0.47 + 1e-6, 'tip': 13.0}, 0.3, 90.0, 90.0, 0.72, 'low', 'plain')[0].imag
    check('a flap of no length leaves the fairing', close(bare, plates.plate(0.72, 0.3, 90.0)[0] * 0.47 * 13.0) and close(tiny, bare, 1e-4), f'{bare:.3f} m^2')
    pivoted = models.n3_canard(-40.0)
    force = flaps.flap_force(pivoted[0], 1.96, 40.0, pivoted[1], 1.5, 'high', 'plain')[0]
    check('a panel turned into the stream carries nothing', abs(force) < 1e-9)
    force = flaps.flap_force(models.n3_canard(-60.0)[0], 1.96, 40.0, 90.0, 1.5, 'high', 'plain')[0]
    check('a panel turned past the stream pushes the other way', force.imag < 0)


def check_starship():
    """An open flap pushes to leeward; the whole-section value of R-474 at 90 deg, where that formula has no other term (ruling 65, point 2)."""
    for which in ('aft', 'forward'):
        cases = list(starship.flap_cases(which))
        machs, alphas = (0.3, 0.6, 1.0, 1.5, 3.0, 5.0), (30.0, 45.0, 60.0, 75.0, 90.0)
        open_flap = {(m, a): flaps.ends(cases, m, a, 90.0)['normal'] for m in machs for a in alphas}
        check(f'{which}: an open flap always pushes to leeward', min(v[0] for v in open_flap.values()) > 0)
        for mach in machs:
            values = [flaps.winged_section(c, mach, 90.0) for c in cases]
            low, high = min(v[0] for v in values), max(v[1] for v in values)
            ends = open_flap[mach, 90.0]
            text = f'{low:.0f} to {high:.0f} against {ends[0]:.0f} to {ends[1]:.0f} m^2'
            if mach == 0.3:
                check(f'{which} Mach {mach}: the whole section of R-474 lies between the ends', low >= ends[0] and high <= ends[1], text)
            else:
                print(f'    {which} Mach {mach}: R-474 whole section {text}')


def check_models():
    for name, area in (('N1 tail 0', 10.37), ('N2 F2 0', 2 * 0.408), ('N2 F6 0', 2 * 0.979), ('N2 F7 0', 2 * 1.100), ('N3 W6', 3.19), ('N3 canard 0', 0.782), ('O W1', 12.25), ('O W4', 13.254)):
        case, _ = compare.PANELS[name][0]()
        found = (case['chord'] + case['tip']) * (case['span'] - case['stand_off'])
        check(f'{name}: area of the report', abs(found / area - 1) < 0.01, f'{found:.3f} against {area}')
    clear = {a: models.n1_tail_clear_of_wake(a) for a in range(56, 87, 5)}
    check('N1: the tail lies outside the straight wake of the wing', min(clear.values()) > 0, f'{min(clear.values()):.2f} to {max(clear.values()):.2f} wing chords')
    case, angle = compare.PANELS['N2 F6 45'][0]()
    check('N2: fins are radial', abs(angle - 90.0) < 1e-9)
    case, angle = compare.PANELS['N1 tail 0'][0]()
    _, direction = flaps.flap_line(case['radius'], case['phi'], case['stand_off'], angle)
    check('N1: the tail rises 6 deg to leeward', close(math.degrees(cmath.phase(direction)), 6.0, 1e-9))


if __name__ == '__main__':
    check_plates()
    check_forces()
    check_models()
    check_starship()
    print(json.dumps(BAD) if BAD else 'all ok')
    raise SystemExit(bool(BAD))
