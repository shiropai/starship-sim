"""Shapes of the wind-tunnel models of C107 sets A to J, as input for the panel program (no measured coefficient here).

Axes: x from nose to tail, y to the right, z up; the flow comes from below at positive angle of attack. A flap has its hinge
from left to right and is described flat; its angle turns the trailing edge down when positive. Each number carries the page
or figure of its report; [D] marks a value derived here. Drawings were measured on 300 dpi renderings.
The bodies of sets F, H, I and J cannot be rebuilt: only the control surface and a plate for the wing, fin or belly ahead of
the hinge are used, so the shade of a flap on the body is left out there (no sideslip in these sets).
"""
import math

INCH2_PER_FT2 = 144.0


def _rad(deg):
    return math.radians(deg)


def flap(hinge, tip, angle=0.0):
    return {'hinge': [list(p) for p in hinge], 'tip': [list(p) for p in tip], 'angle_deg': angle}


def mirrored(quad):
    """The same surface on the other side, hinge again from left to right."""
    flip = lambda p: [p[0], -p[1], p[2]]
    return {**quad, 'hinge': [flip(quad['hinge'][1]), flip(quad['hinge'][0])], 'tip': [flip(quad['tip'][1]), flip(quad['tip'][0])]}


def sphere_cone(radius, half_angle, x_center, x_end, r_end, n=60):
    """Profile points of a spherical nose followed by a cone to (x_end, r_end)."""
    last = _rad(90.0 - half_angle)
    arc = [(x_center - radius * math.cos(last * i / n), radius * math.sin(last * i / n)) for i in range(n + 1)]
    return [list(p) for p in arc] + [[x_end, r_end]]


# A: TN 3861, PDF p. 4: 0.5 in cylinders with ends parallel to the stream; coefficients on length times diameter.
# With such ends the flow puts no axial force on them, so C_A is 0 (`no_axial`); the profile below has a flat front instead.
CYLINDER_A = {'body': [[0.0, 0.25], [4.0, 0.25]], 'reference': [2.0, 0.0, 0.0], 'area': 4.0 * 0.5, 'length': 4.0, 'moment_length': 4.0, 'no_axial': True}
# B: TM X-1487, PDF p. 11 fig. 2(a): diameter 2.98 in, length 6.110 in, moments about the middle; area pi d^2/4, moment length = length.
CYLINDER_B = {'body': [[0.0, 1.49], [6.11, 1.49]], 'reference': [3.055, 0.0, 0.0], 'area': math.pi * 1.49**2, 'length': 6.11, 'moment_length': 6.11}


def cone_cylinder_c(d, cone, cylinder):
    """C: TN D-840, PDF p. 24 fig. 4 (in); coefficients on the planform area."""
    return {'body': [[0.0, 0.0], [cone, d / 2], [cone + cylinder, d / 2]], 'reference': [0.0, 0.0, 0.0],
            'area': d * (cone / 2 + cylinder), 'length': cone + cylinder, 'moment_length': cone + cylinder}


BODIES_C = {'5 deg': cone_cylinder_c(0.468, 2.675, 2.808), '10 deg': cone_cylinder_c(0.519, 1.472, 3.115),
            '15 deg': cone_cylinder_c(0.537, 1.002, 3.223), '20 deg': cone_cylinder_c(0.547, 0.751, 3.281)}


def cone_d(length, reference_ahead_of_base, body):
    return {'body': body, 'reference': [length - reference_ahead_of_base, 0.0, 0.0], 'area': math.pi / 4, 'length': length, 'moment_length': 1.0}


# D: TN D-1606, PDF p. 6 fig. 2, in base diameters: 9 deg cones without spherical afterbody.
BODIES_D = {'h/R 0': cone_d(3.155, 1.150, [[0.0, 0.0], [3.155, 0.5]]),
            'h/R 0.32': cone_d(2.120 + 0.162, 1.018, sphere_cone(0.162, 9.0, 0.162, 2.282, 0.5)),
            'h/R 0.65': cone_d(1.047 + 0.330, 0.702, sphere_cone(0.330, 9.0, 0.330, 1.377, 0.5))}

# E, circular wing: TM X-65, PDF p. 23 fig. 2(a) (in); the flap is .450 wide and .230 long, its angle is 0 along the axis of the
# wing disc and -90 in the wing plane (sketch in fig. 6 and the symbol list, PDF p. 4), bent away from the flow in between.
WING_RADIUS = 1.710 / 2
WING_HINGE = math.sqrt(WING_RADIUS**2 - 0.225**2)  # [D]


