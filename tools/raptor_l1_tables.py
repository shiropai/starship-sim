"""Property tables for the Raptor L1 0D network (checkpoint C25).

Usage: tools/.venv/bin/python -I tools/raptor_l1_tables.py \
           data/combustion/raptor_l1_tables.json core/src/raptor/l1_tables.rs

Three tables, all from published programs; no Raptor-specific numbers except
the inputs named below:
  * main chamber + nozzle: NASA CEA v3 rocket problem (infinite-area combustor,
    shifting equilibrium) for CH4(L)/O2(L). Stores ideal c* and vacuum thrust
    coefficient CF_vac = Isp_vac / c* at the nozzle area ratio of the 2019
    Raptor booster engine (FAA Appendix G p.2: "34.34:1"; Table 1 dimensions
    give 34.48 for the computational exit plane).
  * preburners: Cantera (gri30.yaml) adiabatic HP equilibrium of the same
    liquid reactants at off-stoichiometric O/F (ox-rich and fuel-rich), giving
    turbine-inlet T, cp, gamma, MW. Preburner O/F values are design parameters.
  * liquid densities: CoolProp NIST reference EOS, saturated liquid at the
    propellant inlet temperatures of data/vehicle.yaml.
Reactant state: liquid propellants at the inlet temperatures of
data/vehicle.yaml (sub-cooled analogs, supervisor ruling 19 §3.2), via
tools/propellant_state.py (CEA liquid data shifted by the NIST-EOS liquid
enthalpy change).
"""
import json
import math
import sys

import pathlib as _pl, sys as _sys
_sys.path.insert(0, str(_pl.Path(__file__).resolve().parent))
import propellant_state  # noqa: E402  (ruling 19 §3.2 inlet state)
import cantera as ct
import cea
import numpy as np

IN = 0.0254
THROAT_RADIUS_IN = 4.362     # FAA Appendix G, Table 1 (p.2)
EXIT_DIAMETER_IN = 51.226    # FAA Appendix G, Table 1 (p.2)
# Area ratio as stated in the report text (p.2, "34.34:1"). The Table 1
# dimensions give (25.613/4.362)^2 = 34.48; the report says its exit plane is a
# computational simplification, so the stated ratio is used.
EPS = 34.34
EPS_GEOM = (EXIT_DIAMETER_IN / 2.0 / THROAT_RADIUS_IN) ** 2

MAIN_OF = [3.0, 3.2, 3.4, 3.6, 3.8, 4.0, 4.2]          # 3.6 = S3 / FAA App. G
MAIN_PC_BAR = [100.0 + 25.0 * i for i in range(17)]    # 100 .. 500 bar
OPB_OF = [25.0, 30.0, 35.0, 40.0, 50.0, 60.0, 70.0, 80.0, 100.0, 130.0]  # ruling 2026-12-04: cover >= 25-100; to 130 for deep throttle (O/F 200 is too cold for a gas-phase equilibrium)
FPB_OF = [0.08, 0.10, 0.12, 0.15, 0.20, 0.25, 0.30, 0.35, 0.40, 0.45, 0.50, 0.60]  # ruling 2026-12-04: cover >= 0.15-0.6; down to 0.08 for deep throttle
PB_P_BAR = [100.0, 300.0, 500.0, 800.0, 1200.0, 1600.0, 2000.0, 2500.0]  # review 9 R9-1: room for intermediate solver iterates

reac = cea.Mixture(["CH4(L)", "O2(L)"])
prod = cea.Mixture(["CH4(L)", "O2(L)"], products_from_reactants=True)
rsolver = cea.RocketSolver(prod, reactants=reac)
rsol = cea.RocketSolution(rsolver)
FUEL_W = np.array([1.0, 0.0])
OX_W = np.array([0.0, 1.0])
T_REAC = np.array([111.643, 90.17])  # CEA liquid data are single-temperature


def reactant_h(of):
    w = reac.of_ratio_to_weights(OX_W, FUEL_W, of)
    return w, propellant_state.reactant_enthalpy(reac, cea, w)


main = []
for of in MAIN_OF:
    w, h = reactant_h(of)
    row = []
    for pc in MAIN_PC_BAR:
        rsolver.solve(rsol, w, pc, supar=[EPS], iac=True, hc=h / cea.R)
        assert rsol.converged, (of, pc)
        cstar = float(rsol.c_star[0])
        isp_vac = float(rsol.Isp_vacuum[-1])
        row.append({"of": of, "pc_bar": pc, "c_star": cstar, "cf_vac": isp_vac / cstar,
                    "t_chamber": float(rsol.T[0]), "eps_check": float(rsol.ae_at[-1])})
    main.append(row)

gas = ct.Solution("gri30.yaml")


def preburner(of, p_bar):
    # Equilibrate at a guess temperature first, then at the reactant enthalpy.
    # Very fuel-rich mixtures (O/F 0.15) do not converge from 1500 K; 800 K
    # works. The result does not depend on the start point (checked: the
    # O/F 0.25, 0.4, 60 points at 100–1600 bar agree to < 1e-7 K from both starts).
    _, h = reactant_h(of)
    for t0 in (1500.0, 800.0):
        try:
            gas.TPY = t0, p_bar * 1e5, {"CH4": 1.0 / (1.0 + of), "O2": of / (1.0 + of)}
            gas.equilibrate("TP")
            gas.HP = h, p_bar * 1e5
            gas.equilibrate("HP")
            break
        except ct.CanteraError:
            continue
    else:
        raise RuntimeError(f"preburner equilibrium failed at O/F {of}, {p_bar} bar")
    return {"of": of, "p_bar": p_bar, "T": gas.T, "cp": gas.cp_mass,
            "gamma": gas.cp_mass / gas.cv_mass, "MW": gas.mean_molecular_weight}


