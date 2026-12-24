"""Wind-tunnel models of C107 part 2b (N1 to N5), dimensions in inches from the drawings and dimension sheets of the reports.

Only drawings, dimension sheets and test conditions were read for this file, no coefficients. `lower_end`: distance of the lower end
of the root from the nose. Heights are counted from the axis towards the leeward side.
"""
import math

from c107_ascent_shapes import WINGS


def panel(radius, side, height, dihedral, span, chord, tip, lower_end, **more):
    """A right-hand panel whose root is at (side, height): the same description as a flap (hinge azimuth, stand-off, angle)."""
    azimuth = math.degrees(math.atan2(side, height))
    gap = max(0.0, math.hypot(side, height) - radius)
    case = {'radius': radius, 'span': span + gap, 'chord': chord, 'tip': tip, 'phi': azimuth,
            'stand_off': gap, 'open_root': True, 'lower_end': lower_end, **more}
    return case, 180.0 - azimuth - dihedral


def equal_area(outer, inner, area, tip):
    """Span and root chord of a trapezoid with the area of a fin that starts on a flare."""
    span = outer - inner
    return span, 2 * area / span - tip


# N1: DMS-DR-1191, figures 2, 6 and 8 (printed pages 16, 20, 22), sheets on printed pages 25, 27, 28. Body 2.892 wide and 2.694 deep.
N1_RE = tuple(k * 1e5 for k in (4, 5, 6, 7, 8, 9))     # crossflow Reynolds number on the diameter, 2.5 to 3.85 million per foot
N1_AXIS = 2.667
N1 = {'length': 19.02, 'area': 31.36, 'reference_length': 2.24, 'moment_centre': 11.98}


def n1_tail(incidence=0.0):
    inner, height = 1.446, 2.185 - N1_AXIS - (2.869 - 1.446) * math.tan(math.radians(6.0))
    return panel(1.446, inner, height, 6.0, 4.655 - inner, 2.147, 1.073, 16.873 + 2.147, reynolds=N1_RE, incidence=incidence, sweep=12.5)


def n1_wing():
    slope = math.tan(math.radians(4.0))
    chord = 3.027 + (1.213 - 3.027) * 1.446 / 7.400
    lower_end = 12.892 + 0.75 * 2.240 - (3.167 - 1.446) * math.tan(math.radians(4.78))
    return panel(1.446, 1.446, 1.680 - N1_AXIS - (3.167 - 1.446) * slope, 4.0, 7.400 - 1.446, chord, 1.213, lower_end,
                 reynolds=N1_RE, incidence=2.0, sweep=4.78)


# N2: DMS-DR-1208, figures 3, 4, 5, 10, 11 and tables III to VII. "Dihedral" is the place of the fin round the body; every fin is radial.
N2_RE = tuple(k * 1e5 for k in (2, 3, 5, 7, 10))
N2 = {'N1B1': {'length': 7.223, 'area': 0.933, 'reference_length': 7.223, 'moment_centre': 4.334},
      'N2B2': {'length': 5.858, 'area': 2.159, 'reference_length': 5.858, 'moment_centre': 3.515}}
N2_FLARE = (1.091 / 2 + 1.558 / 2) / 2


def n2_fin(name, dihedral):
    if name == 'F7':
        radius, span, chord, tip, end = 1.658 / 2, 1.127, 1.457, 0.485, N2['N2B2']['length']
    else:
        reach, area, tip = {'F2': (0.781, 0.408, 0.337), 'F6': (1.127, 0.979, 0.485)}[name]
        radius, end = N2_FLARE, N2['N1B1']['length']
        span, chord = equal_area(1.091 / 2 + reach, radius, area, tip)
    place = math.radians(dihedral)
    return panel(radius, radius * math.cos(place), radius * math.sin(place), dihedral, span, chord, tip, end, reynolds=N2_RE)


# N3: DMS-DR-1160, table III. Canard on the body axis, turned as a whole; wings with 5 deg of dihedral.
N3_RE = N2_RE
N3 = {'length': 8.0, 'area': 0.7854}


