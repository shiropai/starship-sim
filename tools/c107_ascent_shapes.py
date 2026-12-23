"""Models and test conditions of the comparison groups of C107 part 2d (docs/findings/C107_2d_ascent_method.md, section 4). No measured
coefficient is in this file. x from the nose; body diameters for K, L, M, O; inches for N, V, W. [F] marks what was measured on a drawing.
"""
import math

from c107_ascent_formula import at_zero, body, many_fins

FULL_CIRCLE = math.pi / 4


def ogive(length, diameter=1.0, n=80):
    """Circular-arc tangent ogive."""
    r = diameter / 2
    big = (length**2 + r**2) / (2 * r)
    return [(length * i / n, math.sqrt(big**2 - (length - length * i / n)**2) + r - big) for i in range(n + 1)]


def round_cone(radius, half_angle_deg, end_x, end_r, n=30):
    """Sphere, tangent cone, up to (end_x, end_r)."""
    last = math.radians(90.0 - half_angle_deg)
    return [(radius - radius * math.cos(last * i / n), radius * math.sin(last * i / n)) for i in range(n + 1)] + [(end_x, end_r)]


def on_cylinder(nose, after, **how):
    x, r = nose[-1]
    return body(nose + [(x + after, r)], FULL_CIRCLE, 1.0, **how)


# K: TM X-3128, PDF p. 13 fig. 1 and p. 8; L: TR R-474, printed p. 24, the same noses with 2 and 4 diameters more
SHAPES = {'K N1C1': on_cylinder(ogive(3.0), 7.0), 'K N2C1': on_cylinder(ogive(3.5), 7.0), 'K N3C1': on_cylinder(ogive(5.0), 7.0),
          'K N7C1': on_cylinder(ogive(2.5), 7.0), 'L N2C1C2': on_cylinder(ogive(3.5), 9.0), 'L N7C1C3': on_cylinder(ogive(2.5), 11.0)}


def rounded_ogive():
    """K N4: the 3.5 ogive cut back to 3.0 by a tip of radius .2 (drawing: .7 d and .2 d); the arc is met where it reaches that radius."""
    full = [(x - 0.5, r) for x, r in ogive(3.5, n=400)]
    tip = [(0.2 - 0.2 * math.cos(t), 0.2 * math.sin(t)) for t in (math.radians(1.5 * i) for i in range(61))]
    joint = next(p for p in full if p[0] > 0.0 and p[1] >= math.sqrt(max(0.04 - (p[0] - 0.2)**2, 0.0)))
    return [p for p in tip if p[0] < joint[0]] + [p for p in full if p[0] >= joint[0]]


SHAPES['K N4C1'] = on_cylinder(rounded_ogive(), 7.0, pointed=False)

# M: TM X-1658, PDF p. 9 fig. 1: nose and afterbody fineness ratios; moments at half the length
for name, nose, after in (('cylinder', 0, 6), ('cylinder', 0, 8), ('cone', 3, 4), ('cone', 3, 6), ('cone', 3, 8), ('ogive', 3, 6), ('ogive', 5, 2), ('ogive', 5, 4), ('ogive', 5, 6)):
    front = [(0.0, 0.5)] if name == 'cylinder' else [(0.0, 0.0), (float(nose), 0.5)] if name == 'cone' else ogive(float(nose))
    SHAPES[f'M {name} {nose}+{after}'] = on_cylinder(front, float(after), pointed=name != 'cylinder')



def blunt_ogive(length, tip, n=60):
    """Sphere of radius `tip`, tangent arc, tangent to a cylinder of diameter 1 at `length`; the arc radius of TM X-311 fig. 1(a)."""
    if tip >= 0.5:
        return round_cone(0.5, 0.0, length, 0.5)
    big = ((length - tip)**2 + 0.25 - tip**2) / (2 * (0.5 - tip))
    joint = tip - (length - tip) * tip / (big - tip)
    first = math.acos((tip - joint) / tip) if tip else 0.0
    ball = [(tip - tip * math.cos(first * i / n), tip * math.sin(first * i / n)) for i in range(n)] if tip else []
    arc = lambda x: math.sqrt(big**2 - (length - x)**2) + 0.5 - big
    return ball + [(joint + (length - joint) * i / n, arc(joint + (length - joint) * i / n)) for i in range(n + 1)]


