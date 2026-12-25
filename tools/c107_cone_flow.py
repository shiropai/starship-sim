"""Supersonic flow round a circular cone at zero angle of attack (Taylor and Maccoll) and its first-order change with angle of attack
(Stone), for C107 part 2d, second method (docs/findings/C107_2d_second_method.md, section 1).

Conical similarity in body axes: u = u0 + a u1 cos(phi), v = v0 + a v1 cos(phi), w = a w1 sin(phi), entropy s0 + a R sigma cos(phi),
with phi = 0 to windward. Velocities are divided by the limiting velocity. Air as an ideal gas. Angles in radians.
"""
import functools
import math

import numpy as np

GAMMA = 1.4
RAYS, STEPS, DEPTH = 400, 600, 12.0     # shock angles; steps from shock to surface; the last point is exp(-DEPTH) of the layer above it
FIRST, POWER = 0.10, 6                  # shock angles crowd towards the Mach angle, where the cone angle goes to zero
CROWD = 3
STEEPEST = math.radians(80.0)


def sound2(u, v):
    return (GAMMA - 1) / 2 * (1 - u * u - v * v)


def base_slope(theta, u, v):
    """dv/dtheta of the undisturbed cone; du/dtheta is v."""
    a2 = sound2(u, v)
    return (u * v * v - a2 * (2 * u + v / np.tan(theta))) / (a2 - v * v)


def slopes(theta, y):
    """d/dtheta of (u0, v0, u1, v1, w1, sigma)."""
    u, v, u1, v1, w1, sigma = y
    a2, dv, sine, cot = sound2(u, v), base_slope(theta, u, v), np.sin(theta), 1 / np.tan(theta)
    drho = -(u * v + v * dv) / a2
    da2 = -(GAMMA - 1) * (u * v + v * dv)
    work = u * u1 + v * v1
    rest = 2 * u1 + cot * v1 + v1 * drho + w1 / sine + v * (-(v * u1 + u * v1 + dv * v1) / a2 + work * da2 / a2**2)
    dv1 = -rest / (1 - v * v / a2)
    dw1 = ((-work - a2 * sigma / GAMMA) / sine - u * w1 - v * w1 * cot) / v
    return np.array([v, dv, v1, dv1, dw1, np.zeros_like(u)])


def march(beta, surface, y, right):
    """Runge-Kutta from the shock towards the surface; returns the state a fraction exp(-DEPTH) of the layer above it."""
    h = 1 / STEPS
    gap = beta - surface

    def at(t, q):  # small steps next to the shock, where the flow normal to a weak shock is almost sonic
        near = gap * math.exp(-DEPTH * t**CROWD)
        return -near * DEPTH * CROWD * t**(CROWD - 1) * right(surface + near, q)
    for i in range(STEPS):
        s = i * h
        a = at(s, y)
        b = at(s + h / 2, y + h / 2 * a)
        c = at(s + h / 2, y + h / 2 * b)
        y = y + h / 6 * (a + 2 * b + 2 * c + at(s + h, y + h * c))
    return y


def behind_shock(mach, beta):
    """Limiting-velocity components behind a conical shock and the pressure ratio across it."""
    speed = 1 / np.sqrt(1 + 2 / ((GAMMA - 1) * mach**2))
    normal = speed * np.sin(beta)
    a2 = sound2(speed, 0.0)
    k = (GAMMA - 1) / (GAMMA + 1)
    after = k * normal + 2 * a2 / ((GAMMA + 1) * normal)
    slope = k - 2 * a2 / ((GAMMA + 1) * normal**2)
    m2 = (mach * np.sin(beta))**2
    pressure = 1 + 2 * GAMMA / (GAMMA + 1) * (m2 - 1)
    density = normal / after
    # d(s/R)/d(normal velocity): s/R = ln(p / rho^gamma) / (gamma - 1)
    dp = 4 * GAMMA / (GAMMA + 1) * m2 / normal
    entropy = (dp / pressure - GAMMA * (1 / normal - slope / after)) / (GAMMA - 1)
    return speed, normal, after, slope, entropy, pressure, density