def wing_e(angle):
    surface = flap([(WING_HINGE, -0.225, 0), (WING_HINGE, 0.225, 0)], [(WING_HINGE, -0.225, 0.230), (WING_HINGE, 0.225, 0.230)], -angle)
    plate = flap([(WING_HINGE, -0.225, 0), (WING_HINGE, 0.225, 0)], [(-WING_HINGE, -0.225, 0), (-WING_HINGE, 0.225, 0)])
    return {'flaps': [surface], 'plates': [plate], 'reference': [0.0, 0.0, 0.0], 'area': math.pi * WING_RADIUS**2, 'moment_length': 1.710,
            'flap_area': 0.230 * 0.450}


def cone_e(angle):
    """E, blunt conical body: PDF p. 23 fig. 2(g): two flaps .450 x .450 centred on the base edge, sides parallel to the 15 deg
    cone, moments at .5 of the length 1.60; the sketches in fig. 17(c) and (d), PDF p. 39, show the trailing edge up for negative angles."""
    outward = 0.450 * math.tan(_rad(15.0))
    y0, y1 = WING_RADIUS - 0.225, WING_RADIUS + 0.225
    right = flap([(1.60, y0, 0), (1.60, y1, 0)], [(2.05, y0 + outward, 0), (2.05, y1 + outward, 0)], angle)
    # sphere of radius .57 at the nose, 15 deg cone to the base
    body = sphere_cone(0.57, 15.0, 0.57, 1.60, WING_RADIUS)
    return {'body': body, 'flaps': [right, mirrored(right)], 'reference': [0.80, 0.0, 0.0], 'area': math.pi * WING_RADIUS**2, 'moment_length': 1.710,
            'flap_area': 2 * 0.450**2}


def elevons_f(angle):
    """F: TM X-2611, PDF p. 14 fig. 1 and p. 18-19 fig. 4, body lengths: hinge corner .066 ahead of the base at y .090, outer
    edge y .233, hinge and trailing edge swept 31 deg, chord .072, flush with the flat belly .060 below the moment centre (x .659)."""
    sweep = math.tan(_rad(31.0))
    x0, y0, y1, base_y, z = 1.000 - 0.066, 0.090, 0.233, 0.0785, -0.060
    x1 = x0 + (y1 - y0) * sweep
    right = flap([(x0, y0, z), (x1, y1, z)], [(1.000, base_y, z), (x1 + 0.072, y1, z)], angle)
    # wing ahead of the hinge, leading edge measured on fig. 1: x .36 at y .090, .89 at y .233
    plate = flap([(x0, y0, z), (x1, y1, z)], [(0.36, y0, z), (0.89, y1, z)])
    half = ((1.000 - x0) + 0.072) / 2 * (y1 - (y0 + base_y) / 2)
    return {'flaps': [right, mirrored(right)], 'plates': [plate, mirrored(plate)], 'reference': [0.659, 0.0, 0.0],
            'area': 248.39 / 30.5**2, 'moment_length': 1.0, 'flap_area': 2 * half}


def lander_g(with_flap, width):
    """G: AIAA 2002-4408, PDF p. 5 fig. 2 and p. 12 table 1, diameters: 70 deg cone, nose radius .249, shoulder .0232, afterbody
    43.4 deg; the flap stands radially on the leeward side at the end of the shoulder. Height .174 measured on fig. 3(d)."""
    rn, rs, half, back = 0.249, 0.0232, _rad(70.0), _rad(43.4)
    nose = [(rn - rn * math.cos(t), rn * math.sin(t)) for t in [(math.pi / 2 - half) * i / 30 for i in range(31)]]
    r_c = 0.5 - rs
    r_start = r_c + rs * math.cos(half)
    x_start = nose[-1][0] + (r_start - nose[-1][1]) / math.tan(half)
    x_c = x_start + rs * math.sin(half)
    turn = [-half + (half + back) * i / 20 for i in range(21)]
    shoulder = [(x_c + rs * math.sin(t), r_c + rs * math.cos(t)) for t in turn]
    x_h, r_h = shoulder[-1]
    tail = (x_h + (r_h - 0.20) / math.tan(back), 0.20)  # the small end is in the shadow
    top = 0.5 + 0.174
    surface = flap([(x_h, width / 2, r_h), (x_h, -width / 2, r_h)], [(x_h, width / 2, top), (x_h, -width / 2, top)])
    return {'body': [list(p) for p in nose + shoulder + [tail]], 'flaps': [surface] if with_flap else [], 'reference': [0.0, 0.0, 0.0],
            'area': 7.07 / 9.0, 'moment_length': 1.0, 'flap_area': width * (top - 0.5)}