# X: TM X-311, PDF p. 14 to 16 fig. 1, d 1.00 in (M: 1.50 in, so not the same models): ogival noses 1 to 7, alone and with afterbodies of
# 1, 2 and 3 diameters. The flat and concave cylinder faces are not used.
X_NOSES = {1: (4.986, 0.0), 2: (5.009, 0.05), 3: (2.995, 0.10), 4: (5.060, 0.10), 5: (7.051, 0.10), 6: (4.980, 0.25), 7: (5.009, 0.50)}
for nose, (nose_length, tip) in X_NOSES.items():
    for after in (0.0, 1.002, 2.005, 3.007):
        SHAPES[f'X {nose}+{after:.0f}'] = on_cylinder(blunt_ogive(nose_length, tip), after, pointed=not tip) if after else body(blunt_ogive(nose_length, tip), FULL_CIRCLE, 1.0, pointed=not tip)

# Ruling 64. AA: NACA TN 3527, PDF p. 15 and 16: cones and tangent ogives of fineness ratio 3, 5, 7 alone and with 2, 4, 6, 10 diameters of
# cylinder, d 1 in. AB: NASA CR-61365, PDF p. 31 fig. 2: ogive 3 d and cylinder 7 d, THE SAME SHAPE as K N1C1 in two other tunnels; second
# shape with a 25 deg frustum, report only. AC: NASA TM X-56, PDF p. 11 fig. 1: body 1, ogive 5 d and cylinder 5 d, d 3.6 in.
for nose in (3, 5, 7):
    for kind, front in (('cone', [(0.0, 0.0), (float(nose), 0.5)]), ('ogive', ogive(float(nose)))):
        for after in (0, 2, 4, 6, 10):
            SHAPES[f'AA {kind} {nose}+{after}'] = on_cylinder(front, float(after)) if after else body(front, FULL_CIRCLE, 1.0)
SHAPES['AB O/C'] = on_cylinder(ogive(3.0), 7.0)
SHAPES['AB O/C/F/C'] = body(ogive(1.5, 0.5) + [(4.0, 0.25), (4.54, 0.5), (10.0, 0.5)], FULL_CIRCLE, 1.0, pointed=False)
SHAPES['AC body 1'] = on_cylinder(ogive(5.0), 5.0)
REPORT_ONLY = ('M cylinder', 'AB O/C/F/C')  # not slender; ruling 64 sections 1.4 and 2.2

# N: CR-74458, PDF p. 22 fig. 2, stations M.S. counted from the tail. Service module 2.032 from the 8 deg 58 min adapter; base area 10.97 in^2
# (PDF p. 8, engine skirts included); escape motor .343, its flare .694; the tower between motor and capsule is open lattice.
N_TOP, N_TAIL = 36.375, 0.291
N_BASE_RADIUS = math.sqrt(10.97 / math.pi)
_N = [(36.375, 0.0), (35.735, 0.343 / 2), (32.03, 0.343 / 2), (31.683, 0.694 / 2), (31.682, 0.0), (30.764, 0.0), (29.269, 1.016), (26.860, 1.016), (22.425, 1.716),
      (12.346, 1.716), (12.345, 1.696), (2.546, 1.696), (0.713, N_BASE_RADIUS), (N_TAIL, N_BASE_RADIUS)]
SHAPES['N 0 fins'] = body([(N_TOP - s, r) for s, r in _N], 9.03865, 3.3924, open_parts=[(N_TOP - 31.683, N_TOP - 30.764)], pointed=False)
N_REFERENCE_X = N_TOP - 1.320  # vehicle station 100

# V: CR-141549, PDF p. 41 fig. 1 and p. 38; W: CR-134435, PDF p. 47 fig. 2 and p. 37. Area .503 in^2, moment length .800 in
SRB_AREA = 0.503
V_LENGTH = 9.806
SHAPES['V clean'] = body(round_cone(0.073, 18.0, 1.068, 0.4) + [(8.924, 0.4), (V_LENGTH - 0.353, 1.141 / 2), (V_LENGTH - 0.352, 0.36), (V_LENGTH, 0.809 / 2)], SRB_AREA, 0.8, pointed=False)
W_LENGTH = 9.808
SHAPES['W clean'] = body(round_cone(0.077, 18.0, 1.059, 0.4) + [(1.059 + 7.931, 0.4), (W_LENGTH - 0.294, 1.082 / 2), (W_LENGTH - 0.293, 0.36), (W_LENGTH, 0.798 / 2)], SRB_AREA, 0.8, pointed=False)

# O: TM X-3309, table 1: exposed (s - r)/d, root chord, exposed area of both panels, on the body N1C1 of K
SHAPES['O'] = SHAPES['K N1C1']
WINGS = {'O ' + n: ('O', {'radius': 0.5, 'span': span, 'chord': chord, 'panels': area}) for n, span, chord, area in
         (('W1', 3.5, 3.5, 12.250), ('W2', 3.5, 2.9, 12.950), ('W3', 3.5, 2.5, 13.412), ('W4', 3.972, 2.622, 13.254), ('W5', 2.964, 3.295, 12.506))}