opb = [[preburner(of, p) for p in PB_P_BAR] for of in OPB_OF]
fpb = [[preburner(of, p) for p in PB_P_BAR] for of in FPB_OF]

dens = propellant_state.liquid_state()

out = {
    "description": "Raptor L1 property tables (C25): CEA rocket c*/CF_vac, Cantera preburner equilibria, Cantera liquid densities.",
    "generator": "tools/raptor_l1_tables.py",
    "versions": {"cantera": ct.__version__, "cea": str(cea.lib_version() if callable(getattr(cea, "lib_version", None)) else ""), "mechanism": "gri30.yaml"},
    "nozzle_area_ratio": EPS,
    "nozzle_source": "FAA Appendix G (Sierra Engineering report 2019-001b) p.2: 34.34:1 nozzle; Table 1 geometric ratio 34.48 (computational exit plane)", "eps_geometric": EPS_GEOM,
    "reactants": {"fuel": "CH4(L)", "oxidizer": "O2(L)", "status": "design",
                  "note": "Liquid propellants at the inlet temperatures of data/vehicle.yaml (sub-cooled analogs, ruling 19 §3.2); CEA liquid enthalpy shifted by the NIST-EOS liquid enthalpy change (tools/propellant_state.py)."},
    "main": main, "opb": opb, "fpb": fpb, "densities": dens,
}
with open(sys.argv[1], "w") as f:
    json.dump(out, f, indent=1)


def arr(vals):
    return "[" + ", ".join(repr(float(v)) for v in vals) + "]"


def grid(rows, key):
    return "[\n" + ",\n".join("    " + arr(r[key] for r in row) for row in rows) + ",\n]"


rs = f"""// @generated by tools/raptor_l1_tables.py — do not edit by hand.
// Sources: NASA CEA v3 rocket problem (main chamber, shifting equilibrium,
// infinite-area combustor) and Cantera {ct.__version__} gri30.yaml HP equilibrium
// (preburners); liquid densities from CoolProp (saturated liquid at the inlet temperature).
// Nozzle area ratio from FAA Appendix G p.2 (2019 Raptor booster engine).
// Reactants: CH4(L)/O2(L) at the inlet temperatures of data/vehicle.yaml (ruling 19 §3.2).

/// Nozzle area ratio of the 2019 booster engine as stated in FAA Appendix G p.2.
pub const EPS_2019: f64 = {EPS!r};
pub const MAIN_OF: [f64; {len(MAIN_OF)}] = {arr(MAIN_OF)};
pub const MAIN_PC_BAR: [f64; {len(MAIN_PC_BAR)}] = {arr(MAIN_PC_BAR)};
/// Ideal c* (m/s), indexed [of][pc].
pub const MAIN_CSTAR: [[f64; {len(MAIN_PC_BAR)}]; {len(MAIN_OF)}] = {grid(main, 'c_star')};
/// Ideal vacuum thrust coefficient at EPS_2019, indexed [of][pc].
pub const MAIN_CF_VAC: [[f64; {len(MAIN_PC_BAR)}]; {len(MAIN_OF)}] = {grid(main, 'cf_vac')};
/// Chamber temperature (K), indexed [of][pc].
pub const MAIN_T: [[f64; {len(MAIN_PC_BAR)}]; {len(MAIN_OF)}] = {grid(main, 't_chamber')};

pub const PB_P_BAR: [f64; {len(PB_P_BAR)}] = {arr(PB_P_BAR)};
pub const OPB_OF: [f64; {len(OPB_OF)}] = {arr(OPB_OF)};
pub const OPB_T: [[f64; {len(PB_P_BAR)}]; {len(OPB_OF)}] = {grid(opb, 'T')};
pub const OPB_CP: [[f64; {len(PB_P_BAR)}]; {len(OPB_OF)}] = {grid(opb, 'cp')};
pub const OPB_GAMMA: [[f64; {len(PB_P_BAR)}]; {len(OPB_OF)}] = {grid(opb, 'gamma')};
pub const FPB_OF: [f64; {len(FPB_OF)}] = {arr(FPB_OF)};
pub const FPB_T: [[f64; {len(PB_P_BAR)}]; {len(FPB_OF)}] = {grid(fpb, 'T')};
pub const FPB_CP: [[f64; {len(PB_P_BAR)}]; {len(FPB_OF)}] = {grid(fpb, 'cp')};
pub const FPB_GAMMA: [[f64; {len(PB_P_BAR)}]; {len(FPB_OF)}] = {grid(fpb, 'gamma')};

/// Saturated-liquid densities at the propellant inlet temperatures (kg/m^3).
pub const RHO_LOX: f64 = {dens['lox']!r};
pub const RHO_LCH4: f64 = {dens['lch4']!r};
"""
with open(sys.argv[2], "w") as f:
    f.write(rs)
r = main[MAIN_OF.index(3.6)][[i for i, p in enumerate(MAIN_PC_BAR) if p == 250.0][0]]
print(f"eps {EPS:.4f}; O/F 3.6, 250 bar: {r}")
print("densities", dens)
