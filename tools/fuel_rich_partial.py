"""C75 / supervisor ruling 11 L-1: fuel-rich preburner gas with incomplete
reaction, report-only.

Usage: tools/.venv/bin/python -I tools/fuel_rich_partial.py data/reports/fuel_rich_partial_tables.json

For every point of the L1 fuel-rich table (FPB O/F x pressure, same grid as
tools/raptor_l1_tables.py) and for temperature factors 0.93 and 0.76 (the
range read from the Astrium LOX/CH4 gas generator, EUCASS 2013 Fig. 8): an
adiabatic, frozen mixture of the HP-equilibrium products (mass fraction
1 - b) and unreacted propellant (CH4 + O2 at the same O/F, mass fraction b)
with the total enthalpy of the liquid feeds (CEA liquids at their normal
boiling points, as in the tables) is formed, and b is found by bisection so
that the mixture temperature equals factor x T_equilibrium. Energy and mass
are conserved by construction; the mixture's cp, gamma and molecular weight
follow from its composition (Cantera gri30 ideal gas, no further reaction).
"""
import json
import sys

import pathlib as _pl, sys as _sys
_sys.path.insert(0, str(_pl.Path(__file__).resolve().parent))
import propellant_state  # noqa: E402  (ruling 19 §3.2 inlet state)
import cantera as ct
import cea
import numpy as np

FPB_OF = [0.08, 0.10, 0.12, 0.15, 0.20, 0.25, 0.30, 0.35, 0.40, 0.45, 0.50, 0.60]
PB_P_BAR = [100.0, 300.0, 500.0, 800.0, 1200.0, 1600.0, 2000.0, 2500.0]
FACTORS = [0.93, 0.76]
reac = cea.Mixture(["CH4(L)", "O2(L)"])
T_REAC = np.array([111.643, 90.17])


def h_liq(of):
    w = reac.of_ratio_to_weights(np.array([0.0, 1.0]), np.array([1.0, 0.0]), of)
    return propellant_state.reactant_enthalpy(reac, cea, w)


def point(of, p_bar, factor):
    p = p_bar * 1e5
    h = h_liq(of)
    g = ct.Solution("gri30.yaml")
    for t0 in (1500.0, 800.0):
        try:
            g.TPY = t0, p, {"CH4": 1 / (1 + of), "O2": of / (1 + of)}
            g.equilibrate("TP")
            g.HP = h, p
            g.equilibrate("HP")
            break
        except ct.CanteraError:
            continue
    t_eq, y_eq = g.T, g.Y.copy()
    m = ct.Solution("gri30.yaml")
    m.TPY = 300.0, p, {"CH4": 1 / (1 + of), "O2": of / (1 + of)}
    y_r = m.Y.copy()

    def temp(b):
        m.HPY = h, p, (1 - b) * y_eq + b * y_r
        return m.T

    target = factor * t_eq
    lo, hi = 0.0, 1.0
    try:
        if temp(hi) > target:
            return None
    except ct.CanteraError:
        pass
    for _ in range(60):
        mid = 0.5 * (lo + hi)
        try:
            t = temp(mid)
        except ct.CanteraError:
            hi = mid
            continue
        if t > target:
            lo = mid
        else:
            hi = mid
    temp(lo)
    return {"T": m.T, "cp": m.cp_mass, "gamma": m.cp_mass / m.cv_mass, "MW": m.mean_molecular_weight, "unreacted": lo}


def main(out):
    res = {"note": __doc__.strip().split("\n\n")[1].replace("\n", " "), "fpb_of": FPB_OF, "pb_p_bar": PB_P_BAR, "cantera": ct.__version__, "tables": {}}
    for f in FACTORS:
        rows = [[point(of, pb, f) for pb in PB_P_BAR] for of in FPB_OF]
        res["tables"][str(f)] = {k: [[(r[k] if r else None) for r in row] for row in rows] for k in ("T", "cp", "gamma", "MW", "unreacted")}
    json.dump(res, open(out, "w"), indent=1)
    open(out, "a").write("\n")


if __name__ == "__main__":
    main(sys.argv[1])