# N fins [F, 300 dpi, 67.6 px/in, +-2 px]: tip 3.27 in from the axis, root chord 1.30, tip chord .53; one horizontal pair for 4 fins
_FIN = {'radius': 1.696, 'span': 1.574, 'chord': 1.30, 'panels': (1.30 + 0.53) * 1.574}
WINGS['N 4 fins'] = ('N 0 fins', _FIN)
WINGS['N 8 fins'] = ('N 0 fins', {**_FIN, 'factor': many_fins(1.696, 3.27, 8)})

# Ruling 70. AD: NASA CR-413 (NTRS 19660010161): sharp cones of half-angle 10 to 40 deg alone and with 2.5 and 5.0 diameters of cylinder; only
# the filled symbols of its figures 7 and 8, second-hand from its reference 4. Names: half-angle + cylinder.
AD_ANGLES = tuple(sorted((*(10 + 2.5 * i for i in range(13)), 33.0)))  # measured at 10, 20, 33 and 40 deg
for angle in AD_ANGLES:
    for after in (0.0, 2.5, 5.0):
        cone_length = 0.5 / math.tan(math.radians(angle))
        front = [(0.0, 0.0), (cone_length, 0.5)]
        SHAPES[f'AD {angle:g}+{after:g}'] = on_cylinder(front, after) if after else body(front, FULL_CIRCLE, 1.0)
# AE: NASA TM X-53770 (NTRS 19690009748), PDF p. 34 fig. 2, calibers of the largest diameter; configurations 4 and 5 end at the gimbal station.
# The motor's own length and flare are not dimensioned [F, +-.02]; the open tower ends where the command module (33 deg) begins, x = .885.
_AE = [(0.0, 0.0), (0.033 / math.tan(math.radians(15.0)), 0.033), (0.60, 0.033), (0.66, 0.07), (0.661, 0.0), (0.884, 0.0), (0.885, 0.0105), (1.168, 0.1945),
       (1.631, 0.1945), (2.479, 0.328), (3.772, 0.328), (4.347, 0.5), (10.456, 0.5)]
for number in (4, 5):
    SHAPES[f'AE {number}'] = body(_AE, FULL_CIRCLE, 1.0, open_parts=[(0.66, 0.885)], pointed=False)

K_RE = {0.6: 6.5e5, 0.9: 6.5e5, 1.2: 3.8e5, 1.5: 3.8e5, 2.0: 3.8e5}
O_RE = {0.6: 4.3e5, 0.9: 4.3e5, 1.2: 3.8e5, 1.5: 3.8e5, 2.0: 3.8e5}
_foot = lambda table, diameter_in: {m: re * 1e6 * diameter_in / 12 for m, re in table.items()}
# V: Reynolds number per foot and dynamic pressure [psi], PDF p. 37; W: PDF p. 29; N: PDF p. 8, 12, 14, 15 (per foot, highest)
V_RE = _foot({0.4: 5.40, 0.5: 4.00, 0.6: 4.95, 0.8: 5.90, 0.9: 6.25, 1.0: 6.50, 1.2: 6.62, 1.96: 6.92, 2.74: 4.70, 3.48: 6.96, 4.0: 6.30, 4.45: 5.20}, 0.8)
V_Q = {0.4: 3.33, 0.5: 2.50, 0.6: 4.35, 0.8: 6.49, 0.9: 7.37, 1.0: 8.14, 1.2: 9.14, 1.96: 10.02, 2.74: 6.36, 3.48: 6.36, 4.0: 5.53, 4.45: 3.83}
W_RE = _foot({2.74: 5.02}, 0.8)  # the only run of the clean shape below 10 deg (PDF p. 44)
N_RE = _foot({0.7: 8.6, 0.8: 8.6, 0.9: 8.6, 1.0: 8.6, 1.1: 8.6, 1.2: 8.6, 1.4: 8.6, 1.61: 8.6, 2.01: 12.4, 2.41: 12.4, 2.99: 29.0, 3.39: 29.0, 3.98: 9.2, 4.75: 9.2}, 3.3924)
N_Q = {0.7: 8.8, 0.8: 9.8, 0.9: 10.6, 1.0: 11.1, 1.1: 12.9, 1.2: 12.9, 1.4: 13.9, 1.61: 13.9, 2.01: 17.3, 2.41: 21.8, 2.99: 32.0, 3.39: 22.4, 3.98: 10.6, 4.75: 10.5}
M_RE = {1.50: 1.25e5, 1.90: 1.25e5, 2.36: 1.25e5, 2.86: 1.25e5}  # 1e6 per foot times 1.50 in; Mach numbers as printed on figs. 4 to 7
X_RE = {2.37: 0.90e6, 2.98: 1.0e6, 3.90: 1.37e6}  # per inch times 1.00 in, PDF p. 4; the middle one is blurred in print (1.0x)
AA_RE = {3.00: 0.79e6, 4.24: 0.72e6, 5.05: 0.35e6}  # PDF p. 16; Mach 6.28 is outside the table of the ascent
AB_RE = {0.4: 3e5, 0.8: 1e6, 1.2: 1e6, 2.0: 1e6}      # only for the error table: every reading brings its own (fig. 4 is drawn over it)
AC_RE = {2.01: 3.46e6 * 0.3}
AD_RE = {m: 6e6 * 1.75 / 12 for m in (0.7, 0.8, 0.9, 0.95, 1.0, 1.1, 1.2, 1.46, 1.5, 1.96, 2.0)}  # 5.3 to 6.8 million per foot, d 1.75 in; no effect at zero angle
AE_RE = {m: 1e6 for m in (0.5, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.46, 1.53, 1.6, 1.96, 2.0, 2.4, 2.5, 2.99, 4.0, 4.96, 5.04)}  # nominal Mach numbers of its table 1; no effect at zero angle
REYNOLDS = {'AD': AD_RE, 'AE': AE_RE, 'AA': AA_RE, 'AB': AB_RE, 'AC': AC_RE, 'X': X_RE, 'K': K_RE, 'L': {m: K_RE[m] for m in (0.6, 0.9, 1.2, 2.0)}, 'M': M_RE, 'N': N_RE, 'V': V_RE, 'W': W_RE, 'O': O_RE}


