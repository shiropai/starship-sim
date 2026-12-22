"""C89 / review 18 R18-1: NASA CEA vacuum CF computed directly at area ratios
between the CF table's nodes, for the C89 test to compare with the table
interpolation (threshold 0.1 %, fixed before the run).

Usage: tools/.venv/bin/python -I tools/cf_interp_check.py data/combustion/rvac_cf_table.json data/reports/cf_interpolation_check.json

Points: the RVac 2 (calibrated) and RVac 3 (from the exit diameter) area ratios (data/vehicle.yaml) and
the geometric midpoint of every pair of neighbouring ε nodes, at O/F 3.6
(family) and 3.2 / 4.0 (operable range ends) and at Pc 150, 337.5 and 362.5
bar (between Pc nodes as well). Same CEA problem as tools/rvac_cf_table.py.
"""
import json
import math
import sys
from pathlib import Path

import cea
import numpy as np
import yaml

root = Path(__file__).resolve().parents[1]
table = json.load(open(sys.argv[1]))
veh = yaml.safe_load(open(root / "data/vehicle.yaml"))
eps_list = [veh["raptor"]["rvac2"]["area_ratio"]["value"], veh["raptor"]["rvac3"]["area_ratio"]["value"]]
e = table["eps"]
eps_list += [math.sqrt(e[i] * e[i + 1]) for i in range(len(e) - 1)]

reac = cea.Mixture(["CH4(L)", "O2(L)"])
prod = cea.Mixture(["CH4(L)", "O2(L)"], products_from_reactants=True)
rs = cea.RocketSolver(prod, reactants=reac)
sol = cea.RocketSolution(rs)
points = []
for of in (3.2, 3.6, 4.0):
    w = reac.of_ratio_to_weights(np.array([0.0, 1.0]), np.array([1.0, 0.0]), of)
    h = reac.calc_property(cea.ENTHALPY, w, np.array([111.643, 90.17]))
    for pc in (150.0, 337.5, 362.5):
        for eps in eps_list:
            rs.solve(sol, w, pc, supar=[eps], iac=True, hc=h / cea.R)
            assert sol.converged, (of, pc, eps)
            points.append({"of": of, "pc_bar": pc, "eps": eps, "cf_vac_cea": float(sol.Isp_vacuum[-1]) / float(sol.c_star[0])})
json.dump({"generator": "tools/cf_interp_check.py", "note": "CEA vacuum CF at points between the CF table nodes (RVac 2/3 area ratios, epsilon node midpoints, Pc between nodes); C89 compares the table interpolation with these, threshold 0.1 %.",
           "threshold_rel": 1e-3, "points": points}, open(sys.argv[2], "w"), indent=1)
print(len(points), "points")
