"""Normal force and centre of pressure of slender bodies, with and without wings, at small angles of attack (C107 part 2d).

NASA TR R-474 (NTRS 19770026166), equations 2.12, 2.13, 5.3 and 5.4; crossflow curves from data/reference/c107/crossflow.json.
Everything has two ends, `low` and `high`. Low: the lower edge of the shaded band of figure 2 after the critical Reynolds number, and the
lower curve of figure 1. High (ruling 70): the subcritical curve of figure 1, a function of the crossflow Mach number alone, or its flight
curve where that is larger. Nothing in between is picked. `FIRST_VERSION` brings back the formula of the first comparison, whose high end
was the upper edge of the band and whose slope at zero angle was that of slender bodies at every Mach number.
From Mach 1.5 the slope and centre at zero angle come from the second-order shock-expansion method, which is written for a positive slope
and positive angles; a negative angle is the mirror image (C_N odd, centre even).
Lengths in any one unit, x from the nose; coefficients on `area`; angles in degrees.
"""
import contextlib
import functools
import json
import math
import os

import numpy as np

import c107_shock_expansion as shock_expansion

CURVES = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../data/reference/c107/crossflow.json')
ENDS = ('low', 'high')
STATIONS = 4000
CRITICAL_LOG_RE = math.log10(2e5)    # printed page 15
LOW_MACH, FIG_1_MACH = 0.4, 0.5      # figure 2 holds below 0.4, figure 1 alone above about 0.5
WINGED_DRAG = 1.2                    # printed page 38: constant along the part of the body that carries a wing
SLENDER_BELOW_MACH = 1.2
LONGEST_ELEMENT = 1 / 60           # of the body length, for the spherical noses
FIRST_VERSION = False
FIRST_SLOPE_ONLY = False


@functools.lru_cache(maxsize=1)
def curves():
    with open(CURVES) as f:
        table = json.load(f)['curves']
    at = lambda *names: np.array(sorted([p[:2] for n in names for p in table[n]])).T
    low_re = at('fig2 low Reynolds')
    return {'sub': low_re, 'up': np.concatenate([low_re, at('fig2 upper')], axis=1), 'down': np.concatenate([low_re, at('fig2 lower')], axis=1),
            'symbols': at('fig1 subcritical', 'fig1 symbols', 'fig1 supersonic'), 'flight': at('fig1 high Reynolds', 'fig1 transonic', 'fig1 supersonic'),
            'eta': at('fig6 common'), 'eta10': at('fig6 l/d 10'), 'eta12': at('fig6 l/d 12'), 'fig4': at('fig4 cylinder')}


def fast_drag(mach_n, log_re):
    """Figure 1 at crossflow Mach 0.5 and above: (low, high)."""
    c = curves()
    symbols = float(np.interp(mach_n, *c['symbols']))
    flight = float(np.interp(mach_n, *c['flight']))
    if log_re < CRITICAL_LOG_RE and mach_n < c['symbols'][0][-1]:
        return symbols, symbols if FIRST_VERSION else max(symbols, flight)
    return min(symbols, flight), max(symbols, flight)


def slow_drag(log_re):
    """Figure 2, crossflow Mach 0.4 and below: (low, high)."""
    c = curves()
    return float(np.interp(log_re, *c['down'])), float(np.interp(log_re, *c['up']))


def drag(mach_n, log_re):
    """(low, high) at any crossflow Mach number."""
    low, high = first_drag(mach_n, log_re)
    if FIRST_VERSION or mach_n >= FIG_1_MACH:
        return low, high
    high = float(np.interp(mach_n, *curves()['symbols']))
    return min(low, high), high


def first_drag(mach_n, log_re):
    if mach_n <= LOW_MACH:
        return slow_drag(log_re)
    if mach_n >= FIG_1_MACH:
        return fast_drag(mach_n, log_re)
    w = (mach_n - LOW_MACH) / (FIG_1_MACH - LOW_MACH)
    return tuple((1 - w) * a + w * b for a, b in zip(slow_drag(log_re), fast_drag(FIG_1_MACH, log_re)))


def eta(mach_n, fineness):
    """Figure 6; below crossflow Mach 0.6 its curves for 10 and 12 are moved to `fineness` by figure 4 in proportion."""
    c = curves()
    joint = c['eta'][0][0]
    if mach_n >= joint:
        return float(np.interp(mach_n, *c['eta']))
    at = lambda name: float(np.interp(mach_n, np.append(c[name][0], joint), np.append(c[name][1], c['eta'][1][0])))
    still = lambda f: float(np.interp(f, *c['fig4']))
    ten, twelve = at('eta10'), at('eta12')
    return ten + (twelve - ten) * (still(fineness) - still(10.0)) / (still(12.0) - still(10.0))


def body(profile, area, diameter, open_parts=(), sphere=None, shock_expansion=True):
    """Integrals of a body of revolution given by (x, radius) points. The potential term counts a section only where it is larger than
    every section ahead of it (behind a shoulder the flow has left the surface; the report's first term has no value for that).
    `open_parts`: x ranges of open lattice, without crossflow area. `sphere`: radius of a spherical nose, None for a pointed one.
    `shock_expansion`: False for shapes the second-order method is not used on (flat faces, separated or open noses)."""
    xs, rs = np.array(profile, float).T
    x = np.unique(np.concatenate([np.linspace(xs[0], xs[-1], STATIONS + 1), xs]))
    r = np.interp(x, xs, rs)
    middle, dx = (x[1:] + x[:-1]) / 2, np.diff(x)
    width = r[1:] + r[:-1]
    for a, b in open_parts:
        width = np.where((middle > a) & (middle < b), 0.0, width)
    grown = np.maximum.accumulate(math.pi * r**2)
    growth, start = np.diff(grown), grown[0]
    plan = float(np.sum(width * dx))
    widest = max(i for i, q in enumerate(rs) if q >= rs.max() * (1 - 1e-9))  # what lies behind the widest section carries nothing here either
    return {'profile': tuple((float(a), float(b)) for a, b in zip(xs[:widest + 1], rs[:widest + 1])), 'sphere': sphere, 'shock_expansion': shock_expansion, 'length': float(xs[-1] - xs[0]), 'area': area, 'diameter': diameter, 'base': float(grown[-1]), 'plan': plan,
            'x_potential': float((np.sum(growth * middle) + start * xs[0]) / grown[-1]), 'x_plan': float(np.sum(width * dx * middle) / plan)}


