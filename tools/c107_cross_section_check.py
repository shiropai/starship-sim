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
check('two plates far apart', added_mass(1e-3, stand_off=500.0, span=2.0)[0], 2 * math.pi * 1.0**2, 1e-3)
for phi, gap in ((92.0, 0.33), (95.1, 0.47), (98.0, 0.61), (92.0, 0.0)):
    for angle in (90.0, 45.0, 0.0):
        coarse, fine = (added_mass(R, phi, gap, angle, 3.8 - gap, n) for n in (80, 160))
        for k, plane in enumerate(('pitch', 'yaw')):
            check(f'aft {phi} deg {gap} m at {angle:.0f} deg {plane}, 160 against 80 points; slope {slope(fine[k], AREA):.3f}', coarse[k], fine[k], 1e-2)
sys.exit(1 if failed else 0)
