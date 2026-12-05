"""Entry-interface state from a webcast overlay reading (C76, spec §16.6 A10).

Usage: python3 -I tools/entry_interface.py READING.json [EI_KM]

READING.json is the output of tools/webcast_overlay.py. The entry interface
is the 400,000 ft (121.92 km) crossing, the Space Shuttle convention
(Joosten 1985, NTRS 19850008593, p.114). Method:

1. Mission time of each frame = frame number + the median of
   (clock reading - frame number); frames whose clock reading differs from
   that by more than 1 s are counted as misreads.
2. Altitude readings between 110 and 135 km (integer km on the overlay) are
   fitted with a quadratic in time by least squares; the crossing time and
   the altitude rate there come from the fit. The fit residual is the
   reading resolution (1 km rounding gives 0.29 km RMS).
3. Speed readings within +/-30 s of the crossing are fitted with a line;
   the speed at the crossing comes from the fit.
4. Flight-path angle gamma = asin(hdot / v).

Uncertainties (1 sigma): crossing time from the altitude rounding rule
(rounding or truncation is not stated: +/-0.5 km, uniform, divided by
|hdot|); hdot and v from the least-squares covariance; gamma by first-order
propagation. Whether the overlay speed is inertial or Earth-relative, and
which altitude reference it uses, is not stated on the broadcast; both are
reported as open, not as uncertainties.
"""
import json
import math
import sys


def lstsq(pts, deg):
    t0 = pts[0][0]
    n = deg + 1
    a = [[0.0] * n for _ in range(n)]
    b = [0.0] * n
    for t, y in pts:
        x = t - t0
        for i in range(n):
            b[i] += y * x ** i
            for j in range(n):
                a[i][j] += x ** (i + j)
    inv = invert(a)
    c = [sum(inv[i][j] * b[j] for j in range(n)) for i in range(n)]
    res = [y - sum(c[i] * (t - t0) ** i for i in range(n)) for t, y in pts]
    s2 = sum(r * r for r in res) / (len(pts) - n)
    cov = [[inv[i][j] * s2 for j in range(n)] for i in range(n)]
    return c, cov, t0, math.sqrt(s2)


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


def main(path, ei_km=121.92):
    d = json.load(open(path))
    rows = d["rows"]
    offs = sorted(r["clock"] - r["frame"] for r in rows if r["clock"] is not None)
    off = offs[len(offs) // 2]
    misreads = sum(1 for o in offs if abs(o - off) > 1)
    pts = [(r["frame"] + off, r["altitude"]) for r in rows
           if r["altitude"] is not None and 110 <= r["altitude"] <= 135]
    c, cov, t0, rms_h = lstsq(pts, 2)
    t = t0
    for _ in range(50):
        x = t - t0
        t -= (c[0] + c[1] * x + c[2] * x * x - ei_km) / (c[1] + 2 * c[2] * x)
    x = t - t0
    hdot = (c[1] + 2 * c[2] * x) * 1000.0
    sig_hdot = 1000.0 * math.sqrt(cov[1][1] + 4 * x * cov[1][2] + 4 * x * x * cov[2][2])
    sp = [(r["frame"] + off, r["speed"]) for r in rows if r["speed"] is not None and abs(r["frame"] + off - t) <= 30]
    s, scov, st0, rms_v = lstsq(sp, 1)
    xs = t - st0
    v = (s[0] + s[1] * xs) / 3.6
    sig_v = math.sqrt(scov[0][0] + 2 * xs * scov[0][1] + xs * xs * scov[1][1]) / 3.6
    gam = math.degrees(math.asin(hdot / v))
    sig_gam = math.degrees(math.hypot(sig_hdot / v, hdot * sig_v / v ** 2) / math.cos(math.radians(gam)))
    sig_t = 500.0 / math.sqrt(3) / abs(hdot)
    out = {
        "video": d["video"], "ei_altitude_km": ei_km, "clock_offset_s": off, "clock_misreads": misreads,
        "altitude_points": len(pts), "altitude_fit_rms_km": round(rms_h, 3),
        "speed_points": len(sp), "speed_fit_rms_kmh": round(rms_v, 3),
        "t_ei_s": round(t, 1), "sigma_t_s": round(sig_t, 1),
        "speed_mps": round(v, 1), "sigma_speed_mps": round(sig_v, 2),
        "hdot_mps": round(hdot, 1), "sigma_hdot_mps": round(sig_hdot, 2),
        "fpa_deg": round(gam, 3), "sigma_fpa_deg": round(sig_gam, 4),
    }
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main(sys.argv[1], *(float(a) for a in sys.argv[2:]))
