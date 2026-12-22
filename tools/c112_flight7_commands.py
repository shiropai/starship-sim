"""Pitch programme of the C112 ascent from the Flight 7 webcast overlay.

Usage: python3 -I tools/c112_flight7_commands.py READING.json OUT.json

READING.json is data/reference/webcast/f7_ascent_overlay.json (1 Hz readings
of the Super Heavy speed and altitude). OUT.json holds the flight-path angle
of Flight 7 against its speed, used as the direction of the thrust of the V3
booster stage (supervisor ruling 28 section 1): an analog from the V2
calibration flight, not a measured V3 attitude.

The overlay speed is Earth-relative: it reads 143 km/h at T+13 s, when an
inertial speed would still be above 400 m/s.

Method (altitude fit as in C28, tests/checkpoints/C28_ascent_calibration.rs):
1. Misread digits, '5' read as '9': the speed rises all the way, so a reading
   more than 100 km/h above a later one loses 400 km/h (T+33 to T+37 s). C28
   drops the neighbours of such readings too, and with them the last two
   seconds. Altitudes above 60 km after T+140 s lose 40 km, as in C28.
   Afterwards every speed step must lie between 0 and MAX_STEP_KMH.
2. Altitude (whole kilometres): least-squares polynomial of degree 6 in time.
3. Speed: straight line through the readings within 3 s.
4. Flight-path angle = asin(hdot / v). Its standard uncertainty comes from the
   covariance of the altitude fit, with the fit residual as the reading error
   (whole kilometres: 0.29 km for a uniform error of +/-0.5 km), and from hdot
   alone: the speed is read to 1 km/h.
5. The table starts at the first time from which every later angle has
   hdot < v and a standard uncertainty of at most MAX_SIGMA_DEG, set by
   ruling 28 before the first run. It ends at T+152 s, whose speed is the MECO
   trigger of ruling 28 section 2.
"""
import json
import math
import sys

MAX_SIGMA_DEG = 3.0
DEGREE = 6
T_MID, T_HALF = 80.0, 70.0
T_END = 152.0
MISREAD_KMH, MISREAD_MARGIN_KMH = 400, 100
MAX_STEP_KMH = 60
SPEED_WINDOW_S = 3.0


def invert(m):
    n = len(m)
    a = [row[:] + [1.0 if i == j else 0.0 for j in range(n)] for i, row in enumerate(m)]
    for i in range(n):
        p = max(range(i, n), key=lambda k: abs(a[k][i]))
        a[i], a[p] = a[p], a[i]
        f = a[i][i]
        a[i] = [v / f for v in a[i]]
        for k in range(n):
            if k != i:
                g = a[k][i]
                a[k] = [vk - g * vi for vk, vi in zip(a[k], a[i])]
    return [row[n:] for row in a]


def readings(rows):
    raw = [(r["T"], r["speed_kmh"], r["altitude_km"]) for r in rows if r["speed_kmh"] is not None]
    kmh = [v - MISREAD_KMH if any(v > w + MISREAD_MARGIN_KMH for _, w, _ in raw[k + 1:]) else v for k, (_, v, _) in enumerate(raw)]
    assert all(0 < b - a <= MAX_STEP_KMH for a, b in zip(kmh, kmh[1:])), "a misread speed is left"
    alt = [(t, (h - 40 if t >= 140 and h > 60 else h) * 1000.0) for t, _, h in raw if h is not None]
    return [(r[0], v / 3.6) for r, v in zip(raw, kmh)], alt


def altitude_fit(alt):
    n = DEGREE + 1
    x = [(t - T_MID) / T_HALF for t, _ in alt]
    a = [[sum(xi ** (i + j) for xi in x) for j in range(n)] for i in range(n)]
    b = [sum(h * xi ** i for (_, h), xi in zip(alt, x)) for i in range(n)]
    inv = invert(a)
    c = [sum(inv[i][j] * b[j] for j in range(n)) for i in range(n)]
    res = [h - sum(c[i] * xi ** i for i in range(n)) for (_, h), xi in zip(alt, x)]
    s2 = sum(r * r for r in res) / (len(alt) - n)
    return c, [[v * s2 for v in row] for row in inv], math.sqrt(s2)


def rate(c, cov, t):
    x = (t - T_MID) / T_HALF
    g = [i * x ** (i - 1) / T_HALF if i else 0.0 for i in range(len(c))]
    var = sum(g[i] * cov[i][j] * g[j] for i in range(len(c)) for j in range(len(c)))
    return sum(gi * ci for gi, ci in zip(g, c)), math.sqrt(var)


def speed_at(speed, t):
    p = [(a, b) for a, b in speed if abs(a - t) <= SPEED_WINDOW_S]
    mt, mv = sum(a for a, _ in p) / len(p), sum(b for _, b in p) / len(p)
    slope = sum((a - mt) * (b - mv) for a, b in p) / sum((a - mt) ** 2 for a, _ in p)
    return mv + slope * (t - mt)


def table(speed, alt):
    c, cov, rms = altitude_fit(alt)
    out = []
    for t in range(int(alt[0][0]), int(T_END) + 1):
        v = speed_at(speed, float(t))
        hdot, sigma = rate(c, cov, float(t))
        if hdot >= v:
            out.append((t, v, None, math.inf))
            continue
        gamma = math.asin(hdot / v)
        out.append((t, v, math.degrees(gamma), math.degrees(sigma / v / math.cos(gamma))))
    bad = [i for i, r in enumerate(out) if r[3] > MAX_SIGMA_DEG]
    return out[(bad[-1] + 1 if bad else 0):], rms


def main(path, out_path):
    speed, alt = readings(json.load(open(path))["rows"])
    rows, rms = table(speed, alt)
    assert all(b[1] > a[1] for a, b in zip(rows, rows[1:])), "speed must increase"
    out = {
        "note": "Written by tools/c112_flight7_commands.py. Analog: V2 calibration flight, direction of thrust against Earth-relative speed (ruling 28 section 1).",
        "source": path,
        "max_sigma_deg": MAX_SIGMA_DEG,
        "altitude_fit_rms_m": round(rms, 1),
        "rows": [{"t_plus_s": t, "ground_speed_mps": round(v, 2), "flight_path_deg": round(g, 3), "sigma_deg": round(s, 3)} for t, v, g, s in rows],
    }
    with open(out_path, "w") as f:
        f.write(json.dumps(out, indent=1) + "\n")
    first, last = out["rows"][0], out["rows"][-1]
    print(f"C112 Flight 7 commands: {len(rows)} rows, {first} ... {last}; altitude residual {rms:.0f} m")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
