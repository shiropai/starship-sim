"""Shapes and grid fins of the booster comparison, tail first (C107 part 2c, docs/findings/C107_2c_booster_method.md).

Bodies are given from the end that meets the flow (x = 0 is the nozzle exit or the engine end). Sizes come from the drawings and dimension
tables of the reports; no coefficient was read for this file. [F] marks what is measured on a drawing.
"""
import math

import c107_ascent_formula as formula

CONE = math.tan(math.radians(18.0))      # half-angle of the nose cone of the solid rocket booster


def tail_first(length, nozzle, skirt, cylinder_from, nose, cut, radius):
    """Reversed booster: nozzle (exit radius, length), skirt (largest radius), cylinder from `cylinder_from`, nose cone (its length) cut at
    radius `cut` for the support rod."""
    kept = (radius - cut) / CONE
    end = length - nose
    return [(0.0, nozzle[0]), (nozzle[1], 0.9 * radius), (nozzle[1] * 1.003, skirt), (cylinder_from, radius), (end, radius), (end + kept, cut)]


def model(profile, diameter, length, reference, mach_re, q, area_ratio):
    area = math.pi / 4 * diameter**2
    return {'body': formula.body(profile, area, diameter, pointed=False), 'length': length, 'diameter': diameter, 'area': area,
            'reference': length - reference, 'reynolds': {m: re * diameter for m, re in mach_re.items()}, 'q': q, 'area_ratio': area_ratio}


_per_inch = lambda table: {m: re * 1e6 / 12 for m, re in table.items()}

# V: CR-141549, PDF pp. 36, 37, 41. W: CR-134435, PDF pp. 29, 34 to 39. X: DMS-DR-2150, PDF pp. 18, 25, 27 to 29 (inches; Reynolds number per foot, q in psi)
V = model(tail_first(9.806, (0.809 / 2, 0.352), 1.141 / 2, 9.806 - 8.924, 1.068, 0.3125, 0.4), 0.8, 9.806, 5.721,
          _per_inch({0.4: 5.40, 0.5: 4.00, 0.6: 4.95, 0.9: 6.25, 1.2: 6.62, 1.96: 6.92, 2.74: 4.70, 3.48: 6.96, 4.0: 6.30, 4.45: 5.20}),
          {0.4: 3.33, 0.5: 2.50, 0.6: 4.35, 0.9: 7.37, 1.2: 9.14, 1.96: 10.02, 2.74: 6.36, 3.48: 6.36, 4.0: 5.53, 4.45: 3.83}, (0.514 + 0.508) / 0.503)
W = model(tail_first(9.808, (0.798 / 2, 0.294), 1.082 / 2, 0.294 + 0.524, 1.059, 0.4 - 0.271 * CONE, 0.4), 0.8, 9.808, 5.557,
          _per_inch({1.96: 7.09, 2.74: 5.02, 3.48: 6.62, 4.0: 5.72, 4.45: 5.46, 4.96: 4.96}), {1.96: 10.25, 2.74: 6.37, 3.48: 6.86, 4.0: 5.16, 4.45: 4.08, 4.96: 3.07}, 201.1 / 109.98)
X = model(tail_first(36.75, (2.994 / 2, 1.095), 4.062 / 2, 1.095 + 1.975, 3.971, 1.5 - 1.130 * CONE, 1.5), 3.0, 36.75, 20.834,
          _per_inch({2.3: 1.5, 2.7: 1.5, 2.96: 1.5, 3.48: 2.0, 4.0: 2.0, 4.63: 2.0}), {2.3: 2.36, 2.7: 2.16, 2.96: 2.01, 3.48: 2.26, 4.0: 2.02, 4.63: 1.62}, 12.959 / 7.069)
# S: CR-120090 (DMS-DR-2012), 162-inch booster, PDF pp. 17 (conditions), 25, 26 and 31 (drawing); its skirt is wider than those of V and W
S = model(tail_first(10.394, (1.012 / 2, 0.260), 1.363 / 2, 0.260 + 0.584, 1.097, 0.4 - 0.271 * CONE, 0.4), 0.8, 10.394, 6.081,
          _per_inch({0.6: 4.95, 0.9: 6.25, 1.2: 6.62, 1.96: 6.92, 3.48: 6.96}), {0.6: 4.35, 0.9: 7.37, 1.2: 9.14, 1.96: 10.02, 3.48: 6.86}, (1.363 / 0.8)**2)
