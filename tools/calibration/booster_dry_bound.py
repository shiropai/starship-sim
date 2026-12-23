"""Ruling 15 item 1: first (loose) upper bound on the Super Heavy Block 2 dry
mass from the Flight 7 webcast (data/reference/webcast/f7_ascent_overlay.json).

Required delta-v (lower bound) = webcast speed at MECO (T+152, Flight 7,
sourced) + gravity loss integral g sin(gamma) dt, gamma from a degree-7 fit
of the webcast altitude (integer km; '5' read as '9' after T+140 corrected)
and the speed; the first 13 s (before the readings) are taken as vertical.
Drag is ignored and the vacuum Isp of the L1 Raptor 2 model is used, so the
bound is optimistic (too high). Burned propellant = 33 x 696.2 kg/s x 152 s
or the whole load, whichever is smaller.
Usage: python -I tools/calibration/booster_dry_bound.py   (needs numpy)
"""
import json
import math
from pathlib import Path

import numpy as np

root = Path(__file__).resolve().parents[2]
r = json.load(open(root / "data/reference/webcast/f7_ascent_overlay.json"))["rows"]
T = np.array([x["T"] for x in r])
v = np.array([np.nan if x["speed_kmh"] is None else x["speed_kmh"] for x in r]) / 3.6
h = np.array([np.nan if x["altitude_km"] is None else x["altitude_km"] for x in r], float)
h[(T >= 140) & (h > 60)] -= 40
ok = ~np.isnan(h)
c = np.polyfit(T[ok], h[ok] * 1000, 7)
hd = np.polyval(np.polyder(c), T)
vv = np.interp(T, T[~np.isnan(v)], v[~np.isnan(v)])
# WGS84 normal gravity at the pad's latitude, TR8350.2 eqs. (4-1), (4-3); constants of core/src/env/earth.rs
A, F, M_W, G_E, K = 6378137.0, 1 / 298.257223563, 0.00344978650684, 9.7803253359, 0.00193185265241
S2 = math.sin(math.radians(25.996097)) ** 2  # launch_site.starbase_latitude
g_pad = G_E * (1 + K * S2) / math.sqrt(1 - F * (2 - F) * S2)
x = np.polyval(c, T) / A
g = g_pad * (1 - 2 * (1 + F + M_W - 2 * F * S2) * x + 3 * x**2)
loss = 13 * g_pad + np.trapezoid(g * np.clip(hd / vv, -1, 1), T)
dv = float(vv[T == 152][0]) + loss
mdot, f_vac, n, t_meco = 696.2, 2390.2e3, 33, 152.0
ve = f_vac / mdot
S = 6 * 1630 + 1500e3
out = {"speed_meco_mps": float(vv[T == 152][0]), "gravity_loss_mps": loss, "dv_min_mps": dv, "isp_vac_s": ve / 9.80665}
for P in (3400e3,):  # super_heavy.propellant_mass_block2
    B = min(P, n * mdot * t_meco)
    lo, hi = 0.0, 5e6
    for _ in range(200):
        M = (lo + hi) / 2
        if ve * math.log((M + P + S) / (M + P + S - B)) > dv:
            lo = M
        else:
            hi = M
    out[f"dry_max_kg_prop_{int(P/1e3)}t"] = M
print(json.dumps(out, indent=1))
