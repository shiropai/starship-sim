"""Checks of c107_cross_section.py against closed forms. Pass: every line within its limit; exits 1 otherwise."""
import math
import sys

from c107_cross_section import added_mass, slope

R = 4.5
AREA = math.pi * R**2
failed = []


def check(name, value, expected, limit):
    error = abs(value - expected) / abs(expected)
    print(f'{"ok " if error <= limit else "BAD"} {name}: {value:.6f}, expected {expected:.6f}')
    if error > limit:
        failed.append(name)


check('circle alone', added_mass(R)[0], AREA, 1e-12)
for span in (2.1, 3.8):
    s = R + span
    both = added_mass(R, span=span)
    check(f'open flaps {span} m, pitch', both[0], math.pi * (s**2 - R**2 + R**4 / s**2), 1e-3)
    check(f'open flaps {span} m, yaw plane sees a line', both[1], AREA, 1e-6)
    check(f'increment of the slope {span} m', slope(both[0] - AREA, AREA), 2 * (s**2 - R**2)**2 / (s * R)**2, 1e-3)
# two plates in line far from a vanishing circle: gap 2g, tips at b; no net circulation on either plate
check('vanishing circle, one plate of 2b', added_mass(1e-4, span=3.0)[0], math.pi * 3.0001**2, 1e-3)
# far apart, each plate alone: pi c^2/4 for a plate of chord c broadside on
check('two plates far apart', added_mass(1e-3, stand_off=500.0, span=2.0, sealed=False)[0], 2 * math.pi * 1.0**2, 1e-3)
# the fairing filled in: values of the supervisor's own program in ruling 62, printed with two decimals
for phi, gap, by_angle in ((92.0, 0.33, (3.39, 2.51, 0.76)), (98.0, 0.61, (3.33, 2.68, 1.02))):
    for angle, expected in zip((90.0, 45.0, 0.0), by_angle):
        value = slope(added_mass(R, phi, gap, angle, 3.8 - gap)[0] - AREA, AREA)
        check(f'ruling 62, {phi} deg {gap} m at {angle:.0f} deg', value, expected, 0.006 / expected)
for phi, gap in ((92.0, 0.33), (95.1, 0.47), (98.0, 0.61)):
    joined = slope(added_mass(R, 90.0, 0.0, 90.0, 3.8)[0] - AREA, AREA)
    check(f'open and sealed at {phi} deg against the formula without fairing', slope(added_mass(R, phi, gap, 90.0, 3.8 - gap)[0] - AREA, AREA), joined, 2e-2)
for angle in (90.0, 45.0, 10.0):
    for k, plane in enumerate(('pitch', 'yaw')):
        check(f'vanishing fairing at {angle:.0f} deg {plane}', added_mass(R, 95.0, 1e-5, angle, 3.0)[k], added_mass(R, 95.0, 0.0, angle, 3.0)[k], 1e-3)
for sealed in (True, False):
    for phi, gap in ((92.0, 0.33), (95.1, 0.47), (98.0, 0.61)):
        for angle in (90.0, 45.0, 0.0):
            coarse, fine = (added_mass(R, phi, gap, angle, 3.8 - gap, n, sealed) for n in (80, 160))
            for k, plane in enumerate(('pitch', 'yaw')):
                name = f'aft {phi} deg {gap} m at {angle:.0f} deg {plane} {"sealed" if sealed else "with gap"}'
                check(f'{name}, 160 against 80 points; increment {slope(fine[k] - AREA, AREA):.3f}', coarse[k], fine[k], 1e-2)
sys.exit(1 if failed else 0)
