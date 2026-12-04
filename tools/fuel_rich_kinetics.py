"""C75: finite-rate check of the fuel-rich preburner gas (report-only).

Usage: tools/.venv/bin/python -I tools/fuel_rich_kinetics.py data/reports/fuel_rich_kinetics.json

The L1 preburner tables (tools/raptor_l1_tables.py) use Cantera gri30 HP
equilibrium. This tool compares them with a finite-rate perfectly stirred
reactor (Cantera IdealGasReactor, gri30, constant pressure, residence time
tau) fed with the same reactants at the same total enthalpy as the liquid
propellants at their normal boiling points (CEA liquid enthalpies): the
inflow enters as 300 K gas and a wall heat loss removes exactly
mdot * (h_gas,300K - h_liquid), so the reactor energy balance equals that of
liquid feeds. The reactor starts from the equilibrium state (burning branch).
Cases where the reactor cannot hold a burning state (blow-out or integrator
failure) are reported as such.

Experimental reference: Soller et al., Astrium's LOX/LCH4 gas generator
development programme, EUCASS 2013, Table 1 p.2 (4.7-6.3 MPa, O/F 0.27-0.46)
and p.6: the measured hot-gas temperature level of the fuel-rich subscale gas
generator "matches quite well to the equilibrium calculation". The
comparison at 55 bar tests the kinetic model against that observation.
gri30 is validated for natural-gas combustion up to about 10 atm; at 55 and
1100 bar it is extrapolated.
"""
import json
import sys

import cantera as ct
import cea
import numpy as np

reac = cea.Mixture(["CH4(L)", "O2(L)"])
T_REAC = np.array([111.643, 90.17])


def h_liq(of):
    w = reac.of_ratio_to_weights(np.array([0.0, 1.0]), np.array([1.0, 0.0]), of)
    return reac.calc_property(cea.ENTHALPY, w, T_REAC)


def equilibrium(of, p):
    g = ct.Solution("gri30.yaml")
    h = h_liq(of)
    for t0 in (1500.0, 800.0):
        try:
            g.TPY = t0, p, {"CH4": 1 / (1 + of), "O2": of / (1 + of)}
            g.equilibrate("TP")
            g.HP = h, p
            g.equilibrate("HP")
            return g, h
        except ct.CanteraError:
            continue
    raise RuntimeError("equilibrium failed")


def psr(of, p, tau):
    ge, h = equilibrium(of, p)
    inlet = ct.Solution("gri30.yaml")
    inlet.TPY = 300.0, p, {"CH4": 1 / (1 + of), "O2": of / (1 + of)}
    q = inlet.enthalpy_mass - h
    g = ct.Solution("gri30.yaml")
    g.TPX = ge.T, p, ge.X
    r = ct.IdealGasReactor(g, energy="on")
    r.volume = 1.0
    mfc = ct.MassFlowController(ct.Reservoir(inlet), r, mdot=lambda t: r.mass / tau)
    ct.PressureController(r, ct.Reservoir(ct.Solution("gri30.yaml")), primary=mfc, K=1e-6)
    wall = ct.Wall(r, ct.Reservoir(ct.Solution("gri30.yaml")), A=1.0)
    wall.heat_flux = lambda t: r.mass / tau * q
    net = ct.ReactorNet([r])
    net.rtol = 1e-9
    net.advance(30 * tau)
    return ge, r.thermo


def main(out):
    rows = []
    for p_bar in (55.0, 1100.0):
        for of in (0.35, 0.40, 0.46):
            for tau in (3e-3, 1e-2, 3e-2):
                row = {"p_bar": p_bar, "of": of, "tau_s": tau}
                try:
                    ge, s = psr(of, p_bar * 1e5, tau)
                    if s.T < 500.0:
                        raise RuntimeError("blow-out")
                    row.update({"T_eq": round(ge.T, 1), "T_psr": round(s.T, 1), "dT": round(s.T - ge.T, 1),
                                "cp_rel": round(s.cp_mass / ge.cp_mass - 1, 3), "gamma_rel": round((s.cp / s.cv) / (ge.cp / ge.cv) - 1, 4)})
                except Exception:
                    row["psr"] = "no burning state (blow-out or integrator failure)"
                rows.append(row)
    rep = {"note": __doc__.strip().split("\n\n")[0] + " Report-only.", "cantera": ct.__version__, "mechanism": "gri30.yaml",
           "reference": "Soller et al., EUCASS 2013, p.2 Table 1 and p.6", "cases": rows}
    json.dump(rep, open(out, "w"), indent=1)
    open(out, "a").write("\n")


if __name__ == "__main__":
    main(sys.argv[1])
