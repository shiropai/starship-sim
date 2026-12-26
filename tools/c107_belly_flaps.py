"""Force of flaps on a cylinder at 30 to 90 deg angle of attack, both ends (C107 part 2b, rulings 62 and 65).

Every flap is a plate of its own: the angle between the stream and its plane gives the coefficient (c107_plates), the force is along
its normal. Axes of the section: y to the right, z to the leeward side, as in c107_cross_section; the azimuth of the hinge is counted
from the leeward line, a flap angle of 90 deg is radially outward and 0 deg along the tangent towards the leeward side.

Not calculated: the wake of one flap on another, the suction a plate feels inside the wake of the body, hinge moments, moving flaps.
"""
import itertools
import math

import c107_ascent_formula as formula
import c107_plates as plates
from c107_cross_section import flap_line

STRIPS = 40
LEANING = math.sin(math.radians(15.0))
CROSSFLOW_RE = tuple(10**(5 + 0.1 * i) for i in range(31))
WAYS = ('plain', 'sheltered', 'faster', 'body')


def crossflow(point, radius):
    """Potential flow of speed 1 towards the leeward side round the circle, as y + i z."""
    return (-1j - 1j * radius**2 / point**2).conjugate()


def pieces(case, angle, sealed=True):
    """Plates of the right-hand flap: (root point, direction, length, chord at both ends). The fairing between body and flap runs along the
    radius and does not turn; with the gap open it carries nothing."""
    root, direction = flap_line(case['radius'], case['phi'], case['stand_off'], angle)
    flap = (root, direction, case['span'] - case['stand_off'], case['chord'], case['tip'])
    if case['stand_off'] <= 0.0 or not sealed or case.get('open_root'):
        return [flap] if flap[2] > 0.0 else []
    outward = root / abs(root)
    fairing = (outward * case['radius'], outward, case['stand_off'], case['chord'], case['chord'])
    return [fairing, flap] if flap[2] > 0.0 else [fairing]


def aspects(case, angle):
    """Aspect ratios to run: one flap alone and mirrored in the body; a flap that leans is blown along its span as well, so the inverse too."""
    span = case['span'] - case['stand_off'] if case.get('open_root') else case['span']
    alone = 2 * span / (case['chord'] + case['tip'])
    both = (alone, 2 * alone)
    leans = abs(flap_line(case['radius'], case['phi'], case['stand_off'], angle)[1].imag) > LEANING
    return both + tuple(1 / a for a in both) if leans else both


def strip_force(point, normal, radius, mach, alpha, aspect, way):
    """{end: force per area and free dynamic pressure on the plate, as y + i z} and the angle to the stream."""
    across, along = math.sin(alpha), math.cos(alpha)
    if way == 'sheltered' and abs(point.real) < radius and point.imag * across > 0.0:
        return {end: 0j for end in plates.ENDS}, 0.0
    velocity = across * (crossflow(point, radius) if way == 'faster' else 1j)
    through = (velocity * normal.conjugate()).real
    square = abs(velocity)**2 + along**2
    theta = math.degrees(math.asin(min(1.0, abs(through) / math.sqrt(square))))
    side = math.copysign(1.0, through)
    return {end: side * square * c * normal for end, c in zip(plates.ENDS, plates.plate(aspect, mach, round(theta, 2)))}, theta


def body_change(case, mach, alpha):
    """Force on half the body beside the flap when the edges fix the separation there: its drag rises to that of a winged section."""
    mach_n = mach * math.sin(alpha)
    rise = max(max(formula.WINGED_DRAG, high) - low for low, high in (formula.drag(mach_n, math.log10(re)) for re in case.get('reynolds', CROSSFLOW_RE)))
    return rise * case['radius'] * case['chord'] * math.sin(alpha)**2


def flap_force(case, mach, alpha_deg, angle, aspect, end, way, sealed=True):
    """(force / free dynamic pressure as y + i z [m^2], its x times the z part, the same with the plates' own centre of pressure).

    x is counted from the lower end of the root towards the nose. A case may have an `incidence` [deg]: the whole panel is turned about
    a line across the body, so it meets the stream at the sum of both angles and its normal leans back; and a `sweep` [deg] of the lower edge."""
    alpha, incidence = math.radians(alpha_deg), math.radians(case.get('incidence', 0.0))
    lower = math.tan(math.radians(case.get('sweep', 0.0)))
    total, centroid, ahead = 0j, 0.0, 0.0
    for root, direction, length, chord, tip in pieces(case, angle, sealed):
        for i in range(STRIPS):
            s = (i + 0.5) / STRIPS
            width = chord + (tip - chord) * s
            force, theta = strip_force(root + direction * length * s, 1j * direction, case['radius'], mach, alpha + incidence, aspect, way)
            part = force[end] * width * length / STRIPS
            part = complex(part.real, part.imag * math.cos(incidence))
            total += part
            middle = width / 2 - lower * length * s
            towards = math.copysign(1.0, math.cos(alpha + incidence)) if abs(math.cos(alpha + incidence)) > 1e-9 else 0.0
            centroid += part.imag * middle
            ahead += part.imag * (middle + width * towards * plates.forward_shift(theta))
    if way == 'body':
        change = body_change(case, mach, alpha)
        total, centroid, ahead = total + 1j * change, centroid + change * case['chord'] / 2, ahead + change * case['chord'] / 2
    return total, centroid, ahead


def variants(case, mach, alpha, angle, sealed=True):
    """Every combination of the open choices. The flow round the body is either faster beside it or separated from the edges of the flap,
    never both (ruling 65, point 2)."""
    for aspect, end, way in itertools.product(aspects(case, angle), plates.ENDS, WAYS):
        yield (aspect, end, way), flap_force(case, mach, alpha, angle, aspect, end, way, sealed)


HELD = 0.02  # part of the largest force: the point of attack is not asked of smaller forces


def ends(cases, mach, alpha, angle, sealed=True):
    """Outermost normal and side force of the right-hand flap [m^2] and height of the force above the lower end of the root [m]."""
    found = [(key, v) for case in cases for key, v in variants(case, mach, alpha, angle, sealed)]
    normal, side = [v[0].imag for _, v in found], [v[0].real for _, v in found]
    least = HELD * max(abs(v) for v in normal)
    at = [v[k] / v[0].imag for _, v in found if abs(v[0].imag) > least for k in (1, 2)]
    low, high = min(found, key=lambda f: f[1][0].imag), max(found, key=lambda f: f[1][0].imag)
    return {'normal': (min(normal), max(normal)), 'side': (min(side), max(side)), 'station': (min(at), max(at)) if at else None, 'from': (low[0], high[0])}


def winged_section(case, mach, alpha_deg):
    """Half of the increment of TR R-474 for flaps straight out: 1.2 on body and plate together, less the bare body, at both ends."""
    alpha = math.radians(alpha_deg)
    panel = (case['chord'] + case['tip']) / 2 * case['span']
    curves = [formula.drag(mach * math.sin(alpha), math.log10(re)) for re in CROSSFLOW_RE]
    every = [formula.WINGED_DRAG * (case['radius'] * case['chord'] + panel) - c * case['radius'] * case['chord'] for pair in curves for c in pair]
    return min(every) * math.sin(alpha)**2, max(every) * math.sin(alpha)**2
