"""C61: sensitivity of Raptor 3 performance to propellant inlet temperature (±20 %).

Usage: tools/.venv/bin/python -I tools/sensitivity_inlet_temperature.py data/reports/sensitivity_inlet_temperature.json

The nominal design choice (C23) is liquid CH4 and O2 at their normal boiling
points. Each case shifts one propellant's temperature by ±20 % (liquid at 5 bar,
Cantera PureFluid real-fluid enthalpy), adds that enthalpy change to CEA's
liquid-reactant enthalpy, and recomputes the chamber with NASA CEA at the
calibrated Pc, O/F 3.6 and area ratio 34.34. Where −20 % falls below the
fluid's valid range (methane: below its triple point, i.e. solid) the case is
clamped to the lowest valid temperature and marked so.
Outputs relative changes of c*, vacuum Isp, sea-level thrust and mass flow at
fixed Pc and throat. |change| > 3 % → needs_source.
"""
import json
import sys

import cantera as ct
import cea
import numpy as np

PC_BAR = 344.1864705
OF = 3.6
EPS = 34.34
P_LIQ = 5e5
TB = {"CH4": 111.643, "O2": 90.17}
P_AMB = 101325.0

reac = cea.Mixture(["CH4(L)", "O2(L)"])
prod = cea.Mixture(["CH4(L)", "O2(L)"], products_from_reactants=True)
rs = cea.RocketSolver(prod, reactants=reac)
sol = cea.RocketSolution(rs)
w = reac.of_ratio_to_weights(np.array([0.0, 1.0]), np.array([1.0, 0.0]), OF)
h0 = reac.calc_property(cea.ENTHALPY, w, np.array([TB["CH4"], TB["O2"]]))
yf, yo = 1.0 / (1.0 + OF), OF / (1.0 + OF)


def fluid(sp):
    return ct.Methane() if sp == "CH4" else ct.Oxygen()


def dh(sp, t):
    f = fluid(sp)
    f.TP = TB[sp], P_LIQ
    ha = f.h
    f.TP = t, P_LIQ
    assert f.phase_of_matter == "liquid", (sp, t, f.phase_of_matter)
    return f.h - ha


def perf(h):
    rs.solve(sol, w, PC_BAR, supar=[EPS], iac=True, hc=h / cea.R)
    assert sol.converged
    cstar = float(sol.c_star[0])
    isp_vac = float(sol.Isp_vacuum[-1])
    cf_vac = isp_vac / cstar
    pc = PC_BAR * 1e5
    # per unit throat area: thrust_sl/At = CF_vac*Pc - Pamb*eps ; mdot/At = Pc/c*
    return {"c_star": cstar, "isp_vac": isp_vac, "thrust_sl_per_At": cf_vac * pc - P_AMB * EPS, "mdot_per_At": pc / cstar}


nom = perf(h0)
cases = []
for sp in ("CH4", "O2"):
    for factor in (0.8, 1.2):
        t = TB[sp] * factor
        f = fluid(sp)
        clamped = False
        if t < f.min_temp:
            t, clamped = f.min_temp + 1e-6, True
        d = dh(sp, t)
        h = h0 + (yf if sp == "CH4" else yo) * d
        p = perf(h)
        rel = {k: (p[k] - nom[k]) / nom[k] for k in nom}
        worst = max(abs(v) for v in rel.values())
        cases.append({"parameter": f"inlet_temperature_{sp}", "factor": factor, "temperature_K": t,
                      "clamped_to_valid_range": clamped, "delta_h_J_per_kg_propellant": d,
                      "relative_change": rel, "worst_abs_change": worst, "needs_source": worst > 0.03})

out = {"generator": "tools/sensitivity_inlet_temperature.py", "accuracy_target": 0.03,
       "nominal": {"T_CH4_K": TB["CH4"], "T_O2_K": TB["O2"], **nom}, "cases": cases}
json.dump(out, open(sys.argv[1], "w"), indent=1)
for c in cases:
    print(c["parameter"], c["factor"], round(c["temperature_K"], 2), "clamped" if c["clamped_to_valid_range"] else "", f"{c['worst_abs_change']:.4f}", c["needs_source"])