def n3_canard(incidence):
    chord, tip, span = 1.203, 0.241, 1.084 / 2
    mean = 2 / 3 * (chord**2 + chord * tip + tip**2) / (chord + tip)
    spanwise = span / 3 * (chord + 2 * tip) / (chord + tip)
    lower_end = 1.448 + 0.75 * mean + spanwise * math.tan(math.radians(2.37))
    return panel(0.5, 0.5, 0.0, 0.0, span, chord, tip, lower_end, reynolds=N3_RE, incidence=incidence, sweep=-2.37)


def n3_wing(name):
    """Wings on the aft body, exposed panels only. Their place along the body is not in the sheets: no centre of pressure (None)."""
    if name == 'W6':     # root chord 0.162 below the axis at the body side
        return panel(0.5, 0.5, -0.162, 5.0, (4.30 - 1.0) / 2, 1.321, 0.614, None, reynolds=N3_RE, sweep=20.75)
    if name == 'W9':     # delta wing on the lower side of the body, taken from the side of the body outwards
        chord = 3.170 + (0.3365 - 3.170) * 0.5 / (4.392 / 2)
        return panel(0.5, 0.5, -0.5, 5.0, 4.392 / 2 - 0.5, chord, 0.3365, None, reynolds=N3_RE, sweep=0.56)
    raise ValueError(name)


# N4: DMS-DR-1245, figures 2 to 4 and 6, tables I to III: two wedge fins on the end of a cylinder with a 40 deg cone, no wing. The root lies on
# the side of the body at the height of the axis and the fin leans 30 deg to the leeward side: a flap angle of 60 deg, not a place round the body.
N4_RE = tuple(k * 1e6 * 1.346 / 12 for k in (4.7, 4.9, 5.0, 6.3, 6.5, 6.7))     # table I, taken as million per foot
N4 = {'length': 5.443, 'area': 1.423, 'reference_length': 5.443, 'moment_centre': 3.266}


def n4_fin(name):
    span, sweep = {'F2': (1.055, 13.45), 'F3': (0.703, 2.88)}[name]
    return panel(0.673, 0.673, 0.0, 30.0, span, 1.204, 0.401, N4['length'], reynolds=N4_RE, sweep=sweep)


# N5: DMS-DR-1228, figures 4, 5, 6 and 10 and table III: two radial fins 30 deg above the horizontal at the end of the body B1, without or with the
# shroud S1. The drawn fins are polygons with a notch at the lower edge; the trapezoid of the calculation has their exposed area, their reach and
# their centre along the body (ruling 92). The moment reference and its length are printed in ways that do not agree: four combinations.
N5_LENGTH, N5_BODY = 17.981, 1.762
N5_RE = tuple(k * 1e6 * 0.2937 for k in (3.55, 3.75, 3.8, 3.9, 3.95))
N5_REFERENCES = tuple((centre, length) for centre in (10.789, 10.475) for length in (17.981, 17.46))
N5 = tuple({'length': N5_LENGTH, 'area': 9.75, 'reference_length': length, 'moment_centre': centre} for centre, length in N5_REFERENCES)
N5_DRAWN = {'V1': ((0.0, 0.0), (0.0, 4.45), (2.952, 2.350), (2.952, 0.748), (0.867, 0.0)),        # (height above the body, distance ahead of its end)
            'V2': ((0.0, 0.0), (0.0, 3.95), (2.689, 2.033), (2.689, 0.647), (0.867, 0.0))}
N5_SHROUD = ((0.0, 3.58), (0.618, 2.05), (0.8695, 0.0))
N5_FINS = {'V2': ('V2', False), 'S1V1': ('V1', True), 'S1V2': ('V2', True)}


