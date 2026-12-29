"""CH4/LOX chamber equilibrium table for the Raptor model (checkpoint C23).

Usage: tools/.venv/bin/python -I tools/combustion_table.py data/combustion/ch4_lox_chamber.json

For every (O/F, chamber pressure) grid point this computes the adiabatic,
constant-pressure (HP) equilibrium of liquid CH4 + liquid O2 twice:
  * NASA CEA v3 (github.com/nasa/cea), its full product set from the reactants;
  * Cantera with the GRI-Mech 3.0 mechanism (gri30.yaml), gas phase,
    given the same total reactant enthalpy as CEA.
The simulator's table is the Cantera result; CEA is the independent check.

Reactant state: liquid propellants at the inlet temperatures of
data/vehicle.yaml (sub-cooled analogs, supervisor ruling 19 §3.2): CEA's
CH4(L) and O2(L) data (normal boiling point) shifted by the NIST-EOS liquid
enthalpy change, tools/propellant_state.py. Raptor's actual sub-cooled
temperatures are not public.
Grid: O/F 2.6–4.4 (the family value 3.6, source S3, lies on the grid) and
Pc 50–350 bar (the only published family Pc, 253 bar in 2019, is on the grid).
"""
import json
import sys

import pathlib as _pl, sys as _sys
_sys.path.insert(0, str(_pl.Path(__file__).resolve().parent))
import propellant_state  # noqa: E402  (ruling 19 §3.2 inlet state)
import cantera as ct
import cea
import numpy as np

OF_GRID = [round(2.6 + 0.2 * i, 1) for i in range(10)]
if 3.6 not in OF_GRID:
    OF_GRID.append(3.6)
OF_GRID = sorted(OF_GRID)
PC_BAR = [50.0, 100.0, 150.0, 200.0, 253.0, 300.0, 350.0]

reac = cea.Mixture(["CH4(L)", "O2(L)"])
prod = cea.Mixture(["CH4(L)", "O2(L)"], products_from_reactants=True)
solver = cea.EqSolver(prod, reactants=reac)
soln = cea.EqSolution(solver)
fuel_w = np.array([1.0, 0.0])
ox_w = np.array([0.0, 1.0])
T_REAC = np.array([111.643, 90.17])  # placeholders: CEA liquid data are single-temperature

gas = ct.Solution("gri30.yaml")

rows = []
for of in OF_GRID:
    w = reac.of_ratio_to_weights(ox_w, fuel_w, of)
    h_spec = propellant_state.reactant_enthalpy(reac, cea, w)  # J/kg of mixture at the inlet temperatures
    for pc in PC_BAR:
        solver.solve(soln, cea.HP, h_spec / cea.R, pc, w)
        assert soln.converged, (of, pc)
        cea_t = soln.T if hasattr(soln, "T") else soln.temperature
        cea_mw = soln.MW
        cea_gam = soln.gamma_s
        y = {"CH4": 1.0 / (1.0 + of), "O2": of / (1.0 + of)}
        # The cold reactant enthalpy is below the gas mixture's valid range, so
        # start from a hot TP equilibrium of the same elements, impose the
        # reactant enthalpy, and re-equilibrate at constant H and P.
        gas.TPY = 3000.0, pc * 1e5, y
        gas.equilibrate("TP")
        gas.HP = h_spec, pc * 1e5
        gas.equilibrate("HP")
        ct_t = gas.T
        ct_mw = gas.mean_molecular_weight
        ct_gam = gas.cp_mass / gas.cv_mass  # frozen ratio at equilibrium composition
        rows.append({
            "of": of, "pc_bar": pc, "h_reactants_J_per_kg": h_spec,
            "cantera": {"T": ct_t, "MW": ct_mw, "gamma_frozen": ct_gam},
            "cea": {"T": float(cea_t), "MW": float(cea_mw), "gamma_s": float(cea_gam)},
        })

out = {
    "description": "CH4(L)/O2(L) adiabatic HP chamber equilibrium; Cantera is the simulator table, CEA the check (C23).",
    "generator": "tools/combustion_table.py",
    "versions": {"cantera": ct.__version__, "cea": cea.lib_version() if callable(getattr(cea, "lib_version", None)) else str(getattr(cea, "lib_version", "")), "mechanism": "gri30.yaml"},
    "reactants": {"fuel": "CH4(L)", "oxidizer": "O2(L)", "status": "design",
                  "inlet_temperature_K": dict(zip(("fuel", "oxidizer"), propellant_state.inlet_temperatures())),
                  "note": "Liquid propellants at the inlet temperatures of data/vehicle.yaml (sub-cooled analogs of C99, ruling 19 §3.2; Raptor's own are not public); CEA liquid enthalpy at the normal boiling point shifted by the NIST-EOS liquid enthalpy change (tools/propellant_state.py)."},
    "of_source": "S3 (family O/F 3.6) on grid",
    "rows": rows,
}
with open(sys.argv[1], "w") as f:
    json.dump(out, f, indent=1)
worst_t = max(abs(r["cantera"]["T"] - r["cea"]["T"]) / r["cea"]["T"] for r in rows)
worst_mw = max(abs(r["cantera"]["MW"] - r["cea"]["MW"]) / r["cea"]["MW"] for r in rows)
r36 = [r for r in rows if r["of"] == 3.6 and r["pc_bar"] == 253.0][0]
print(f"{len(rows)} points; worst rel diff T {worst_t:.3e}, MW {worst_mw:.3e}")
print("O/F 3.6, 253 bar:", r36)