# Table 1 gives flap area / frontal area .0606; the flap drawn in fig. 3(d) is only .0276 (.523 in by .373 in). Both are run.
LANDER_WIDTHS = {'area of table 1': 0.0606 * 7.07 / 9.0 / 0.174, 'width of figure 3': 0.373 / 3.0}

HL20 = {'reference': [3.117, 0.0, 0.0], 'area': 11.9088, 'moment_length': 5.772}  # H: TM-1999-209357, PDF p. 6-7 and p. 15
HL20_BELLY = -0.08 * 5.772


def hl20_elevon(angle, incidence=6.6):
    """Both elevons. Fig. 2(a)-(c), PDF p. 15-17 (in): fin at 50 deg dihedral, root line turned up by 6.6 deg and out by 1.25 deg;
    root leading edge measured at x 3.548, y 1.33, z -.04 from the moment centre line; elevon outline from fig. 2(c)."""
    up, out, dihedral = _rad(incidence), _rad(1.25), _rad(50.0)
    r = (math.cos(up) * math.cos(out), math.cos(up) * math.sin(out), math.sin(up))
    u0 = (0.0, math.cos(dihedral), math.sin(dihedral))
    along = sum(a * b for a, b in zip(u0, r))
    u = [a - along * b for a, b in zip(u0, r)]
    size = math.sqrt(sum(a * a for a in u))
    at = lambda s, h: tuple(p + s * a + h * b / size for p, a, b in zip((3.548, 1.33, -0.04), r, u))
    outer, inner = (2.540, 1.218), (1.923, 0.233)  # hinge ends in the fin plane, fig. 2(b)
    length = 1.162
    d = [(b - a) / length for a, b in zip(outer, inner)]
    spot = lambda t, c: at(outer[0] + t * d[0] - c * d[1], outer[1] + t * d[1] + c * d[0])  # t along the hinge, c aft
    tip_part = flap([spot(0.243, 0), spot(0, 0)], [spot(0.243, 0.295), spot(0, 0.110)], angle)
    main = flap([spot(length, 0), spot(0.243, 0)], [spot(1.047, 0.295), spot(0.243, 0.295)], angle)
    lead = math.tan(_rad(62.0))
    fin = flap([at(*inner), at(*outer)], [at(inner[1] * lead, inner[1]), at(outer[1] * lead, outer[1])])
    right = [main, tip_part]
    area = (0.110 + 0.295) / 2 * 0.243 + 0.295 * (0.804 + (length - 0.243)) / 2
    return {**HL20, 'flaps': right + [mirrored(q) for q in right], 'plates': [fin, mirrored(fin)], 'flap_area': 2 * area}


def _hl20_belly_plate():
    return flap([(5.101, -1.4, HL20_BELLY), (5.101, 1.4, HL20_BELLY)], [(0.6, -1.4, HL20_BELLY), (0.6, 1.4, HL20_BELLY)])


def hl20_body_flap(angle):
    """Left flap, fig. 2(d), PDF p. 18: .640 wide, .421 behind the hinge; its rear edge is the body end (5.772 in)."""
    x, z = 5.772 - 0.421, HL20_BELLY
    surface = flap([(x, -1.15, z), (x, -0.51, z)], [(5.772, -1.15, z), (5.772, -0.51, z)], angle)
    return {**HL20, 'flaps': [surface], 'plates': [_hl20_belly_plate()], 'flap_area': 0.640 * 0.421}


def hl20_skewed_flap(angle):
    """Left flap with the hinge skewed 25 deg: .194 behind the plate's front edge on one side, .477 on the other."""
    front, z = 5.772 - 0.671, HL20_BELLY
    surface = flap([(front + 0.194, -1.15, z), (front + 0.477, -0.51, z)], [(5.772, -1.15, z), (5.772, -0.51, z)], angle)
    return {**HL20, 'flaps': [surface], 'plates': [_hl20_belly_plate()], 'flap_area': 0.640 * (0.671 - (0.194 + 0.477) / 2)}


