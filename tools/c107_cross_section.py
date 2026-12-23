"""Added mass of a circle with two thin plates (C107 part 2d, rulings 58 and 60): the flaps of the Ship during ascent.

Slender-body theory: the force slope of a body that ends in this section is 2 m / (rho S) per radian. The flow is potential and
attached; the vortices of a separated flap edge are left out. Axes: y to the right, z towards the leeward side.
Vortices on the plates, with their images in the circle, cancel the flow through the plates.
Flap angle (ruling 54): 0 deg along the tangent at the hinge towards the leeward side, 90 deg along the radius, outwards.
"""
import math

import numpy as np

DETACHED_MIN = 1e-9  # [m] a smaller stand-off counts as a flap joined to the body


def plate_nodes(root, direction, span, joined, n):
    """Vortex points, points of no flow, and the unit direction. The spacing follows the edge singularities."""
    if joined:
        at = lambda k: span * np.sin(k * math.pi / (2 * n))
        vortices, checks = at(np.arange(n) + 0.5), at(np.arange(0.0, n))  # not the tip: the sum diverges there
    else:
        at = lambda k: span * (1 - np.cos(k * math.pi / n)) / 2
        vortices, checks = at(np.arange(n) + 0.5), at(np.arange(1.0, n))
    return root + direction * vortices, root + direction * checks


def flap_line(radius, phi_deg, stand_off, angle_deg):
    """Hinge point and unit direction of the right-hand flap as complex numbers y + i z."""
    phi, angle = math.radians(phi_deg), math.radians(angle_deg)
    outward = complex(math.sin(phi), math.cos(phi))
    leeward_tangent = complex(-math.cos(phi), math.sin(phi))
    return (radius + stand_off) * outward, math.cos(angle) * leeward_tangent + math.sin(angle) * outward


def added_mass(radius, phi_deg=90.0, stand_off=0.0, angle_deg=90.0, span=0.0, n=80):
    """(m_zz, m_yy) / rho [m^2]; span is the length of the plate from the hinge."""
    circle = math.pi * radius**2
    if span <= 0.0:
        return circle, circle
    root, direction = flap_line(radius, phi_deg, stand_off, angle_deg)
    joined = stand_off < DETACHED_MIN
    if abs(root + direction * span * 1e-3) < radius or abs(root + direction * span) < radius:
        raise ValueError('the flap cuts into the body')
    sides = [(root, direction), (-root.conjugate(), -direction.conjugate())]
    plates = [plate_nodes(r, d, span, joined, n) + (d,) for r, d in sides]
    points = np.concatenate([p[0] for p in plates])
    images = radius**2 / np.conj(points)
    rows, normals, where = [], [], []
    for _, checks, d in plates:
        z = checks[:, None]
        conjugate_velocity = (1 / (z - points) - 1 / (z - images) + 1 / z) / (2j * math.pi)
        rows.append(np.real(conjugate_velocity * (1j * d)))
        where.append(checks)
        normals.append(np.full(len(checks), 1j * d))
    where, normals = np.concatenate(where), np.concatenate(normals)
    matrix = np.concatenate(rows)
    if not joined:  # no net circulation round a plate that floats in the flow
        matrix = np.concatenate([matrix, np.kron(np.eye(2), np.ones(n))])
    result = []
    for stream in (1j, 1 + 0j):
        onset = np.conj(stream) - stream * radius**2 / where**2
        right = -np.real(onset * normals)
        right = right if joined else np.concatenate([right, [0.0, 0.0]])
        strength = np.linalg.solve(matrix, right)
        doublet = np.sum(strength * (points - images)) / (2j * math.pi)
        # a circle has the far-field doublet -stream a^2 in the conjugate velocity
        result.append(circle + 2 * math.pi * float(np.real(-doublet / stream)))
    return tuple(result)


def slope(mass, reference_area):
    """Force slope per radian, both flaps and the body together."""
    return 2 * mass / reference_area
