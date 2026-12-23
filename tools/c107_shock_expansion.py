"""Second-order shock-expansion method near zero angle of attack (C107 part 2d, second method).

Pointed noses: NACA TR 1328 (NTRS 19930091011), equations 7 to 10, 14, 19 and 21; the pressure gradient behind a corner is the one of its
appendix, equation B14, because the text prints a wrong angle in equation 7. Spherical noses: NASA TN D-4865 (NTRS 19690000884), modified
Newtonian flow up to the slope at which a wedge would just hold its shock, then the same expansion along equivalent bodies.
Pressures in free-stream pressures, angles in radians, lengths in any one unit with x from the nose.
"""
import functools
import math

import numpy as np

from c107_cone_flow import GAMMA, cone, supersonic

LOWEST_MACH = 1.50                       # lowest Mach number tested in TN D-4865
ALPHA_FOR_SLOPE = math.radians(1.0)
NOSE_STATIONS = 10                       # tangent points of a curved nose, TR 1328
SPHERE_PARTS = 20                        # TN D-4865
MERIDIANS = 24
CYLINDER_PARTS = 400
FEW_POINTS = 4                           # a profile of so few points is made of cones and cylinders


def expansion_angle(m):
    k = math.sqrt((GAMMA + 1) / (GAMMA - 1))
    b = math.sqrt(max(m * m - 1, 0.0))
    return k * math.atan(b / k) - math.atan(b)


def mach_after(angle):
    """Mach number of a Prandtl-Meyer angle."""
    if angle < 0:
        raise ValueError('turned back below Mach 1')
    low, high = 1.0, 60.0
    for _ in range(60):
        middle = (low + high) / 2
        low, high = (middle, high) if expansion_angle(middle) < angle else (low, middle)
    return (low + high) / 2


def total(m):
    return (1 + (GAMMA - 1) / 2 * m * m)**(GAMMA / (GAMMA - 1))


def mach_of(p, stagnation):
    return math.sqrt(max(2 / (GAMMA - 1) * ((stagnation / p)**((GAMMA - 1) / GAMMA) - 1), 0.0))


def stream_tube(m):
    return (1 / m) * ((1 + (GAMMA - 1) / 2 * m * m) / ((GAMMA + 1) / 2))**((GAMMA + 1) / (2 * (GAMMA - 1)))


def b_factor(p, m):
    return GAMMA * p * m * m / (2 * (m * m - 1))


def compliance(p, m):
    """lambda = 2 gamma p / sin(2 mu)."""
    return 2 * GAMMA * p / math.sin(2 * math.asin(1 / m))


def turn(p, m, gradient, before, after, radius):
    """Isentropic corner: (pressure, Mach number, pressure gradient along the surface) behind it."""
    m2 = mach_after(expansion_angle(m) + before - after)
    p2 = p * total(m) / total(m2)
    share = stream_tube(m) / stream_tube(m2)
    b2 = b_factor(p2, m2)
    return p2, m2, b2 / radius * (share * math.sin(before) - math.sin(after)) + b2 / b_factor(p, m) * share * gradient


def largest_wedge(m):
    """Largest turning angle with an attached oblique shock."""
    s2 = ((GAMMA + 1) / 4 * m**2 - 1 + math.sqrt((GAMMA + 1) * (1 + (GAMMA - 1) / 2 * m**2 + (GAMMA + 1) / 16 * m**4))) / (GAMMA * m**2)
    return deflection(m, math.asin(math.sqrt(s2)))


def deflection(m, wave):
    s2 = (m * math.sin(wave))**2
    return math.atan(2 / math.tan(wave) * (s2 - 1) / (m * m * (GAMMA + math.cos(2 * wave)) + 2))


