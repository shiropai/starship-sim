"""Normal force of a flat plate, both ends, from measured plates (C107 part 2b, ruling 65; data/reference/c107/plates.json).

`plate(aspect, mach, angle)` gives (least, most) on the area of the plate for a stream at `angle` to its plane. Every choice the data
leave open widens the pair (below the lowest aspect ratio measured, ruling 76, the low end also shrinks as it does at low speed): the two aspect ratios and the two Mach numbers around the wanted ones, the attached and the separated
state, the two supports of the transonic tests, and the angles above those measured at supersonic speed.
"""
import functools
import json
import math
import os

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
GAMMA = 1.4
LOW_SPEED_MACH = 0.5  # the low-speed plates are used up to here
WIDEST_FINITE = 2.0  # aspect ratio: wider plates also get the plate of infinite span as an end
WIDEST_GAP = 12.0     # deg: over a wider gap between two readings a plate says nothing
ENDS = ('low', 'high')


@functools.lru_cache(maxsize=1)
def data():
    with open(os.path.join(ROOT, 'data/reference/c107/plates.json')) as f:
        return json.load(f)


def mean(points):
    return [(p[0], (p[1] + p[2]) / 2) for p in points]


def interpolate(points, x):
    for (a, p), (b, q) in zip(points, points[1:]):
        if a <= x <= b:
            return p + (q - p) * (x - a) / (b - a)
    raise ValueError(f'{x} is outside {points[0][0]} to {points[-1][0]}')


def covers(points, angle):
    return points[0][0] <= angle <= points[-1][0]


def reaching(points, angle):
    """The point list with zero force at zero angle put before it, and held level over the last degree to 90."""
    points = [(0.0, 0.0)] + points if points[0][0] < 12.0 else points
    return points + [(90.0, points[-1][1])] if 89.0 < points[-1][0] < 90.0 else points


def around(values, wanted):
    """The entries of {number: item} at the two numbers around the wanted one; beyond the last number that one alone."""
    keys = sorted(values)
    below, above = [k for k in keys if k <= wanted], [k for k in keys if k >= wanted]
    return [values[k] for k in dict.fromkeys(below[-1:] + above[:1])]


def outer(pairs):
    pairs = list(pairs)
    return min(p[0] for p in pairs), max(p[1] for p in pairs)


def infinite_span(angle):
    """The plate of TN 3221 less the excess by the tunnel walls the report states (in between: straight lines, inferred)."""
    d = data()['infinite_span']
    return interpolate([(0.0, 0.0)] + mean(d['points']), angle) * (1 - interpolate(d['wall_excess'], angle))


def low_speed(aspect, angle):
    """Both states of the plates of TM 798 around this aspect ratio, among those measured at this angle."""
    found = {}
    for c in data()['low_speed']['curves']:
        points = reaching(mean(c['points']), angle)
        if covers(points, angle):
            found.setdefault(c['aspect'], []).append(interpolate(points, angle))
    pairs = [(min(v), max(v)) for v in around(found, aspect)]
    return outer(pairs + [(infinite_span(angle),) * 2] * (aspect > WIDEST_FINITE))


def transonic(curve, angle):
    """One plate of TN D-1947. Low end: below the change of support the force is reduced by the step found there, in proportion to the
    angle (inferred). High end: above it, the line from the last reading with the other support to the reading near 71 deg."""
    base, top = reaching(mean(curve['base']), angle), reaching(mean(curve['top']), angle)
    if angle >= top[0][0]:
        value = interpolate(top, min(angle, top[-1][0]))
        far = next(p for p in top if p[0] > 70.0)
        bridge = interpolate([base[-1], far], angle) if angle <= far[0] else value
        return value, max(value, bridge)
    step = min(1.0, top[0][1] / base[-1][1])
    if angle > base[-1][0]:
        value = interpolate([base[-1], top[0]], angle)
        return min(value, base[-1][1] * step), max(value, base[-1][1])
    value = interpolate(base, angle)
    return value * (1 - (1 - step) * angle / base[-1][0]), value


def measured(curve, angle):
    """False inside a wide gap of a transonic plate (the circle has no readings between 11 or 26 deg and 51 deg)."""
    angles = [0.0] + [p[0] for s in ('base', 'top') for p in curve[s]] + [90.0]
    return all(b - a <= WIDEST_GAP or not a < angle < b for a, b in zip(angles, angles[1:]))


def pressure_bound(mach):
    """No plate can have more than the stagnation pressure behind a normal shock in front and a vacuum behind."""
    g, m = GAMMA, mach**2
    pitot = ((g + 1)**2 * m / (4 * g * m - 2 * (g - 1)))**(g / (g - 1)) * (1 - g + 2 * g * m) / (g + 1)
    return 2 * pitot / (g * m)


def supersonic(curve, angle):
    """One wing of TP 1889. Above its last angle: held level, and growing as the square of the sine up to the bound by pressure."""
    points = reaching(mean(curve['points']), angle)
    if covers(points, angle):
        value = interpolate(points, angle)
        return value, value
    last, value = points[-1]
    return value, min(value * (math.sin(math.radians(angle)) / math.sin(math.radians(last)))**2, pressure_bound(curve['mach']))


def narrower(aspect, lowest, angle):
    """Low end at low speed of this aspect ratio / that of the lowest one measured at this Mach number, at most 1 (analog)."""
    if aspect >= lowest or angle <= 0.0:
        return 1.0
    return min(1.0, low_speed(aspect, angle)[0] / low_speed(lowest, angle)[0])


def station(mach, aspect, angle):
    """(least, most) at one of the Mach numbers of the measurements."""
    if mach == LOW_SPEED_MACH:
        return low_speed(aspect, angle)
    group, ends = ('transonic', transonic) if mach < 1.5 else ('supersonic', supersonic)
    at_mach = [c for c in data()[group]['curves'] if abs(c['mach'] - mach) < 0.02]
    curves = {c['aspect']: c for c in at_mach if group == 'supersonic' or measured(c, angle)}
    low, high = outer(ends(c, angle) for c in around(curves, aspect))
    low *= narrower(aspect, min(c['aspect'] for c in at_mach), angle)   # the lowest at this Mach number, also where it has a gap at this angle
    if group == 'transonic' and aspect > WIDEST_FINITE and angle > 0.0:
        # no wide plate was measured here: the gain by infinite span at low speed is carried over (analog)
        high *= max(1.0, infinite_span(angle) / low_speed(WIDEST_FINITE, angle)[0])
        high = min(high, pressure_bound(mach)) if mach > 1.0 else high
    return low, high


STATIONS = (LOW_SPEED_MACH, 0.80, 1.01, 1.18, 1.60, 2.16, 2.86, 3.50, 4.60)


@functools.lru_cache(maxsize=None)
def plate(aspect, mach, angle):
    if not 0.0 <= angle <= 90.0:
        raise ValueError('the angle between stream and plate runs from 0 to 90 deg')
    machs = around({m: m for m in STATIONS}, mach)
    low, high = outer(station(m, aspect, angle) for m in machs)
    return low, min(high, pressure_bound(mach)) if mach > 1.0 else high


def forward_shift(angle):
    """Largest measured distance of the centre of pressure ahead of the centroid, in mean chords."""
    points = [tuple(p) for p in data()['centre_of_pressure']['points']]
    return interpolate(points, min(max(angle, points[0][0]), 90.0))
