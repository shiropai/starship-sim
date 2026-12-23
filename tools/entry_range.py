"""Ground range of Flight 10's Ship from entry interface to the flip (C50).

Usage: python3 -I tools/entry_range.py [READINGS.json]

READINGS.json holds the overlay readings of the official webcast, one per
second: rows of [mission time s, speed km/h, altitude km], null when not
readable, and the attitude-icon axis angle near the flip.

Method:
1. Misreads: a reading that differs from the median of its neighbours by more
   than SPEED_TOL / ALT_TOL is dropped (lost decimal points, swapped digits).
2. Range = sum of sqrt(v^2 - hdot^2) * R / (R + h) dt. The overlay speed is
   Earth-relative (C76), so no wind or rotation term is needed. hdot is the
   altitude difference over +/-HALF_WINDOW s. R is the radius the planar model
   uses (WGS84 a), so model and target share one definition of range.
3. Start: entry interface, interface_states.flight10.t_plus (1 sigma 2.9 s).
   End: start of the flip = last second before the icon axis leaves the angle
   it held in belly-down flight by more than FLIP_TURN_DEG.
4. Entry point (ruling 37): the position and heading at the interface that lead
   to the reported landing point. The heading follows the rotating-Earth
   equation of entry3d (Lu & Rao 2004 eq. 6, no side force) with the measured
   speed and height; the entry latitude is solved so that the track, which
   starts on an orbit plane of the given inclination, ends at the landing
   latitude. Before the landing the track runs north-east (the plane's southern
   extreme lies in between). The landing point is an input, not a check.
Uncertainty (1 sigma): the start time times the ground speed there; the other
parts are recomputed with changed settings and added in quadrature.
"""
import json
import math
import statistics
import sys

R = 6378137.0
T_ENTRY, SIGMA_T_ENTRY = 2492.8, 2.9
SPEED_TOL, ALT_TOL = 400.0, 5.0
HALF_WINDOW = 10
FLIP_TURN_DEG = 10.0
OMEGA = 7.292115e-5
MIN_TRACK_SPEED = 50.0
STEPS = 4
# Jonathan's Space Report No. 849 (2025-09-16), unofficial.
INCLINATION, LANDING = 26.5, (-19.0, 107.0)


def clean(points, half, tol):
    keys = sorted(points)
    out = {}
    for i, k in enumerate(keys):
        near = [points[j] for j in keys[max(0, i - half):i + half + 1]]
        if abs(points[k] - statistics.median(near)) <= tol:
            out[k] = points[k]
    return out


def every_second(points):
    keys = sorted(points)
    out = {}
    for a, b in zip(keys, keys[1:]):
        for t in range(a, b + 1):
            out[t] = points[a] + (points[b] - points[a]) * (t - a) / (b - a)
    return out


def ground_range(v, h, start, end, half=HALF_WINDOW, dv=0.0):
    def rate(t):
        a, b = max(t - half, min(h)), min(t + half, max(h))
        hdot = (h[b] - h[a]) / (b - a)
        speed = v[t] + dv
        return math.sqrt(max(speed ** 2 - hdot ** 2, 0.0)) * R / (R + h[t])
    first = math.ceil(start)
    total = (first - start) * rate(first)
    return total + sum((rate(t) + rate(t + 1)) / 2 for t in range(first, end))


