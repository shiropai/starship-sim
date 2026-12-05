"""C28 / ruling 17: compare the Saturn V forebody axial-force coefficient
(primary analog, data/reference/aero/saturn_v_forebody_caf.yaml) with the
SU2 cross-check for the Starship V3 stack = forebody pressure drag (SU2
axisymmetric inviscid, cfd/runs/c28) + skin friction (Van Driest II, TN
D-6945) at the Flight 7 webcast state where the booster passes each Mach
number (data/reference/webcast/f7_ascent_overlay.json; US1976 atmosphere).

Usage: python -I tools/aero/stack_cd_compare.py [RUN_PREFIX]
RUN_PREFIX: "" for the base mesh (cfd/runs/c28/M<m>), "fine_" for the
refined mesh. Prints a JSON table; the uncertainty for A1 is the larger of
|SU2 - Saturn V| / Saturn V over the four ruling Mach numbers (0.8, 1.2, 2, 4).
"""
import csv
import json
import math
import sys
from pathlib import Path

import yaml

sys.path.insert(0, str(Path(__file__).resolve().parent))
from skin_friction import van_driest_cf  # noqa: E402

root = Path(__file__).resolve().parents[2]
prefix = sys.argv[1] if len(sys.argv) > 1 else ""
sv = yaml.safe_load(open(root / "data/reference/aero/saturn_v_forebody_caf.yaml"))["rows"]
dims = yaml.safe_load(open(root / "data/models/dimensions.yaml"))["dimensions"]
veh = yaml.safe_load(open(root / "data/vehicle.yaml"))
R = dims["ship.diameter"]["value"] / 2
Ln = dims["ship.nose_length"]["value"]
L = 124.0  # S15 "system 124 m" (vehicle.yaml note); stack length for Re and wetted area
S_ref = math.pi * R * R
S_wet = math.pi * 2 * R * (L - Ln) + math.pi * R * math.hypot(R, Ln)


def us1976(z):
    """Temperature [K], pressure [Pa] for geometric altitude z [m] < 51 km
    (US Standard Atmosphere 1976 layers 0-5; geopotential with r0 6356766 m)."""
    h = 6356766.0 * z / (6356766.0 + z)
    layers = [(0, 288.15, -0.0065, 101325.0), (11000, 216.65, 0.0, 22632.06), (20000, 216.65, 0.001, 5474.889), (32000, 228.65, 0.0028, 868.0187), (47000, 270.65, 0.0, 110.9063), (51000, 270.65, -0.0028, 66.93887)]
    for hb, tb, lam, pb in reversed(layers):
        if h >= hb:
            break
    t = tb + lam * (h - hb)
    k = 9.80665 * 0.0289644 / 8.31432
    p = pb * (tb / t) ** (k / lam) if lam else pb * math.exp(-k * (h - hb) / tb)
    return t, p


def sv_caf(m):
    for a, b in zip(sv, sv[1:]):
        if a["mach"] <= m <= b["mach"]:
            return a["caf"] + (m - a["mach"]) * (b["caf"] - a["caf"]) / (b["mach"] - a["mach"])
    return sv[-1]["caf"]


def su2_cd(m):
    p = root / f"cfd/runs/c28/{prefix}M{m}/history.csv"
    if not p.exists():
        return None
    rows = list(csv.reader(open(p)))
    head = [h.strip().strip('"') for h in rows[0]]
    return float(rows[-1][head.index("CD")])


tel = json.load(open(root / "data/reference/webcast/f7_ascent_overlay.json"))["rows"]
out = []
for m in (0.8, 1.2, 2.0, 4.0):
    best = None
    for r in tel:
        if r["speed_kmh"] is None or r["altitude_km"] is None or r["altitude_km"] > 60:
            continue
        z = r["altitude_km"] * 1000.0
        t, p = us1976(z)
        a = math.sqrt(1.4 * 287.053 * t)
        mm = r["speed_kmh"] / 3.6 / a
        if best is None or abs(mm - m) < abs(best[0] - m):
            best = (mm, z, t, p, r["T"])
    _, z, t, p, T = best
    rho = p / (287.053 * t)
    mu = 1.458e-6 * t ** 1.5 / (t + 110.4)
    v = m * math.sqrt(1.4 * 287.053 * t)
    re = rho * v * L / mu
    cf = van_driest_cf(m, re, t)
    ca_f = cf * S_wet / S_ref
    cd_p = su2_cd(m)
    total = None if cd_p is None else cd_p + ca_f
    s = sv_caf(m)
    out.append({"mach": m, "f7_T_s": T, "altitude_m": z, "re_L": re, "cf": cf, "ca_friction": ca_f, "ca_pressure_su2": cd_p,
                "ca_su2_total": total, "caf_saturn_v": s, "rel_diff": None if total is None else (total - s) / s})
print(json.dumps({"S_ref_m2": S_ref, "S_wet_m2": S_wet, "length_m": L, "rows": out}, indent=1))
