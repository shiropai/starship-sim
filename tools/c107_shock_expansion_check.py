"""Correctness of tools/c107_cone_flow.py and tools/c107_shock_expansion.py against printed THEORY values only (no measurement):
docs/findings/C107_2d_second_method.md, section 1.6. The tolerances were written before the first run.

  python3 tools/c107_shock_expansion_check.py
"""
import contextlib
import json
import math
import os
import sys

import numpy as np

import c107_shock_expansion as se
from c107_ascent_shapes import blunt_ogive, ogive, on_cylinder
from c107_cone_flow import cone

THEORY = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../data/reference/c107/ascent/theory.json')
CIRCLE = math.pi / 4
CONE_PRESSURE, CONE_SLOPE = 0.001, 0.005
CONE_TABLE, OGIVE_TABLE = (0.04, 0.06), (0.06, 0.08)   # slope per radian, centre in diameters
SAMPLE, REFINED, REFINED_CENTRE = 0.01, 0.01, 0.02
TWO_STEP = 0.04                                         # listed only
LONGEST_ELEMENT = 1 / 60                                # of the body length, for the spherical noses
NAMED = ('ogive 3', 5.05)

failed = []
AHEAD = {}   # radius at the start of an element: radius at its end


def report(name, value, limit):
    good = value <= limit
    print(f"{'ok ' if good else 'BAD'} {name}: {value:.4g} (limit {limit:g})")
    if not good:
        failed.append(name)


def profile(kind, fineness, after, n=400):
    nose = [(0.0, 0.0), (fineness, 0.5)] if kind == 'cone' else ogive(fineness, n=n)
    return nose + ([(fineness + after, 0.5)] if after else [])


def cones(rows):
    worst = [0.0, 0.0, 0.0]
    for mach, angle, p, slope, *own in rows:
        a, m, c = cone(mach, math.radians(angle))
        worst = [max(worst[0], abs(a / p - 1)), max(worst[1], abs(c / slope - 1)), max(worst[2], abs(m / own[0] - 1) if own else 0.0)]
    report('cone pressure, SP-3004', worst[0], CONE_PRESSURE)
    report('cone surface Mach number, SP-3004', worst[2], CONE_PRESSURE)
    report('cone slope, SP-3007', worst[1], CONE_SLOPE)


def bodies(table):
    for shape, slopes in table['slope'].items():
        kind, fineness = shape.split()
        limits = CONE_TABLE if kind == 'cone' else OGIVE_TABLE
        for i, mach in enumerate(table['mach']):
            got = np.array([se.pointed(profile(kind, float(fineness), a), mach, CIRCLE, axial_moment=False) for a in table['afterbody_diameters']])
            off = got - np.array([slopes[i], table['centre'][shape][i]]).T
            print(f"    {shape} Mach {mach}: slope {np.round(off[:, 0], 3).tolist()} centre {np.round(off[:, 1], 3).tolist()}")
            report(f'{shape} Mach {mach} slope', float(np.abs(off[:, 0]).max()), limits[0])
            named = (shape, mach) == NAMED
            report(f'{shape} Mach {mach} centre' + (' without the five named cells' if named else ''), float(np.abs(off[:1 if named else None, 1]).max()), limits[1])


def printed_cone(rows, machs, angles):
    """Cone pressures interpolated in both directions from the exact cones at the angles and Mach numbers of the sample's own table."""
    values = np.array([[cone(m, math.radians(a))[0] if a else 1.0 for a in angles] for m in machs])

    def look(mach, angle):
        if angle <= 0:
            return 1.0, mach, 2.0
        at = [float(np.interp(math.degrees(angle), angles, row)) for row in values]
        return float(np.interp(mach, machs, at)), None, None
    return look