def compress(p, m, gradient, before, after, radius):
    """Sharp concave corner with an attached shock, equations B20 and B21; None if the shock is detached."""
    angle = after - before
    if angle >= largest_wedge(m):
        return None
    low, high = math.asin(1 / m), None
    waves = np.linspace(low, math.pi / 2, 400)
    high = waves[int(np.argmax([deflection(m, w) for w in waves[1:]])) + 1]
    for _ in range(60):
        middle = (low + high) / 2
        low, high = (middle, high) if deflection(m, middle) < angle else (low, middle)
    wave = (low + high) / 2                       # from the flow ahead: sigma - delta_u
    behind = wave - angle                         # sigma - delta_d
    s, c = math.sin(wave), math.cos(wave)
    n2 = (m * s)**2
    p2 = p * (1 + 2 * GAMMA / (GAMMA + 1) * (n2 - 1))
    m2 = math.sqrt((1 + (GAMMA - 1) / 2 * n2) / (GAMMA * n2 - (GAMMA - 1) / 2)) / math.sin(behind)
    if m2 <= 1:
        return None
    t = math.tan(angle)
    f = 4 / (GAMMA + 1) * (1 + (GAMMA - 1) / 2 * m * m) * s * (((GAMMA + 1) * t * c - s) * n2 + s) / (1 + (1 - 2 * s * s + 2 * t * s * c) * n2)
    b1, b2, mu = b_factor(p, m), b_factor(p2, m2), math.asin(1 / m2)
    right = 2 * b2 / radius * (s * math.sin(before) / math.sin(behind) - math.sin(after))
    right += gradient * (b2 * s / (b1 * math.sin(behind)) + (p2 / p - f) * c * math.tan(mu) / math.sin(behind))
    return p2, m2, right / (1 + math.tan(mu) / math.tan(behind))


def along(p2, gradient, conical, distance):
    """(pressure, gradient, share left of the corner value) at a distance along a frustum; constant if the series would diverge."""
    if conical == p2 or gradient == 0 or (gradient > 0) != (conical > p2):
        return p2, 0.0, 1.0
    left = math.exp(-gradient * distance / (conical - p2))
    return conical - (conical - p2) * left, gradient * left, left


# pointed noses

def tangents(profile):
    """[(slope, x of the corner ahead, radius there)] of the tangent body, and the tangent points (x, r, element) where it is evaluated."""
    x, r = np.array(profile, float).T
    if len(x) <= FEW_POINTS:
        return [(math.atan2(r[i + 1] - r[i], x[i + 1] - x[i]), x[i], r[i]) for i in range(len(x) - 1)], None
    ends = int(np.argmax(r >= r[-1] * (1 - 1e-9)))
    middle, slope = (x[1:ends + 1] + x[:ends]) / 2, np.diff(r[:ends + 1]) / np.diff(x[:ends + 1])
    at = np.linspace(x[0], x[ends], NOSE_STATIONS + 1)
    rate = lambda q: (slope[0] + (q - middle[0]) * (slope[1] - slope[0]) / (middle[1] - middle[0]) if q < middle[0]
                      else slope[-1] + (q - middle[-1]) * (slope[-1] - slope[-2]) / (middle[-1] - middle[-2]) if q > middle[-1] else float(np.interp(q, middle, slope)))
    k, y = np.array([rate(q) for q in at]), np.interp(at, x, r)
    k[-1] = 0.0 if abs(k[-1]) < 1e-3 else k[-1]
    corners = [(at[0], y[0])]
    for i in range(1, len(at)):
        q = (y[i] - y[i - 1] + k[i - 1] * at[i - 1] - k[i] * at[i]) / (k[i - 1] - k[i])
        corners.append((q, y[i - 1] + k[i - 1] * (q - at[i - 1])))
    return [(math.atan(s), *c) for s, c in zip(k, corners)], list(zip(at, y))