def balance_error(group, mach, n_error=0.020):
    """(C_N, C_m) one bound of the report's own accuracy statement; 0 where it has none (NO_STATEMENT)."""
    if group == 'V':  # 1.0 lb and 1.0 in-lb at every load, PDF p. 37
        q = V_Q[mach]
        return 1.0 / (q * SRB_AREA), 1.0 / (q * SRB_AREA * 0.8)
    if group == 'N':  # .020 at 11.6 psi, PDF p. 12, INFERRED: the print could also be .20, which is only listed (ruling 63)
        return (n_error * 11.6 / N_Q[mach],) * 2
    if group == 'X':  # PDF p. 5, "maximum inaccuracies"
        return 0.150, 0.150
    if group == 'AC':  # PDF p. 6: C_L and C_m
        return 0.009, 0.001
    return 0.0, 0.0  # K, L, M, O: none in the text; W: the accuracy column of its table is empty


NO_STATEMENT = ('K', 'L', 'M', 'O', 'W', 'AB', 'AD', 'AE')
DERIVATIVE_ERROR = {3.00: (0.15, 0.10), 4.24: (0.15, 0.10), 5.05: (0.20, 0.15)}  # AA, PDF p. 16: slope per radian, centre [d], "maximum"


N_ANGLES = (-4, -2, 0, 2, 4)  # deg; the report does not say which readings its slopes rest on, so the five points of the error table are assumed


def derivative_error(group, mach, n_error=0.020):
    """(slope per radian, centre [length unit of the shape]) at zero angle; AD and AE print none for their coefficients. N prints slopes and
    centres but only a balance error: it is carried over through a straight line and the calculated centre."""
    if group == 'AA':
        return DERIVATIVE_ERROR[mach]
    if group != 'N':
        return 0.0, 0.0
    force = balance_error('N', mach, n_error)[0] / math.sqrt(sum(math.radians(a) ** 2 for a in N_ANGLES))
    slope, x = at_zero(SHAPES['N 0 fins'], mach)
    return force, math.hypot(force, (N_REFERENCE_X - x) / 3.3924 * force) / slope * 3.3924


ALPHA_ERROR = {'X': 0.25, 'AB': 0.25}  # deg; X PDF p. 5; AB flow angles of the repeated test, PDF p. 13; the others print none
ALPHA_ERROR_SLOW = {'AB': 0.7}         # deg, below Mach 0.8, same page


def reference(shape):
    """(x of the moment reference, moment length) of the C_m printed for this shape."""
    group = shape.split()[0]
    if group in ('K', 'O'):  # 4 diameters ahead of the base
        return SHAPES[shape if group == 'K' else 'O']['length'] - 4.0, 1.0
    if group == 'AC':  # about the middle, on the body length (PDF p. 5)
        return 5.0, 10.0
    if group in ('M', 'X'):
        return SHAPES[shape]['length'] / 2, 1.0
    if group == 'AD':  # the joint of cone and cylinder
        return SHAPES[shape]['profile'][1][0], 1.0
    return {'L': (0.0, 1.0), 'AA': (0.0, 1.0), 'AB': (0.0, 1.0), 'AE': (10.456, 1.0), 'N': (N_REFERENCE_X, 3.3924), 'V': (5.721, 0.8), 'W': (5.557, 0.8)}[group]
