"""How much of the Ship's flap travel has the undisturbed flow more than 66 deg above the flap plane (ruling 56, "first").
Geometry only: root lines (dimensions.yaml flap_root_lines), nose radii, no wind-tunnel number.
delta: 0 = plate along the body towards the leeward side, 90 = radially outward, more = towards the windward side.
sin(theta) = -n.v with n the normal of the outer (windward) face; on the cylinder this is -sin(alpha) cos(phi + delta).
usage: flap_theta.py            (needs numpy, yaml)"""
import os
import numpy as np
import yaml
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, '..', '..')
LINES = yaml.safe_load(open(f'{ROOT}/data/models/dimensions.yaml'))['flap_root_lines']
NOSE = yaml.safe_load(open(f'{ROOT}/data/models/ship_nose_profile.yaml'))
LENGTH = 52.0  # m, Block 2 and 3 Ship (vehicle.yaml ship.height), the length of the camera solution
LIMIT, ALPHAS = 66.0, (55, 60, 65, 70, 75)


def radius(x):
    """Outer radius [m] at x [m] from the base."""
    from_tip = (np.array(NOSE['rows_px']) - NOSE['tip_row']) * NOSE['scale_m'] / NOSE['scale_px']
    return float(np.interp(LENGTH - x, from_tip, NOSE['radius_m']))


def point(x, phi_deg, standoff):
    p, r = np.radians(phi_deg), radius(x) + standoff
    return np.array([x, r * np.sin(p), r * np.cos(p)])  # x towards the nose, y sideways, z leeward


def theta(p_aft, p_front, delta_deg, alpha_deg):
    u = (p_front - p_aft) / np.linalg.norm(p_front - p_aft)
    mid = (p_aft + p_front) / 2
    out = np.array([0, mid[1], mid[2]]) / np.hypot(mid[1], mid[2])
    out = out - out @ u * u
    out /= np.linalg.norm(out)
    lee = np.cross(u, out)
    lee *= np.sign(lee[2])
    d = np.radians(delta_deg)
    normal = np.cos(d)[:, None] * out - np.sin(d)[:, None] * lee
    a = np.radians(alpha_deg)
    v = np.array([-np.cos(a), 0, np.sin(a)])
    return np.degrees(np.arcsin(np.clip(-normal @ v, -1, 1)))


if __name__ == '__main__':
    fine = np.arange(0, 180.01, .1)
    for flap in ('aft', 'forward'):
        L = LINES[flap]
        x0 = L['x_from_base_m']['lower_end']
        for row, q in L['pairs'].items():
            for x1 in L['x_from_base_m']['upper_end']:
                if flap == 'aft':
                    front = q['phi_deg']
                else:  # linear in x through 42.2 and 47 m, continued to the front end
                    front = q['phi_deg'] + (q['phi_front_deg'] - q['phi_deg']) * (x1 - x0) / (47.0 - x0)
                a, b = point(x0, q['phi_deg'], q['standoff_m']), point(x1, front, q['standoff_m'])
                out = []
                for alpha in ALPHAS:
                    t = theta(a, b, fine, alpha)
                    over = fine[t > LIMIT]
                    travel = 100 * np.mean(t[fine <= 90] > LIMIT)
                    out.append(f'{alpha}: at 0/45/90 {t[0]:.0f}/{t[450]:.0f}/{t[900]:.0f}, max {t.max():.0f}, >66 for ' +
                               (f'{over[0]:.0f}-{over[-1]:.0f} ({travel:.0f}% of 0-90)' if len(over) else 'none'))
                print(flap, row, f'x1 {x1}', '|', ' | '.join(out))
