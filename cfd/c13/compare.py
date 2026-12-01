"""C13: compare SU2 inviscid ONERA M6 surface Cp with Schmitt & Charpin (1979)
experiment (AGARD AR-138, test 2308, M 0.8395, α 3.06°), files from the NASA
NPARC validation archive https://www.grc.nasa.gov/WWW/wind/valid/m6wing/m6wing.html

Usage: python3 -I cfd/c13/compare.py cfd/runs/c13/surface_flow.csv cfd/c13/exp cfd/results/c13_onera_m6.json
For each station y/b the SU2 surface points within a thin spanwise band are
split into upper and lower surfaces (z above / below the local chord line),
x is normalised by the local chord, and the CFD Cp is linearly interpolated
to every experimental x/c.
"""
import csv
import json
import sys

B = 1.1963  # semi-span [m], NPARC Table 2
STATIONS = {1: 0.20, 2: 0.44, 3: 0.65, 4: 0.80, 5: 0.90, 6: 0.95, 7: 0.99}

surf, expdir, out = sys.argv[1:4]
rows = list(csv.DictReader(open(surf)))
key = lambda r, k: float(r[[c for c in r if c.strip().strip('"') == k][0]])
# The surface CSV holds conservative variables non-dimensionalised with
# FREESTREAM_VEL_EQ_ONE (ρ∞ = 1, V∞ = 1, p∞ = 1/(γ M∞²)); Cp = 2 (p − p∞).
GAMMA, MACH = 1.4, 0.8395
P_INF = 1.0 / (GAMMA * MACH * MACH)


def cp_of(r):
    rho = key(r, "Density")
    mx, my, mz = key(r, "Momentum_x"), key(r, "Momentum_y"), key(r, "Momentum_z")
    e = key(r, "Energy")
    p = (GAMMA - 1.0) * (e - 0.5 * (mx * mx + my * my + mz * mz) / rho)
    return 2.0 * (p - P_INF)


pts = [(key(r, "x"), key(r, "y"), key(r, "z"), cp_of(r)) for r in rows]
print("max Cp on the wing (stagnation check):", round(max(p[3] for p in pts), 4))


def interp(xs, ys, x):
    for i in range(len(xs) - 1):
        if xs[i] <= x <= xs[i + 1]:
            t = (x - xs[i]) / (xs[i + 1] - xs[i]) if xs[i + 1] > xs[i] else 0.0
            return ys[i] + t * (ys[i + 1] - ys[i])
    return None


# Planform from the mesh itself: leading/trailing-edge lines fitted to the
# min/max x of the surface points in thin spanwise bins (no planform numbers
# typed in). The ONERA D section is symmetric and the wing untwisted, so the
# upper surface is z > 0 and the lower z < 0.
bins = {}
for p in pts:
    b = int(p[1] / 0.01)
    lo, hi = bins.get(b, (p[0], p[0]))
    bins[b] = (min(lo, p[0]), max(hi, p[0]))
fit_y = [(b + 0.5) * 0.01 for b in bins if 0.05 < (b + 0.5) * 0.01 < 1.10]


def line(ys, xs):
    n = len(ys)
    my, mx = sum(ys) / n, sum(xs) / n
    k = sum((y - my) * (x - mx) for y, x in zip(ys, xs)) / sum((y - my) ** 2 for y in ys)
    return lambda y: mx + k * (y - my)


le = line(fit_y, [bins[int(y / 0.01)][0] for y in fit_y])
te = line(fit_y, [bins[int(y / 0.01)][1] for y in fit_y])

res = {}
for st, eta in STATIONS.items():
    y0 = eta * B
    near = [p for p in pts if abs(p[1] - y0) < 0.01 * B]
    xc_of = lambda p: (p[0] - le(p[1])) / (te(p[1]) - le(p[1]))
    upper = sorted((xc_of(p), p[3]) for p in near if p[2] >= 0.0)
    lower = sorted((xc_of(p), p[3]) for p in near if p[2] <= 0.0)
    diffs = []
    for side, cfd in (("u", upper), ("l", lower)):
        xs, cs = [a for a, _ in cfd], [b for _, b in cfd]
        for line_ in open(f"{expdir}/cp{st}{side}.ex"):
            f = line_.split()
            if len(f) < 2:
                continue
            # Column 2 holds −Cp: upper-surface suction peaks are positive and the
            # lower-surface leading-edge values negative in every file (the archive
            # page does not label the column; the sign pattern is unambiguous).
            xc, cpe = float(f[0]), -float(f[1])
            cpc = interp(xs, cs, xc)
            if cpc is not None:
                diffs.append(abs(cpc - cpe))
    res[st] = {"eta": eta, "points": len(diffs), "mean_abs_dcp": sum(diffs) / len(diffs), "max_abs_dcp": max(diffs)}
    print(st, eta, len(diffs), round(res[st]["mean_abs_dcp"], 4), round(res[st]["max_abs_dcp"], 3))
json.dump({"case": "ONERA M6, inviscid SU2 tutorial mesh, M 0.8395, AoA 3.06 deg", "experiment": "Schmitt & Charpin 1979, NASA NPARC archive files cp{1..7}{u,l}.ex",
           "stations": res}, open(out, "w"), indent=1)