def sample(t):
    points = list(zip(t['x'], t['y']))
    look = printed_cone(None, (2.0, 2.5), np.arange(0, 30.1, 2.5))
    match, last = math.radians(t['match_deg']), len(t['x']) - 1
    for name, conical in (('exact cones', cone), ("the sample's cone table", look)):
        ahead = flare = 0.0
        for meridian, printed in t['pressure_at_4_deg'].items():
            if meridian == '_order':
                continue
            xs, ys = body_in_wind(points, t['radius'], math.radians(4), math.radians(float(meridian)))
            p, _ = se.surface_pressure(xs, ys, t['mach'], match, conical)
            off = np.abs(p[-last:] / np.array(printed) - 1)
            ahead, flare = max(ahead, off[:-4].max()), max(flare, off[-4:].max())
        report(f'sample pressures ahead of the flare, {name}', ahead, SAMPLE)
        report(f'sample pressures on the flare, {name}', flare, SAMPLE)
    report("sample pressures with the listing's own compression corner", as_listed(t, points, look, match), SAMPLE)
    for alpha, f in t['forces'].items():
        axial, normal, moment, _ = se.blunt_forces(points, t['radius'], t['mach'], math.radians(float(alpha)), t['area'], match=match, conical=look)
        print(f"    own integration, {alpha} deg: CA {axial / f['CA'] - 1:+.4f} CN {normal / f['CN'] - 1:+.4f}")
        cn, cm = coarse(points, t, math.radians(float(alpha)), match, look)
        report(f"sample CN, {alpha} deg, integrated as in the report", abs(cn / f['CN'] - 1), SAMPLE)
        report(f"sample Cm, {alpha} deg, integrated as in the report", abs(cm / f['Cm'] - 1), SAMPLE)
        with printed_corner():
            cn, cm = coarse(points, t, math.radians(float(alpha)), match, look)
        report(f"sample CN, {alpha} deg, printed corner and the report's integration", abs(cn / f['CN'] - 1), SAMPLE)
        report(f"sample Cm, {alpha} deg, printed corner and the report's integration", abs(cm / f['Cm'] - 1), SAMPLE)


def body_in_wind(points, radius, alpha, theta):
    xw, yw = se.equivalent(points, radius, alpha, theta)
    rr = (xw[0]**2 + yw[0]**2) / (2 * xw[0])
    psi = math.asin(yw[0] / rr) * np.arange(se.SPHERE_PARTS) / se.SPHERE_PARTS
    xs, ys = np.concatenate([rr - rr * np.cos(psi), xw]), np.concatenate([rr * np.sin(psi), yw])
    AHEAD.update({round(float(a), 12): float(b) for a, b in zip(ys, ys[1:])})
    return xs, ys


def listed_corner(p, m, gradient, before, after, radius_ahead, radius_here):
    """The compression corner exactly as printed in the listing (p. 17 to 19), with its three slips: the shock angle, already measured from the
    flow ahead, has the slope ahead subtracted again; the Mach angle is SIN(1/M); the radius is YC(I)-1. instead of YC(I-1)."""
    turning, m2_ = after - before, m * m
    cubic = [1, -(m2_ + 2) / m2_ - 1.4 * math.sin(turning)**2, (2 * m2_ + 1) / m2_**2 + (1.44 + 0.4 / m2_) * math.sin(turning)**2, -math.cos(turning)**2 / m2_**2]
    square = sorted(np.roots(cubic).real)[1]
    wave, n2 = math.asin(math.sqrt(square)), m2_ * square
    m_behind = math.sqrt((36 * m2_ * n2 - 5 * (n2 - 1) * (7 * n2 + 5)) / ((7 * n2 - 1) * (n2 + 5)))
    p_behind = (7 * n2 - 1) / 6 * p
    ahead, behind, mach_angle, t = wave - before, wave - after, math.sin(1 / m_behind), math.tan(turning)
    s, c = math.sin(ahead), math.cos(ahead)
    f = 4 / 2.4 * (1 + 0.2 * m2_) * s * ((2.4 * t * c - s) * m2_ * s * s + s) / (1 + (1 - 2 * s * s + 2 * t * s * c) * m2_ * s * s)
    b1, b2 = se.b_factor(p, m), se.b_factor(p_behind, m_behind)
    right = 2 * b2 / (radius_here - 1) * (s * math.sin(before) / math.sin(behind) - math.sin(after))
    right += gradient * (b2 * s / (b1 * math.sin(behind)) + (p_behind / p - f) * c * math.tan(mach_angle) / math.sin(behind))
    return p_behind, m_behind, right / (1 + math.tan(mach_angle) / math.tan(behind))