@functools.lru_cache(maxsize=None)
def shock_expansion_slope(profile, sphere, mach, area):
    """(slope per radian, centre x) by the second-order method; the points of a spherical nose are dropped up to where the sphere ends."""
    if sphere is None:
        return shock_expansion.pointed(profile, mach, area)
    points = [profile[0]]
    for (x0, r0), (x1, r1) in zip(profile, profile[1:]):
        parts = max(math.ceil((x1 - x0) / (LONGEST_ELEMENT * profile[-1][0])), 1)
        points += [(x0 + (x1 - x0) * i / parts, r0 + (r1 - r0) * i / parts) for i in range(1, parts + 1)]
    on_sphere = [i for i, (x, y) in enumerate(points) if abs(math.hypot(x - sphere, y) - sphere) < 1e-6 * sphere]
    return shock_expansion.blunt(points[max(on_sphere):], sphere, mach, area)


@contextlib.contextmanager
def only_first_slope():
    """The slope of slender bodies at every Mach number while the block runs."""
    global FIRST_SLOPE_ONLY
    FIRST_SLOPE_ONLY = True
    try:
        yield
    finally:
        FIRST_SLOPE_ONLY = False


def at_zero(shape, mach):
    """(slope per radian, centre x) at zero angle."""
    if FIRST_VERSION or FIRST_SLOPE_ONLY or mach < shock_expansion.LOWEST_MACH or not shape['shock_expansion']:
        return 2 * shape['base'] / shape['area'], shape['x_potential']
    return shock_expansion_slope(shape['profile'], shape['sphere'], mach, shape['area'])


def body_loads(shape, mach, alpha, reynolds):
    """{end: (C_N, x of its centre)}; the centre at zero angle is that of the potential term."""
    a = math.radians(alpha)
    slope, x_zero = at_zero(shape, mach)
    potential = slope / 2 * math.sin(2 * a) * math.cos(a / 2)
    mach_n, re_n = mach * abs(math.sin(a)), max(reynolds * abs(math.sin(a)), 1.0)
    factor = eta(mach_n, shape['length'] / shape['diameter']) * shape['plan'] / shape['area'] * math.sin(a) * abs(math.sin(a))
    out = {}
    for end, c in zip(ENDS, drag(mach_n, math.log10(re_n))):
        cross = factor * c
        total = potential + cross
        centre = (potential * x_zero + cross * shape['x_plan']) / total if total else x_zero
        out[end] = (total, centre)
    return out


def wing_slope(aspect, mach, sweep_deg=0.0):
    """Per radian on the exposed area of both panels: slender wing, or the flat plate in supersonic flow if smaller."""
    slender = math.pi * aspect / 2
    return slender if mach < SLENDER_BELOW_MACH else min(slender, 4 / math.sqrt(mach**2 - 1))


def lifting_line_slope(aspect, mach, sweep_deg=0.0):
    """Subsonic slope for any aspect ratio (Lowry and Polhamus, NACA TN 3911, NTRS 19930084818,
    appendix, eq. A2 with the sweep of the half-chord line and the Mach correction that follows it, section slope 2 pi); it tends to pi A / 2
    for small A. Ruling 64: this one decides; the first rule, pi A / 2, is only listed."""
    beta2 = max(1 - mach**2, 0.0)
    if mach >= SLENDER_BELOW_MACH:
        return wing_slope(aspect, mach)
    return 2 * math.pi * aspect / (2 + math.sqrt(aspect**2 * (beta2 + math.tan(math.radians(sweep_deg))**2) + 4))


def many_fins(radius, tip, count):
    """Slender-body lift of `count` equal fins round a circle divided by that of 4 (conformal map z^(count/2))."""
    def mass(n):
        c = ((tip**(n / 2) + radius**n / tip**(n / 2)) / 2)**(2 / n)
        return 2 * c**2 - 2 * radius**2
    return mass(count) / mass(4)


def wing_increment(shape, wing, mach, alpha, reynolds, slope=wing_slope):
    """{end: added C_N} of two panels: `radius`, `span` of one panel, `panels` exposed area of both, `chord` at the root. Trailing edge unswept."""
    a = math.radians(alpha)
    aspect = (2 * wing['span'])**2 / wing['panels']
    interference = (1 + wing['radius'] / (wing['radius'] + wing['span']))**2
    lift = interference * slope(aspect, mach, math.degrees(math.atan2(wing['chord'] - (wing['panels'] / wing['span'] - wing['chord']), 2 * wing['span']))) * wing['panels'] / shape['area'] * math.sin(2 * a) / 2 * wing.get('factor', 1.0)
    mach_n, re_n = mach * abs(math.sin(a)), max(reynolds * abs(math.sin(a)), 1.0)
    covered = 2 * wing['radius'] * wing['chord']
    square = eta(mach_n, shape['length'] / shape['diameter']) * math.sin(a) * abs(math.sin(a)) / shape['area']
    return {end: lift + square * (WINGED_DRAG * (covered + wing['panels']) - c * covered) for end, c in zip(ENDS, drag(mach_n, math.log10(re_n)))}