def solve(mach):
    """Arrays over the shock angle: cone angle, surface pressure / free-stream pressure, surface Mach number, dC_N/d(alpha) of the cone."""
    lowest = math.asin(1 / mach)
    beta = lowest + (STEEPEST - lowest) * np.linspace(FIRST, 1.0, RAYS)**POWER
    speed, normal, after, slope, entropy, pressure, density = behind_shock(mach, beta)
    u, v = speed * np.cos(beta), -after
    basic = lambda t, q: np.array([q[1], base_slope(t, q[0], q[1])])
    surface = beta * 0.6
    for _ in range(40):
        end = march(beta, surface, np.array([u, v]), basic)
        low = surface + (beta - surface) * math.exp(-DEPTH)
        new = np.clip(low + end[1] / (2 * end[0]), 1e-4, beta - 1e-7)
        if np.max(np.abs(new - surface)) < 1e-12:
            break
        surface = new
    dv = base_slope(beta, u, v)

    def first_order(own, tilt):
        """Shock conditions for a unit angle of attack (own) and shock tilt; both terms are linear."""
        n = own + tilt
        return np.array([u, v, -speed * np.sin(beta) * n - tilt * v, -slope * speed * np.cos(beta) * n - tilt * dv,
                         own * speed + tilt / np.sin(beta) * (v + normal), entropy * speed * np.cos(beta) * n])
    a = march(beta, surface, first_order(1.0, 0.0), slopes)
    b = march(beta, surface, first_order(0.0, 1.0), slopes)
    tilt = -a[3] / b[3]
    u1, v1, sigma = (a[i] + tilt * b[i] for i in (2, 3, 5))
    us, vs = a[0], a[1]
    a2 = sound2(us, vs)
    ahead = sound2(speed * np.cos(beta), after)
    p = pressure * (a2 / ahead)**(GAMMA / (GAMMA - 1))
    change = GAMMA * (-(us * u1 + vs * v1) / a2 - sigma / GAMMA) * p
    force = change / (GAMMA * mach**2 / 2) / (2 * np.tan(surface))
    return surface, p, np.sqrt((us**2 + vs**2) / a2), force


@functools.lru_cache(maxsize=None)
def table(mach):
    """Weak-shock branch of `solve`: cone angles in increasing order. A ray whose surface search failed is left out."""
    with np.errstate(invalid='ignore'):
        surface, p, m, force = solve(mach)
    usable = np.isfinite(p) & np.isfinite(force) & (surface > 1e-3)
    surface, p, m, force = (q[usable] for q in (surface, p, m, force))
    top = int(np.argmax(surface)) + 1
    rising = surface[:top] >= np.maximum.accumulate(surface[:top])
    return tuple(q[:top][rising] for q in (surface, p, m, force))


def cone(mach, angle):
    """(p / p_inf, surface Mach number, dC_N/d(alpha)) of a cone; free-stream pressure for an angle of zero or less. Above the largest
    angle with an attached shock there is no value."""
    if angle <= 0:
        return 1.0, mach, 2.0
    surface, p, m, force = table(mach)
    if angle > surface[-1]:
        raise ValueError(f'no attached shock on a cone of {math.degrees(angle):.2f} deg at Mach {mach}')
    if angle < surface[0]:  # slender limit: C_p / angle^2 is linear in the logarithm of the angle
        g = (p[:2] - 1) / surface[:2]**2
        rate = (g[1] - g[0]) / math.log(surface[1] / surface[0])
        share = angle / surface[0]
        return 1 + angle**2 * (g[0] + rate * math.log(share)), mach + share * (m[0] - mach), 2.0 + share * (force[0] - 2.0)
    return tuple(float(np.interp(angle, surface, q)) for q in (p, m, force))


def supersonic(mach, angle):
    """True if the whole surface flow of the cone is supersonic, as both reports require."""
    if angle <= 0:
        return True
    return angle <= table(mach)[0][-1] and cone(mach, angle)[1] > 1.0