def closing_angle(thickness, rear):
    """[D] Angle between chord and lower surface over the last `rear` of the chord, NACA 4-digit modified section with maximum
    thickness at .4: d1 .315 from the table of NTRS 19760003945 (d2 -.233, d3 -.032 follow from thickness and zero slope at .4), without the
    trailing-edge thickness .002, for 20 % thickness. The report only says "Rockwell Mod
    NASA xxxx-64", so the modification is unknown."""
    rise = thickness / 0.2 * (0.315 * rear - 0.233 * rear**2 - 0.032 * rear**3)
    return math.degrees(math.atan(rise / rear))


SHUTTLE = {
    # I: CR-128798, PDF p. 29-32, 37, 39; full-scale inches
    'I': {'reference': (1076.48, 400.0), 'moment_length': 474.81, 'inner': (115.0, 114.78, 0.208), 'outer': (468.3, 55.00, 0.400),
          'elevon_z': 278.0, 'incidence': 3.0, 'thickness': (0.10, 0.12), 'body_flap_width': 265.0, 'body_flap_z': 278.4, 'body_flap_tilt': -4.4},
    # J: CR-134423, PDF p. 29, 30, 35, 37
    'J': {'reference': (1076.7, 375.0), 'moment_length': 474.8, 'inner': (119.1, 118.004, 0.2096), 'outer': (468.3, 55.192, 0.4004),
          'elevon_z': 280.0, 'incidence': 0.5, 'thickness': (0.113, 0.12), 'body_flap_width': 262.0, 'body_flap_z': 275.0, 'body_flap_tilt': -3.9},
}
BODY_END, BODY_FLAP_LENGTH, BODY_FLAP_AREA = 1528.3, 84.7, 142.64 * INCH2_PER_FT2


def elevon_tilt(name):
    """[D] Angle of the elevon's lower surface to the body axis at zero deflection (trailing edge down positive)."""
    s = SHUTTLE[name]
    closing = [closing_angle(t, side[2]) for t, side in zip(s['thickness'], (s['inner'], s['outer']))]
    return s['incidence'] - sum(closing) / 2


def shuttle_elevons(name, angle, hinge_x, tilt=None):
    """Both elevons, hinge line without sweep. The height of the hinge at the lower surface is [D] from the wing table: height of the
    quarter chord, incidence, dihedral and half the section thickness, I 278 in, J 280 in."""
    s = SHUTTLE[name]
    z = s['elevon_z'] - s['reference'][1]
    (y0, c0, part0), (y1, c1, part1) = s['inner'], s['outer']
    turn = angle + (elevon_tilt(name) if tilt is None else tilt)
    right = flap([(hinge_x, y0, z), (hinge_x, y1, z)], [(hinge_x + c0, y0, z), (hinge_x + c1, y1, z)], turn)
    wing = flap([(hinge_x, y0, z), (hinge_x, y1, z)], [(hinge_x - c0 / part0 + c0, y0, z), (hinge_x - c1 / part1 + c1, y1, z)])
    return {'flaps': [right, mirrored(right)], 'plates': [wing, mirrored(wing)], 'reference': [s['reference'][0], 0.0, 0.0],
            'area': 2690.0 * INCH2_PER_FT2, 'moment_length': s['moment_length'], 'flap_area': (c0 + c1) * (y1 - y0)}


def shuttle_body_flap(name, angle, tilt=None):
    """Hinge at the body end X 1528.3; length 84.7 in and planform 142.64 ft2 (I). J lists 93 in from X 1520, which also ends at
    X 1613 and has the same planform, so the same exposed length is used [D]. The rear width follows from the area [D]. Height and
    zero angle are measured on the three-view drawings; J's drawing shows the flap deflected, so the belly's angle ahead is used."""
    s = SHUTTLE[name]
    z = s['body_flap_z'] - s['reference'][1]
    root = s['body_flap_width']
    tip = 2 * BODY_FLAP_AREA / BODY_FLAP_LENGTH - root
    end = BODY_END + BODY_FLAP_LENGTH
    turn = angle + (s['body_flap_tilt'] if tilt is None else tilt)
    surface = flap([(BODY_END, -root / 2, z), (BODY_END, root / 2, z)], [(end, -tip / 2, z), (end, tip / 2, z)], turn)
    belly = flap([(BODY_END, -root / 2, z), (BODY_END, root / 2, z)], [(400.0, -root / 2, z), (400.0, root / 2, z)])
    return {'flaps': [surface], 'plates': [belly], 'reference': [s['reference'][0], 0.0, 0.0], 'area': 2690.0 * INCH2_PER_FT2,
            'moment_length': s['moment_length'], 'flap_area': BODY_FLAP_AREA}
