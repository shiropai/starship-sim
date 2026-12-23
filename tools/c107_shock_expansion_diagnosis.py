"""Why tools/c107_shock_expansion_check.py misses some values printed in NACA TR 1328: two trials, theory values only, no measurement.
Neither trial is used anywhere else. docs/findings/C107_2d_second_method.md, section 1.8.

  python3 tools/c107_shock_expansion_diagnosis.py
"""
import functools
import json
import math

import numpy as np

import c107_shock_expansion as se
import c107_shock_expansion_check as check
from c107_cone_flow import cone

COARSE_ANGLES = [5, 7.5, 10, 12.5, 15, 17.5, 20, 22.5, 25]  # assumed: a cone table that starts at 5 deg; the report does not say how it was read
corner = se.tangents


@functools.lru_cache(None)
def pressures(mach):
    return [1.0] + [cone(mach, math.radians(a))[0] for a in COARSE_ANGLES]


def straight(mach, angle):
    """Exact cone, but with the pressure on a straight line between the table's angles."""
    _, m, slope = cone(mach, angle) if angle > 0 else (1.0, mach, 2.0)
    return float(np.interp(math.degrees(angle), [0] + COARSE_ANGLES, pressures(mach))), m, slope


def from_the_shoulder(profile):
    """The cylinder behind an ogive starts at the shoulder instead of at the last corner of the tangent body."""
    elements, points = corner(profile)
    return (elements, points) if points is None else (elements[:-1] + [(elements[-1][0], *points[-1])], points)


def largest(table, shape, i, mach):
    kind, fineness = shape.split()
    got = np.array([se.pointed(check.profile(kind, float(fineness), a), mach, check.CIRCLE, axial_moment=False) for a in table['afterbody_diameters']])
    off = np.abs(got - np.array([table['slope'][shape][i], table['centre'][shape][i]]).T)
    return f'{off[:, 0].max():.3f} {off[:1 if (shape, mach) == check.NAMED else None, 1].max():.3f}'


if __name__ == '__main__':
    with open(check.THEORY) as f:
        tr1328 = json.load(f)['tr1328']
    print('largest difference in slope and in centre: as programmed | cone pressure on straight lines from 5 deg | cylinder from the shoulder')
    for name in tr1328['slope']:
        for row, number in enumerate(tr1328['mach']):
            line = [largest(tr1328, name, row, number)]
            se.cone = straight
            line.append(largest(tr1328, name, row, number))
            se.cone, se.tangents = cone, from_the_shoulder
            line.append(largest(tr1328, name, row, number))
            se.tangents = corner
            print(f"{name} Mach {number}: {' | '.join(line)}")
