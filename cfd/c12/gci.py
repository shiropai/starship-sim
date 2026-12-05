"""Collect the C12 runs and compute the Grid Convergence Index (Roache;
procedure of Celik et al., J. Fluids Eng. 130, 078001, 2008).

Usage: python3 -I cfd/c12/gci.py cfd/runs cfd/results/c12_gci.json
Reads the last row of each run's history.csv (drag coefficient) and the
cell count of its mesh, writes the three values and the GCI.
"""
import csv
import json
import math
import sys

runs, out = sys.argv[1], sys.argv[2]
meshes = []
for n in (160, 80, 40):  # fine → coarse
    rows = list(csv.reader(open(f"{runs}/c12_N{n}/history.csv")))
    head = [h.strip().strip('"') for h in rows[0]]
    last = rows[-1]
    cd = float(last[head.index("CD")])
    it = int(float(last[head.index("Inner_Iter")]))
    log = open(f"{runs}/c12_N{n}/log.txt").read()
    converged = "Maximum number of iterations reached" not in log
    meshes.append({"N": n, "cells": 2 * n * n, "cd": cd, "iterations": it, "converged": converged})
f1, f2, f3 = (m["cd"] for m in meshes)
h1, h2, h3 = (1 / math.sqrt(m["cells"]) for m in meshes)
r21, r32 = h2 / h1, h3 / h2
e21, e32 = f2 - f1, f3 - f2
p = abs(math.log(abs(e32 / e21))) / math.log(r21)  # constant r
ext = (r21 ** p * f1 - f2) / (r21 ** p - 1)
ea21 = abs((f1 - f2) / f1)
gci_fine = 1.25 * ea21 / (r21 ** p - 1)
# Asymptotic-range check (Roache; review 14 R14-3): GCI_32 / (r^p GCI_21) ~ 1.
# The 1.25 safety factor is used only if it is within 5 % of 1, else Fs = 3.
gci_32 = 1.25 * abs((f2 - f3) / f2) / (r32 ** p - 1)
asym = gci_32 / (r21 ** p * gci_fine)
fs = 1.25 if abs(asym - 1) <= 0.05 else 3.0
gci_fine = fs * ea21 / (r21 ** p - 1)
res = {"case": "inviscid Mach 3 circular cylinder (test case)", "quantity": "CD", "meshes": meshes,
       "r21": r21, "r32": r32, "observed_order": p, "monotone": e32 / e21 > 0, "extrapolated": ext,
       "gci_coarse": gci_32, "asymptotic_ratio": asym, "safety_factor": fs, "gci_fine": gci_fine}
json.dump(res, open(out, "w"), indent=1)
print(json.dumps(res, indent=1))