@contextlib.contextmanager
def printed_corner():
    """Every compression corner as printed while the block runs; the radius behind the element comes from `body_in_wind`."""
    own = se.compress
    se.compress = lambda p, m, g, before, after, radius: listed_corner(p, m, g, before, after, radius, AHEAD[round(float(radius), 12)])
    try:
        yield
    finally:
        se.compress = own


def as_listed(t, points, look, match):
    """Largest pressure difference from the printed sample when only the compression corner is the printed one."""
    last, worst = len(points) - 1, 0.0
    with printed_corner():
        for meridian, printed in t['pressure_at_4_deg'].items():
            if meridian == '_order':
                continue
            xs, ys = body_in_wind(points, t['radius'], math.radians(4), math.radians(float(meridian)))
            p, _ = se.surface_pressure(xs, ys, t['mach'], match, look)
            worst = max(worst, float(np.abs(p[-last:] / np.array(printed) - 1).max()))
    return worst


def coarse(points, t, alpha, match, look):
    """The report's integration: five meridians, 50 stations, linear in between, no moment of the axial pressure."""
    x1, y1 = np.array(points).T
    stations = np.linspace(0, x1[-1], 50)
    r = np.where(stations < x1[0], np.sqrt(np.maximum(2 * t['radius'] * stations - stations**2, 0)), np.interp(stations, x1, y1))
    angles = np.radians([0.0, 22.5, 45.0, 67.5, 90.0])

    def cp(theta):
        xs, ys = body_in_wind(points, t['radius'], alpha, theta)
        p, _ = se.surface_pressure(xs, ys, t['mach'], match, look)
        rr = (xs[se.SPHERE_PARTS]**2 + ys[se.SPHERE_PARTS]**2) / (2 * xs[se.SPHERE_PARTS])
        edge = math.asin(ys[se.SPHERE_PARTS] / rr) * np.arange(se.SPHERE_PARTS + 1) / se.SPHERE_PARTS - alpha * math.sin(theta)
        node = np.concatenate([np.sign(edge) * (rr - rr * np.cos(edge)), x1[1:]])
        return np.interp(stations, (node[1:] + node[:-1]) / 2, (p - 1) / (0.7 * t['mach']**2))
    difference = np.array([cp(-a) - cp(a) for a in angles])
    fine = np.linspace(0, math.pi / 2, 721)
    across = np.array([np.trapezoid(np.interp(fine, angles, difference[:, i]) * np.sin(fine), fine) for i in range(50)]) * r
    return 2 / t['area'] * np.trapezoid(across, stations), -2 / t['area'] / t['length'] * np.trapezoid(across * stations, stations)


def spherical(profile, sphere, mach, area):
    """(slope, centre) of a spherical nose by the method of TN D-4865. NOT USED FOR ANY COEFFICIENT (ruling 73): it breaks down on long cylinders."""
    points = [profile[0]]
    for (x0, r0), (x1, r1) in zip(profile, profile[1:]):
        parts = max(math.ceil((x1 - x0) / (LONGEST_ELEMENT * profile[-1][0])), 1)
        points += [(x0 + (x1 - x0) * i / parts, r0 + (r1 - r0) * i / parts) for i in range(1, parts + 1)]
    on_sphere = [i for i, (x, y) in enumerate(points) if abs(math.hypot(x - sphere, y) - sphere) < 1e-6 * sphere]
    return se.blunt(points[max(on_sphere):], sphere, mach, area)


def small_angles():
    """Slope of a spherical nose from 1 deg against 0.5 and 2 deg. Only listed; test shapes, not Starship."""
    for name, tip, mach in (('hemisphere + 10 d', 0.5, 1.5), ('hemisphere + 10 d', 0.5, 3.0), ('ogive 3, tip radius .1 d, + 7 d', 0.1, 1.5), ('ogive 3, tip radius .1 d, + 7 d', 0.1, 3.0)):
        nose = blunt_ogive(0.5 if tip == 0.5 else 3.0, tip)
        x, r = nose[-1]
        shape = on_cylinder(nose, 10.0 if tip == 0.5 else 7.0, pointed=False)
        found = {}
        for degrees in (0.5, 1.0, 2.0):
            se.ALPHA_FOR_SLOPE = math.radians(degrees)
            found[degrees] = spherical(shape['profile'], tip, mach, CIRCLE)
        se.ALPHA_FOR_SLOPE = math.radians(1.0)
        slope, x = found[1.0]
        print(f"    {name}, Mach {mach}: slope {slope:.4f}; 0.5 deg {found[0.5][0] / slope - 1:+.4f}, 2 deg {found[2.0][0] / slope - 1:+.4f}; centre {x:.3f} d, {found[0.5][1] - x:+.4f}, {found[2.0][1] - x:+.4f}")


