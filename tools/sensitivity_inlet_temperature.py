"""C61: sensitivity of Raptor 3 performance to propellant inlet temperature (±20 %).

Usage: tools/.venv/bin/python -I tools/sensitivity_inlet_temperature.py data/reports/sensitivity_inlet_temperature.json

The nominal inlet temperatures, chamber pressure, mixture ratio and area ratio
are read from data/vehicle.yaml (INPUTS), so the sweep is always about the
current design values. The nominal reactant enthalpy is the one every other
generator uses (tools/propellant_state.py: CEA's liquid data shifted along the
saturated-liquid line, NIST equations of state). Each case shifts one
propellant's temperature by ±20 %, adds the enthalpy difference from the same
equations, and recomputes the chamber with NASA CEA. Where −20 % falls below
the propellant's triple point (it would be solid) the case is clamped to the
triple point and marked so.
Outputs relative changes of c*, vacuum Isp, sea-level thrust and mass flow at
fixed Pc and throat. |change| > 3 % → needs_source.
"""
import json
import pathlib
import sys

import cea
import numpy as np
import yaml
from CoolProp.CoolProp import PropsSI

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import propellant_state  # noqa: E402

INPUTS = {
    "T_CH4_K": "raptor.family.propellant_inlet_temperature_fuel",
    "T_O2_K": "raptor.family.propellant_inlet_temperature_ox",
    "chamber_pressure_Pa": "raptor.raptor3.l1.chamber_pressure_100",
    "mixture_ratio": "raptor.family.mixture_ratio",
    "area_ratio": "raptor.raptor3.l1.nozzle_area_ratio",
}


def vehicle_value(doc, path):
    for key in path.split("."):
        doc = doc[key]
    return float(doc["value"])


with open(propellant_state.ROOT / "data/vehicle.yaml", encoding="utf-8") as fh:
    VEHICLE = yaml.safe_load(fh)
DESIGN = {name: vehicle_value(VEHICLE, path) for name, path in INPUTS.items()}
T0 = {"CH4": DESIGN["T_CH4_K"], "O2": DESIGN["T_O2_K"]}
PC_BAR = DESIGN["chamber_pressure_Pa"] / 1e5
OF = DESIGN["mixture_ratio"]
EPS = DESIGN["area_ratio"]
FLUID = {"CH4": "Methane", "O2": "Oxygen"}
P_AMB = 101325.0

reac = cea.Mixture(["CH4(L)", "O2(L)"])
prod = cea.Mixture(["CH4(L)", "O2(L)"], products_from_reactants=True)
rs = cea.RocketSolver(prod, reactants=reac)
sol = cea.RocketSolution(rs)
w = reac.of_ratio_to_weights(np.array([0.0, 1.0]), np.array([1.0, 0.0]), OF)
h0 = propellant_state.reactant_enthalpy(reac, cea, w)
yf, yo = 1.0 / (1.0 + OF), OF / (1.0 + OF)


def dh(sp, t):
    """Liquid enthalpy at t minus that at the design inlet temperature (J/kg)."""
    return propellant_state.liquid_dh(FLUID[sp], t) - propellant_state.liquid_dh(FLUID[sp], T0[sp])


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
        t = T0[sp] * factor
        triple = PropsSI("Ttriple", FLUID[sp])
        clamped = t < triple
        t = max(t, triple)
        d = dh(sp, t)
        h = h0 + (yf if sp == "CH4" else yo) * d
        p = perf(h)
        rel = {k: (p[k] - nom[k]) / nom[k] for k in nom}
        worst = max(abs(v) for v in rel.values())
        cases.append({"parameter": f"inlet_temperature_{sp}", "factor": factor, "temperature_K": t,
                      "clamped_to_valid_range": clamped, "delta_h_J_per_kg_propellant": d,
                      "relative_change": rel, "worst_abs_change": worst, "needs_source": worst > 0.03})

out = {"generator": "tools/sensitivity_inlet_temperature.py", "accuracy_target": 0.03,
       "inputs_from": INPUTS, "nominal": {**DESIGN, **nom}, "cases": cases}
json.dump(out, open(sys.argv[1], "w"), indent=1)
for c in cases:
    print(c["parameter"], c["factor"], round(c["temperature_K"], 2), "clamped" if c["clamped_to_valid_range"] else "", f"{c['worst_abs_change']:.4f}", c["needs_source"])
