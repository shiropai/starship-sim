"""Added mass of a circle with two thin plates (C107 part 2d, rulings 58 and 60): the flaps of the Ship during ascent.

Slender-body theory: the force slope of a body that ends in this section is 2 m / (rho S) per radian. The flow is potential and
attached; the vortices of a separated flap edge are left out. Axes: y to the right, z towards the leeward side.
Vortices on the plates, with their images in the circle, keep the flow from passing through the plates. The line measured in
ruling 54 is where the flap meets its fairing, so the space between that line and the body is solid (ruling 62).
Flap angle (ruling 54): 0 deg along the tangent at the hinge towards the leeward side, 90 deg along the radius, outwards.
"""
import math

import numpy as np

DETACHED_MIN = 1e-9  # [m] a smaller stand-off counts as a flap joined to the body


def floating_nodes(root, direction, span, n):
    """Vortex points and points of no flow of a plate that floats in the flow; the spacing follows the edge singularities."""
    at = lambda k: span * (1 - np.cos(k * math.pi / n)) / 2
    return root + direction * at(np.arange(n) + 0.5), root + direction * at(np.arange(1.0, n))


def joined_nodes(root, outward, stand_off, direction, span, n):
    """Vortex points and points on a line from the body surface: the fairing along the radius, then the flap turned by its angle."""
    k, half = np.arange(1.0, n + 1), np.arange(n) + 0.5
    if stand_off < DETACHED_MIN:
        at = lambda m: root + direction * span * np.sin(m * math.pi / (2 * n))
        return at(half), at(k)
    fairing = lambda m: root - outward * stand_off * (1 - np.sin(m * math.pi / (2 * n)))
    flap = lambda m: root + direction * span * (1 - np.cos(m * math.pi / n)) / 2
    return np.concatenate([fairing(half), flap(half)]), np.concatenate([fairing(k), flap(k)])


def flap_line(radius, phi_deg, stand_off, angle_deg):
    """Hinge point and unit direction of the right-hand flap as complex numbers y + i z."""
    phi, angle = math.radians(phi_deg), math.radians(angle_deg)
    outward = complex(math.sin(phi), math.cos(phi))
    leeward_tangent = complex(-math.cos(phi), math.sin(phi))
    return (radius + stand_off) * outward, math.cos(angle) * leeward_tangent + math.sin(angle) * outward


def _mass(strength, points, images, stream, circle):
    """Added mass / rho from the far field: a circle has the doublet -stream a^2 in the conjugate velocity."""
    doublet = np.sum(strength * (points - images)) / (2j * math.pi)
    return circle + 2 * math.pi * float(np.real(-doublet / stream))


def _both(solution, circle):
    points, images, strengths = solution
    return tuple(_mass(strengths(stream), points, images, stream, circle) for stream in (1j, 1 + 0j))


def _floating(radius, sides, span, n):
    """Strengths of the vortices of two floating plates: no flow through them, no net circulation round either."""
    nodes = [floating_nodes(root, direction, span, n) for root, direction in sides]
    points, checks = (np.concatenate([p[i] for p in nodes]) for i in (0, 1))
    images = radius**2 / np.conj(points)
    normals = np.repeat([1j * d for _, d in sides], n - 1)
    z = checks[:, None]
    conjugate_velocity = (1 / (z - points) - 1 / (z - images)) / (2j * math.pi)
    matrix = np.concatenate([np.real(conjugate_velocity * normals[:, None]), np.kron(np.eye(2), np.ones(n))])
    onset = lambda stream: np.conj(stream) - stream * radius**2 / checks**2
    return points, images, lambda stream: np.linalg.solve(matrix, np.concatenate([-np.real(onset(stream) * normals), [0.0, 0.0]]))


def _joined(radius, nodes):
    """The same for plates that touch the body: the stream function on them equals that of the circle, no circulation round the whole."""
    points, checks = (np.concatenate([p[i] for p in nodes]) for i in (0, 1))
    images = radius**2 / np.conj(points)
    z = checks[:, None]
    matrix = -(np.log(np.abs(z - points)) - np.log(np.abs(z - images)) - np.log(np.abs(points) / radius)) / (2 * math.pi)
    onset = lambda stream: np.imag(np.conj(stream) * checks + stream * radius**2 / checks)
    return points, images, lambda stream: np.linalg.solve(matrix, -onset(stream))


def added_mass(radius, phi_deg=90.0, stand_off=0.0, angle_deg=90.0, span=0.0, n=80, sealed=True):
    """(m_zz, m_yy) / rho [m^2]; span is the length of the flap from its hinge line. `sealed`: the fairing between body and flap is
    a plate along the radius (main value, ruling 62); otherwise the flow passes through that gap (lower end)."""
    circle = math.pi * radius**2
    if span <= 0.0:
        return circle, circle
    root, direction = flap_line(radius, phi_deg, stand_off, angle_deg)
    if abs(root + direction * span * 1e-3) < radius or abs(root + direction * span) < radius:
        raise ValueError('the flap cuts into the body')
    if not sealed and stand_off >= DETACHED_MIN:
        return _both(_floating(radius, [(root, direction), (-root.conjugate(), -direction.conjugate())], span, n), circle)

    def joined(m):
        right = joined_nodes(root, root / abs(root), stand_off, direction, span, m)
        return _both(_joined(radius, [right, tuple(-np.conj(p) for p in right)]), circle)
    # the error of this form falls as 1/n, so two spacings remove its leading part
    return tuple(2 * fine - coarse for coarse, fine in zip(joined(n), joined(2 * n)))


def slope(mass, reference_area):
    """Force slope per radian, both flaps and the body together."""
    return 2 * mass / reference_area