def entry_point(v, h, end, inclination, landing_lat, landing_lon):
    """Entry latitude, longitude, Earth-relative and inertial heading [deg]."""
    inc = math.radians(inclination)
    first = round(T_ENTRY)

    def headings(lat):
        # cos i = cos(lat) sin(inertial heading), heading south-east at entry.
        sin_in = min(1.0, math.cos(inc) / math.cos(lat))
        cos_in = -math.sqrt(1.0 - sin_in ** 2)
        surface = OMEGA * (R + h[first]) * math.cos(lat)
        a, b = -(h[first + HALF_WINDOW] - h[first - HALF_WINDOW]) / (2 * HALF_WINDOW), v[first]
        horizontal = math.sqrt(b * b - a * a)
        inertial = surface * sin_in + math.sqrt(horizontal ** 2 - (surface * cos_in) ** 2)
        return math.atan2(inertial * sin_in - surface, inertial * cos_in), math.atan2(sin_in, cos_in)

    def fly(lat0):
        lat, lon, psi = lat0, 0.0, headings(lat0)[0]
        for t in range(first, end):
            a, b = max(t - HALF_WINDOW, min(h)), min(t + HALF_WINDOW, max(h))
            hdot, r = (h[b] - h[a]) / (b - a), R + h[t]
            g = math.asin(max(-1.0, min(1.0, hdot / v[t])))
            if v[t] * math.cos(g) < MIN_TRACK_SPEED:
                break  # falling almost straight down: no ground track left
            for _ in range(STEPS):
                dt = 1.0 / STEPS
                rate = v[t] / r * math.cos(g) * math.sin(psi) * math.tan(lat)
                rate -= 2 * OMEGA * (math.tan(g) * math.cos(psi) * math.cos(lat) - math.sin(lat))
                rate += OMEGA ** 2 * r / (v[t] * math.cos(g)) * math.sin(psi) * math.sin(lat) * math.cos(lat)
                lat, lon, psi = lat + dt * v[t] * math.cos(g) * math.cos(psi) / r, lon + dt * v[t] * math.cos(g) * math.sin(psi) / (r * math.cos(lat)), psi + dt * rate
        return lat, lon

    # The landing latitude falls as the entry latitude rises towards the
    # equator on this side of the southern extreme: bisection.
    lo, hi = -inc + 1e-6, math.radians(-10.0)
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        if fly(mid)[0] > math.radians(landing_lat):
            lo = mid
        else:
            hi = mid
    rel, inertial = headings(lo)
    return [round(math.degrees(x), 2) for x in (lo, math.radians(landing_lon) - fly(lo)[1], rel, inertial)]


def flip_start(icon):
    level = statistics.median(a for _, a in icon[:10])
    turned = next(i for i, (_, a) in enumerate(icon) if abs(a - level) > FLIP_TURN_DEG)
    return icon[turned - 1][0]


def result(doc):
    v = every_second({t: s / 3.6 for t, s in clean({t: s for t, s, _ in doc["rows"] if s is not None}, 5, SPEED_TOL).items()})
    h = every_second({t: a * 1000 for t, a in clean({t: a for t, _, a in doc["rows"] if a is not None}, 30, ALT_TOL).items()})
    end = flip_start(doc["icon_axis_deg"])
    base = ground_range(v, h, T_ENTRY, end)
    parts = {
        "entry time": SIGMA_T_ENTRY * v[round(T_ENTRY)] * R / (R + h[round(T_ENTRY)]),
        "altitude rate window": max(abs(ground_range(v, h, T_ENTRY, end, half=w) - base) for w in (5, 20, 40)),
        "speed rounding": abs(ground_range(v, h, T_ENTRY, end, dv=0.5 / 3.6) - base),
        "flip time": max(abs(ground_range(v, h, T_ENTRY, end + d) - base) for d in (-1, 1)),
    }
    return {"range_m": round(base), "sigma_m": round(math.sqrt(sum(p * p for p in parts.values()))), "parts_m": {k: round(p) for k, p in parts.items()},
            "entry_lat_lon_heading_inertial": entry_point(v, h, end, INCLINATION, *LANDING),
            "entry_point_range": {f"i {i}, landing {la}": entry_point(v, h, end, i, la, LANDING[1]) for i, la in ((26.0, -19.0), (28.0, -19.0), (26.5, -18.5), (26.5, -19.5), (26.0, -18.5), (26.0, -19.5), (28.0, -18.5), (28.0, -19.5))},
            "flip_t": end, "flip_altitude_m": round(h[end]), "flip_speed_m_s": round(v[end], 1)}


if __name__ == "__main__":
    path = sys.argv[1] if len(sys.argv) > 1 else "data/reference/webcast/f10_entry_to_flip_overlay.json"
    with open(path, encoding="utf8") as f:
        print(json.dumps(result(json.load(f)), indent=1))