# C6, C8: TM X-1658, PDF pp. 4 and 9: plain cylinders with two flat ends, 1.5 in, moments about half the length; q is not given
C6, C8 = (model([(0.0, 0.75), (n * 1.5, 0.75)], 1.5, n * 1.5, n * 0.75, _per_inch({m: 1.0 for m in (1.5, 1.9, 2.36, 2.86)}), {}, 1.0) for n in (6, 8))
MODELS = {'V': V, 'W': W, 'X': X, 'S': S, 'C6': C6, 'C8': C8}
BALANCE = {'V': (1.0, 1.0, 0.25), 'S': (0.61, 0.61, 0.10)}        # lb, inch-lb, lb: normal force, pitching moment, axial force; PDF p. 37. W and X leave the column empty; S: PDF p. 17

# Super Heavy V3: 9 m and 72 m (data/vehicle.yaml), a plain cylinder with a flat end; the grid fins are added separately
BOOSTER_DIAMETER, BOOSTER_LENGTH = 9.0, 72.0
BOOSTER = formula.body([(0.0, 4.5), (BOOSTER_LENGTH, 4.5)], math.pi / 4 * BOOSTER_DIAMETER**2, BOOSTER_DIAMETER, pointed=False)


def fin(width, height, chord, inner, radius, area, share):
    """Grid fin: width b across the flow, along the force; height h away from the body; chord c; first lattice row at `inner` from the axis
    of a body of `radius`; `area`: reference area of its coefficients; `share`: lattice outline / (b h), None for the booster."""
    return {'width': width, 'height': height, 'chord': chord, 'inner': inner, 'outer': inner + height, 'radius': radius, 'area': area, 'share': share}


# G1: AIAA paper of NTRS 20110013520, PDF p. 4 fig. 5 (3.140 x 3.858 in, area .9 b h) and p. 6; chord 19 px of 164 px = 3.140 in [F, +-.04];
#     the post below the lattice is 55 px [F] = 1.05 in on the edge of the base, 5.94 in from the axis.
# G2: ICAS 2004-092, PDF p. 2 table 2 (15 cells, 375 mm2) and p. 4 fig. 2; width 45 px of 92 px = 30 mm [F, +-.5 mm]
# G3: ARL-TR-2318, PDF p. 16 text (span 1.1, chord .17 calibers); width two cell diagonals of .25 [F from fig. 7, +-.05]
FINS = {'G1': fin(3.140, 3.858, 0.364, 5.94 + 1.05, 5.94, math.pi / 4 * 11.88**2, 0.9), 'G2': fin(14.7, 30.0, 5.0, 10.16, 10.16, 324.3, 375.0 / (14.7 * 30.0)),
        'G3': fin(0.50, 1.1, 0.17, 0.5, 0.5, math.pi / 4, 375.0 / (14.7 * 30.0))}   # outline of G3 without a source: the smaller of the other two [analog]
FIN_FORCE_ERROR = {('G2', m): 0.01 * 400.0 / (q * 324.3) for m, q in ((0.5, 0.032), (0.8, 0.057), (1.2, 0.079), (2.0, 0.091))}   # 1 % of 400 N, q in MPa, PDF p. 2
BOOSTER_FINS = {'main': fin(3.58, 3.75, 1.47, 4.5, 4.5, BOOSTER['area'], None), 'small': fin(3.38, 3.55, 1.32, 4.5, 4.5, BOOSTER['area'], None),
                'large': fin(3.78, 3.95, 1.62, 4.5, 4.5, BOOSTER['area'], None)}   # photo estimates, +-.2, .2 and .15 m
FIN_COUNT, FIN_STATION = 3, BOOSTER_LENGTH - 4.88    # the station from the engine end is a photo estimate too