def vanishing_tip():
    """The same ogive of fineness 3 with 7 d of cylinder by both methods as the tip radius goes to zero. Only listed (section 1.6)."""
    for mach in (1.5, 3.0):
        slope, x = se.pointed(profile('ogive', 3.0, 7.0), mach, CIRCLE)
        line = [f'pointed {slope:.3f} at {x:.2f} d']
        for tip in (0.1, 0.03, 0.01):
            blunt = spherical(on_cylinder(blunt_ogive(3.0, tip), 7.0)['profile'], tip, mach, CIRCLE)
            line.append(f'tip {tip} d {blunt[0]:.3f} at {blunt[1]:.2f} d')
        print(f"    Mach {mach}: {'; '.join(line)}")


def limits():
    for degrees in (5, 10, 30):
        length = 0.5 / math.tan(math.radians(degrees))
        mach = 3.0
        centre = se.pointed([(0.0, 0.0), (length, 0.5)], mach, CIRCLE)[1] / length
        report(f'cone of {degrees} deg alone: centre at 2/3 (1 + tan^2) of the length', abs(centre / (2 / 3 * (1 + math.tan(math.radians(degrees))**2)) - 1), 1e-3)
    ogive_centre = [se.pointed(profile('ogive', 3.0, 0.0), 3.0, CIRCLE, axial_moment=on)[1] for on in (False, True)]
    print(f'    ogive 3, Mach 3: centre {ogive_centre[0]:.3f} d without and {ogive_centre[1]:.3f} d with the axial pressure')
    own = max(abs(se.pointed(profile('cone', f, 0), m, CIRCLE)[0] / cone(m, math.atan(0.5 / f))[2] - 1) for f in (3.0, 5.0) for m in (1.5, 3.0))
    report('cone alone equals the cone solution', own, 0.005)
    report('very slender ogive and cylinder tend to 2', abs(se.pointed(profile('ogive', 60.0, 60.0), 1.5, CIRCLE)[0] / 2 - 1), 0.01)
    base, parts, stations = [], se.CYLINDER_PARTS, se.NOSE_STATIONS
    cases = [('ogive', 3.0, 7.0, 1.5), ('ogive', 5.0, 5.0, 2.01), ('ogive', 3.0, 10.0, 5.0), ('cone', 3.0, 8.0, 2.86)]
    base = [se.pointed(profile(k, f, a), m, CIRCLE) for k, f, a, m in cases]
    se.NOSE_STATIONS, se.CYLINDER_PARTS = 2 * stations, 2 * parts
    fine = [se.pointed(profile(k, f, a, 800), m, CIRCLE) for k, f, a, m in cases]
    se.NOSE_STATIONS, se.CYLINDER_PARTS = stations, parts
    report('twice the elements, slope', max(abs(b[0] / a[0] - 1) for a, b in zip(base, fine)), REFINED)
    report('twice the elements, centre', max(abs(b[1] - a[1]) for a, b in zip(base, fine)), REFINED_CENTRE)
    try:
        se.pointed(profile('cone', 0.8, 5.0), 1.5, CIRCLE)
        report('a cone of 32 deg at Mach 1.5 is refused', 1, 0)
    except ValueError:
        report('a cone of 32 deg at Mach 1.5 is refused', 0, 0)


if __name__ == '__main__':
    with open(THEORY) as f:
        theory = json.load(f)
    cones(theory['sims']['rows'])
    limits()
    small_angles()
    vanishing_tip()
    sample(theory['tn_d_4865'])
    bodies(theory['tr1328'])
    print(f'{len(failed)} outside the limits')
    sys.exit(1 if failed else 0)