def pointed(profile, mach, area, axial_moment=True):
    """(dC_N/d(alpha) per radian, centre of pressure x) of a pointed body of cones, cylinders or one curved nose with a cylinder.
    The report integrates loading * r * x; a balance also feels the axial pressure on the slope of the surface, loading * r * r tan(delta)
    (ruling 71). `axial_moment` False leaves it out, only to compare with the report's own tables."""
    elements, points = tangents(profile)
    if not supersonic(mach, elements[0][0]):
        raise ValueError(f'the flow on a nose of {math.degrees(elements[0][0]):.1f} deg is not supersonic at Mach {mach}')
    x_end = profile[-1][0]
    p, m, loading = *cone(mach, elements[0][0])[:2], math.tan(elements[0][0]) * cone(mach, elements[0][0])[2]
    gradient, force, moment, nose = 0.0, 0.0, 0.0, [loading]
    for i, (angle, x0, r0) in enumerate(elements):
        own = math.tan(angle) * cone(mach, angle)[2] if angle > 0 else 0.0
        if i:
            p2, m2, g2 = turn(p, m, gradient, elements[i - 1][0], angle, r0)
            start = loading * compliance(p2, m2) / compliance(p, m)
        else:
            p2, m2, g2, start = p, m, 0.0, loading
        conical, stagnation = cone(mach, angle)[0], p2 * total(m2)
        value = lambda x: (lambda left: (1 - left) * own + left * start)(along(p2, g2, conical, (x - x0) / math.cos(angle))[2] if i else 1.0)
        last = i == len(elements) - 1
        stop = x_end if last else elements[i + 1][1]
        if points is None or last:
            begin = x0 if points is None else points[-1][0]
            if points is not None:
                nose.append(value(begin))
            xs = np.linspace(begin, stop, CYLINDER_PARTS + 1)
            radius = r0 + math.tan(angle) * (xs - x0)
            f = np.array([value(x) for x in xs]) * radius
            force, moment = force + simpson(f, xs), moment + simpson(f * (xs + axial_moment * radius * math.tan(angle)), xs)
        elif i:
            nose.append(value(points[i][0]))
        p, gradient, left = along(p2, g2, conical, (stop - x0) / math.cos(angle)) if i else (p2, 0.0, 1.0)
        m, loading = mach_of(p, stagnation), (1 - left) * own + left * start if i else loading
    if points is not None:
        xs, r = np.array(points).T
        f = np.array(nose) * r
        slopes = np.tan([e[0] for e in elements])
        force, moment = force + simpson(f, xs), moment + simpson(f * (xs + axial_moment * r * slopes), xs)
    return 2 * math.pi / area * force, moment / force


def simpson(f, x):
    if x[-1] <= x[0]:
        return 0.0
    return float((x[1] - x[0]) / 3 * (f[0] + f[-1] + 4 * f[1:-1:2].sum() + 2 * f[2:-1:2].sum()))


# spherical noses

def equivalent(points, radius, alpha, theta):
    """Equations 4a and 4b: the meridian at `theta` (90 deg to leeward) as a body of revolution in the wind."""
    x, y = np.array(points, float).T
    turned = y * math.cos(alpha) - (x - radius) * math.sin(alpha)
    s = math.sin(theta)
    return ((radius * (math.cos(alpha) - 1) + x + turned * math.sin(alpha)) / math.cos(alpha) - x) * s + x, (turned - y) * s + y


def surface_pressure(xs, ys, mach, match, conical=cone):
    """Pressure at the middle of every element of a body of revolution whose first points lie on a sphere, (0, 0) first."""
    stagnation = ((GAMMA + 1) / 2 * mach**2)**(GAMMA / (GAMMA - 1)) * ((GAMMA + 1) / (2 * GAMMA * mach**2 - (GAMMA - 1)))**(1 / (GAMMA - 1))
    along_surface = np.concatenate([[0.0], np.cumsum(np.hypot(np.diff(xs), np.diff(ys)))])
    out, p, m, gradient, before, expanding, embedded, constant = [], stagnation, 0.0, 0.0, math.pi / 2, False, None, 0
    for i in range(1, len(xs)):
        angle = math.atan2(ys[i] - ys[i - 1], xs[i] - xs[i - 1])
        if embedded is not None:
            out.append(embedded)
            continue
        if not expanding and (m < 1 or angle > match):
            p = 1 + (stagnation - 1) * math.sin(angle)**2
            m, before = mach_of(p, stagnation), angle
            out.append(p)
            continue
        expanding = True
        behind = turn(p, m, gradient, before, angle, ys[i - 1]) if angle <= before else compress(p, m, gradient, before, angle, ys[i - 1])
        if behind is None:  # detached: equation 3 for the rest of the flare
            embedded = p + GAMMA * p * m * m * math.sin(angle)**2
            out.append(embedded)
            continue
        p2, m2, g2 = behind
        inside, goal, length = p2 * total(m2), conical(mach, angle)[0], (xs[i] - xs[i - 1]) / math.cos(angle)
        out.append(along(p2, g2, goal, length / 2)[0])
        p, gradient, left = along(p2, g2, goal, length)
        if left == 1.0 and i < len(xs) - 1:  # constant pressure here; the listing (p. 19) then starts the next element with this gradient
            constant, gradient = constant + 1, (goal - p) / (along_surface[-1] - along_surface[i])
        m, before = mach_of(p, inside), angle
    return np.array(out), constant


