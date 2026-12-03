"""Review 4 R4-1(2): sensitivity of ideal c* to the propellant inlet temperature.

Usage: tools/.venv/bin/python -I tools/subcooling_cstar.py data/reports/subcooling_cstar.json

Raptor's propellant inlet temperatures are not public (the propellants are
sub-cooled / densified). The C23 table uses the normal boiling points. This
script brackets every possible sub-cooling: from the normal boiling point
down to 1 K above the triple point, for both propellants together (the
coldest liquids physically possible at ~1 atm saturation).

Liquid enthalpy change: CoolProp reference equations of state (NIST-quality;
methane: Setzmann & Wagner 1991, oxygen: Schmidt & Wagner 1985), saturated
liquid. Chamber: Cantera GRI-Mech 3.0 HP equilibrium at the 2019 FAA point
(253 bar, O/F 3.60), as in tools/combustion_table.py. Ideal c* from the
chamber state with the frozen gamma: c* = sqrt(gamma R T) / (gamma *
(2/(gamma+1))^((gamma+1)/(2(gamma-1)))).
"""
import json
import sys

import cantera as ct
import cea
import numpy as np
from CoolProp.CoolProp import PropsSI

OF, PC_BAR = 3.6, 253.0
reac = cea.Mixture(["CH4(L)", "O2(L)"])
w = reac.of_ratio_to_weights(np.array([0.0, 1.0]), np.array([1.0, 0.0]), OF)
h_nbp = reac.calc_property(cea.ENTHALPY, w, np.array([111.643, 90.17]))  # same as C23
y_f, y_o = 1.0 / (1.0 + OF), OF / (1.0 + OF)


def dh(fluid):
    t_nbp = PropsSI("T", "P", 101325.0, "Q", 0, fluid)
    t_cold = PropsSI("Ttriple", fluid) + 1.0
    d = PropsSI("H", "T", t_nbp, "Q", 0, fluid) - PropsSI("H", "T", t_cold, "Q", 0, fluid)
    rho = (PropsSI("D", "T", t_nbp, "Q", 0, fluid), PropsSI("D", "T", t_cold, "Q", 0, fluid))
    return t_nbp, t_cold, d, rho


def cstar(h):
    gas = ct.Solution("gri30.yaml")
    gas.TPY = 3000.0, PC_BAR * 1e5, {"CH4": y_f, "O2": y_o}
    gas.equilibrate("TP")
    gas.HP = h, PC_BAR * 1e5
    gas.equilibrate("HP")
    g = gas.cp_mass / gas.cv_mass
    r = ct.gas_constant / gas.mean_molecular_weight
    return np.sqrt(g * r * gas.T) / (g * (2 / (g + 1)) ** ((g + 1) / (2 * (g - 1)))), gas.T


f = dh("Methane")
o = dh("Oxygen")
h_cold = h_nbp - (y_f * f[2] + y_o * o[2])
c0, t0 = cstar(h_nbp)
c1, t1 = cstar(h_cold)
out = {
    "description": "Ideal c* change from normal-boiling-point to triple-point+1 K propellants (review 4 R4-1(2)).",
    "generator": "tools/subcooling_cstar.py",
    "point": {"of": OF, "pc_bar": PC_BAR},
    "methane": {"T_nbp": f[0], "T_cold": f[1], "dh_J_per_kg": f[2], "rho_nbp": f[3][0], "rho_cold": f[3][1]},
    "oxygen": {"T_nbp": o[0], "T_cold": o[1], "dh_J_per_kg": o[2], "rho_nbp": o[3][0], "rho_cold": o[3][1]},
    "cstar_nbp": c0, "cstar_cold": c1, "T_nbp": t0, "T_cold": t1,
    "cstar_relative_change": (c1 - c0) / c0,
}
with open(sys.argv[1], "w") as fh:
    json.dump(out, fh, indent=1)
print(json.dumps(out, indent=1))
