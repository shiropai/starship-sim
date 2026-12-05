"""Flight 7 maximum dynamic pressure state from the official webcast overlay
(C94 / supervisor verification #17: replaces the illustrative max-q state
rho 0.3 kg/m3, v 450 m/s of sensors[24].bias_budget).

Usage: tools/.venv/bin/python -I tools/f7_max_q.py [OVERLAY.json] OUT.json
(OVERLAY defaults to data/reference/webcast/f7_ascent_overlay.json; C74
reruns it offline, re-audit #24.)

Input: data/reference/webcast/f7_ascent_overlay.json (booster speed km/h and
altitude km read at 1 s from the Flight 7 replay, tools/webcast_overlay.py).
Method, fixed before the result was seen:
  * window T+40 to T+110 s (around the T+62 s 'max q' callout of S6);
  * speed: 4th-degree least-squares polynomial in time, readings more than
    15 km/h from the fit dropped (OCR misreads such as 909 for 509), 3 passes;
  * altitude: 4th-degree polynomial through the integer-km readings. The
    overlay does not say whether it rounds or truncates, so both are run:
    'round' uses the readings as they are, 'trunc' adds 0.5 km;
  * density: US Standard Atmosphere 1976 (geopotential troposphere and
    tropopause layers, closed form) at the fitted geometric altitude
    (geometric ~ geopotential below 11 km to 0.2 %, inside the uncertainty);
  * q = rho v^2 / 2 on a 0.1 s grid; the maximum is the max-q state.
The overlay speed is Earth-relative; with no wind it equals the airspeed.
"""
import json
import math
import sys
from pathlib import Path

import numpy as np

root = Path(__file__).resolve().parents[1]


def rho_us1976(h):
    g0, r = 9.80665, 287.05287
    if h < 11000:
        t = 288.15 - 0.0065 * h
        p = 101325 * (t / 288.15) ** (g0 / (r * 0.0065))
    else:
        t = 216.65
        p = 22632.06 * math.exp(-g0 * (h - 11000) / (r * t))
    return p / (r * t)


def main(*args):
    src, out = (args[0], args[1]) if len(args) == 2 else (root / "data/reference/webcast/f7_ascent_overlay.json", args[0])
    rows = json.load(open(src))["rows"]
    t = np.array([r["T"] for r in rows], float)
    s = np.array([np.nan if r["speed_kmh"] is None else r["speed_kmh"] for r in rows], float)
    a = np.array([np.nan if r["altitude_km"] is None else r["altitude_km"] for r in rows], float)
    win = (t >= 40) & (t <= 110)
    ok = win & ~np.isnan(s)
    for _ in range(3):
        cs = np.polyfit(t[ok], s[ok], 4)
        ok = ok & (np.abs(s - np.polyval(cs, t)) < 15)
    oka = win & ~np.isnan(a)
    grid = np.arange(40.0, 110.0, 0.1)
    v = np.polyval(cs, grid) / 3.6
    cases = {}
    for name, shift in (("round", 0.0), ("trunc", 0.5)):
        ca = np.polyfit(t[oka], a[oka] + shift, 4)
        h = np.polyval(ca, grid) * 1000.0
        q = np.array([0.5 * rho_us1976(hh) * vv * vv for hh, vv in zip(h, v)])
        i = int(q.argmax())
        cases[name] = {"t_plus_s": round(float(grid[i]), 1), "altitude_m": round(float(h[i])), "speed_m_s": round(float(v[i]), 1),
                       "density_kg_m3": round(rho_us1976(float(h[i])), 4), "q_Pa": round(float(q[i]))}
    json.dump({"note": "Flight 7 max-q state from the webcast overlay (tools/f7_max_q.py); 'round' and 'trunc' bracket the unknown altitude rounding of the overlay.",
               "speed_points": int(ok.sum()), "speed_fit_rms_kmh": round(float(np.std((s - np.polyval(cs, t))[ok])), 2),
               "altitude_points": int(oka.sum()), "cases": cases}, open(out, "w"), indent=1)
    open(out, "a").write("\n")


if __name__ == "__main__":
    main(*sys.argv[1:])