def blunt_forces(points, radius, mach, alpha, area, match=None, conical=cone, meridians=MERIDIANS, sphere=SPHERE_PARTS):
    """(C_A, C_N, x of the normal force, share of elements with constant pressure) of a body with a spherical nose; `points` start where the
    sphere ends. Forebody only."""
    match = largest_wedge(mach) if match is None else match
    x1, y1 = np.array(points, float).T
    node, weight = np.polynomial.legendre.leggauss(meridians)
    joint = math.atan2(y1[0], radius - x1[0])
    grid = np.concatenate([radius - radius * np.cos(joint * np.linspace(0, 1, 10 * sphere + 1)), *(np.linspace(a, b, 9)[1:] for a, b in zip(x1[:-1], x1[1:]))])
    r = np.where(grid <= x1[0], np.sqrt(np.maximum(2 * radius * grid - grid**2, 0)), np.interp(grid, x1, y1))
    x, dx, dr2, mid = (grid[1:] + grid[:-1]) / 2, np.diff(grid), np.diff(r**2) / 2, (r[1:] + r[:-1]) / 2
    axial = normal = moment = 0.0
    flat = count = 0
    for z, w in zip(node, weight):
        theta = z * math.pi / 2
        xw, yw = equivalent(points, radius, alpha, theta)
        rr = (yw[0]**2 + xw[0]**2) / (2 * xw[0])
        psi = math.asin(min(yw[0] / rr, 1.0)) * np.arange(sphere) / sphere
        p, constant = surface_pressure(np.concatenate([rr - rr * np.cos(psi), xw]), np.concatenate([rr * np.sin(psi), yw]), mach, match, conical)
        flat, count = flat + constant, count + len(p)
        body_angle = np.concatenate([psi, [math.asin(min(yw[0] / rr, 1.0))]]) - alpha * math.sin(theta)
        centres = np.concatenate([[rr - rr * math.cos(a) if a >= 0 else 0.0 for a in (body_angle[1:] + body_angle[:-1]) / 2], (x1[1:] + x1[:-1]) / 2])
        order = np.argsort(centres, kind='stable')
        cp = np.interp(x, centres[order], (p[order] - 1) / (GAMMA / 2 * mach**2))
        for lo, hi in ((x1[i], x1[i + 1]) for i in range(len(x1) - 1) if kink(x1, y1, i)):
            inside = (x > lo) & (x < hi)
            cp[inside] = np.interp(x[inside], centres[(centres >= lo) & (centres <= hi)], (p[(centres >= lo) & (centres <= hi)] - 1) / (GAMMA / 2 * mach**2))
        share = 2 * w * math.pi / 2 / area
        axial += share * float(cp @ dr2)
        normal -= share * math.sin(theta) * float(cp @ (mid * dx))
        moment -= share * math.sin(theta) * float(cp @ (mid * dx * x + dr2 * mid))
    return axial, normal, moment, flat / count


def kink(x, y, i):
    """True for an element behind a concave corner, where the pressure jumps."""
    return i > 0 and (y[i + 1] - y[i]) / (x[i + 1] - x[i]) > (y[i] - y[i - 1]) / (x[i] - x[i - 1]) + 0.02


def blunt(points, radius, mach, area, **settings):
    """(dC_N/d(alpha) per radian, centre of pressure x) from one small angle of attack."""
    _, normal, moment, _ = blunt_forces(points, radius, mach, ALPHA_FOR_SLOPE, area, **settings)
    return normal / ALPHA_FOR_SLOPE, moment / normal