def centre_of_area(polygon):
    """(area, mean height, mean distance ahead) of a polygon."""
    pairs = [(a, b, a[0] * b[1] - b[0] * a[1]) for a, b in zip(polygon, polygon[1:] + polygon[:1])]
    twice = sum(c for *_, c in pairs)
    return abs(twice) / 2, *(sum((a[i] + b[i]) * c for a, b, c in pairs) / (3 * twice) for i in (0, 1))


def n5_exposed(name):
    """The drawn fin, without the part inside the shroud where there is one."""
    fin, shroud = N5_FINS[name]
    drawn = N5_DRAWN[fin]
    if not shroud:
        return drawn
    return (*reversed(N5_SHROUD), *drawn[1:4])            # both fins begin on the body, ahead of the shroud


def n5_shape(name):
    """{radius, span, chord, tip, sweep} of the trapezoid and, for the record, its centre and that of the drawn fin [lengths of the body]."""
    fin, shroud = N5_FINS[name]
    area, height, ahead = centre_of_area(n5_exposed(name))
    reach = N5_BODY + N5_DRAWN[fin][2][0]
    radius = (N5_BODY + N5_BODY + N5_SHROUD[-1][0]) / 2 if shroud else N5_BODY
    if shroud:
        tip = N5_DRAWN[fin][2][1] - N5_DRAWN[fin][3][1]
        span, chord = equal_area(reach, radius, area, tip)
    else:
        span, chord = reach - radius, N5_DRAWN[fin][1][1]
        tip = 2 * area / span - chord
    middle, outward = (chord**2 + chord * tip + tip**2) / (3 * (chord + tip)), span * (chord + 2 * tip) / (3 * (chord + tip))
    sweep = math.degrees(math.atan2(middle - ahead, outward))     # of the lower edge, so that the centre along the body is that of the drawing
    return {'radius': radius, 'span': span, 'chord': chord, 'tip': tip, 'sweep': sweep, 'area': area,
            'ahead': {'drawing': ahead / N5_LENGTH, 'trapezoid': (middle - math.tan(math.radians(sweep)) * outward) / N5_LENGTH, 'square lower edge': middle / N5_LENGTH},
            'from_axis': {'drawing': N5_BODY + height, 'trapezoid': radius + outward}}


def n5_fin(name):
    s, place = n5_shape(name), math.radians(30.0)
    return panel(s['radius'], s['radius'] * math.cos(place), s['radius'] * math.sin(place), 30.0, s['span'], s['chord'], s['tip'], N5_LENGTH, reynolds=N5_RE, sweep=s['sweep'])


# O: NASA TM X-3309, table 1, dimensions in body diameters (as in c107_ascent_shapes.py): thin wings straight out on a cylinder.
O_LENGTH = 7.0


def o_wing(name):
    _, wing = WINGS['O ' + name]
    span, chord = wing['span'], wing['chord']
    return panel(0.5, 0.5, 0.0, 0.0, span, chord, max(0.0, wing['panels'] / span - chord), None, reynolds=N2_RE)


def n1_tail_clear_of_wake(alpha_deg):
    """Distance [wing chords] of the upper edge of the tail from the straight line that leaves the lower edge of the wing with the stream,
    at the smallest of nine places along the tail; positive: the tail lies outside, on the stream side."""
    wing, _ = n1_wing()
    alpha, least = math.radians(alpha_deg), math.inf
    for k in range(9):
        side = 1.446 + (4.655 - 1.446) * k / 8
        chord = wing['chord'] + (wing['tip'] - wing['chord']) * (side - 1.446) / wing['span']
        wing_edge = wing['lower_end'] + (side - 1.446) * math.tan(math.radians(4.78))
        wing_height = 1.680 + (side - 3.167) * math.tan(math.radians(4.0))
        tail_edge = 16.873 + (side - 1.446) * math.tan(math.radians(29.0))
        tail_height = 2.185 + (side - 2.869) * math.tan(math.radians(6.0))
        along, up = tail_edge - wing_edge, tail_height - wing_height
        least = min(least, (along * math.sin(alpha) - up * math.cos(alpha)) / chord)
    return least
