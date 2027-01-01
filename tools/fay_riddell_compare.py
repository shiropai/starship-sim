"""C17 report: Sutton–Graves vs Fay–Riddell stagnation-point heating in air.

Usage: tools/.venv/bin/python -I tools/fay_riddell_compare.py data/reports/stagnation_heating.json

Freestream: US1976 rows transcribed in data/reference/us1976_table1.yaml
(60, 70, 80 km). Velocities 5–7 km/s, nose radius 1 m, wall 1000 K: test inputs.
Shock and stagnation states: NASA CEA v3 equilibrium air with CEA transport
properties (neutral species; ions omitted — the CEA ionised-air build crashed
here, and ionisation is below ~1 % at these conditions). N2/O2/Ar mole
fractions 0.78084/0.209476/0.00934 from US1976 Table 3.
Sutton–Graves: q = K √(p_s/R_n) (h_s − h_w), K = 0.1113 kg/(s·m^1.5·atm^0.5)
for air (NASA TR R-376, Table II, computer result). Fay–Riddell (equilibrium,
Le = 1): q = 0.763 Pr^−0.6 (ρ_w μ_w)^0.1 (ρ_s μ_s)^0.4 √(du/dx) (h_s − h_w),
Newtonian du/dx = (1/R_n) √(2 (p_s − p∞)/ρ_s), Pr evaluated at the wall.
Enthalpies in the report count from 0 K, as in tools/equilibrium_air_table.py:
CEA's zero is the elements at 298.15 K, so H(298.15) − H(0) is added (CODATA key
values, N2 8.670, O2 8.683, Ar 6.197 kJ/mol). The heat fluxes hold differences of
enthalpy only and do not depend on the zero.
The comparison is informational (spec C17: differences go into a report).
"""
import json
import re
import sys

import cea
import numpy as np

K_AIR = 0.1113
ATM = 101325.0
RN = 1.0
TW = 1000.0
MOLES = np.array([0.78084, 0.209476, 0.00934])
MOLAR_MASS = np.array([28.0134, 31.9988, 39.948]) / 1e3  # kg/mol, US1976 table 3
H298 = float(MOLES @ np.array([8670.0, 8683.0, 6197.0]) / (MOLES @ MOLAR_MASS))  # J/kg

rows = {}
for line in open("data/reference/us1976_table1.yaml"):
    m = re.search(r"z:\s*(\d+),\s*t:\s*([\d.]+),\s*p_mb:\s*([\d.e+-]+),\s*rho:\s*([\d.e+-]+)", line)
    if m:
        rows[int(m.group(1))] = (float(m.group(2)), float(m.group(3)) * 100.0, float(m.group(4)))

reac = cea.Mixture(["N2", "O2", "Ar"])
prod = cea.Mixture(["N2", "O2", "Ar"], products_from_reactants=True)
solver = cea.EqSolver(prod, reactants=reac, transport=True)
sol = cea.EqSolution(solver)
W = reac.moles_to_weights(MOLES)


class St:
    pass


def state(kind, a, p_pa):
    """kind TP: a = T [K]; HP: a = h [J/kg]; SP: a = s [J/kg/K]. Returns SI state."""
    v = a if kind == "TP" else a / cea.R
    solver.solve(sol, {"TP": cea.TP, "HP": cea.HP, "SP": cea.SP}[kind], v, p_pa / 1e5, W)
    assert sol.converged, (kind, a, p_pa)
    o = St()
    o.T, o.rho, o.h, o.s = sol.T, sol.density, sol.enthalpy * 1e3, sol.entropy * 1e3
    o.mu = sol.viscosity * 1e-4  # millipoise → Pa·s
    o.k = sol.conductivity_fr * 1e-1 if sol.conductivity_fr is not None else None  # mW/cm-K → W/m-K
    o.cp = sol.cp_fr * 1e3
    return o


cases = []
for z in (60000, 70000, 80000):
    t1, p1, rho1 = rows[z]
    h1 = state("TP", t1, p1).h
    for u1 in (5000.0, 6000.0, 7000.0):
        eps = 0.1
        for _ in range(200):  # Rankine–Hugoniot with equilibrium air
            p2 = p1 + rho1 * u1 * u1 * (1 - eps)
            h2 = h1 + 0.5 * u1 * u1 * (1 - eps * eps)
            new = rho1 / state("HP", h2, p2).rho
            if abs(new - eps) < 1e-12:
                break
            eps = 0.5 * (eps + new)
        s2 = state("HP", h2, p2).s
        u2 = u1 * eps
        hs = h2 + 0.5 * u2 * u2
        lo, hi = p2, 2.0 * p2  # isentropic equilibrium compression to h = hs
        for _ in range(100):
            mid = 0.5 * (lo + hi)
            if state("SP", s2, mid).h < hs:
                lo = mid
            else:
                hi = mid
        ps = 0.5 * (lo + hi)
        st = state("SP", s2, ps)
        wl = state("TP", TW, ps)
        pr_w = wl.cp * wl.mu / wl.k
        dudx = (2.0 * (ps - p1) / st.rho) ** 0.5 / RN
        q_fr = 0.763 * pr_w ** -0.6 * (wl.rho * wl.mu) ** 0.1 * (st.rho * st.mu) ** 0.4 * dudx ** 0.5 * (hs - wl.h)
        q_sg = K_AIR * (ps / ATM / RN) ** 0.5 * (hs - wl.h)
        cases.append({"altitude_m": z, "velocity_m_s": u1, "p_stag_pa": ps, "T_stag_K": st.T, "h_stag_J_kg": hs + H298, "h_wall_J_kg": wl.h + H298,
                      "q_sutton_graves_W_m2": q_sg, "q_fay_riddell_W_m2": q_fr, "ratio_sg_over_fr": q_sg / q_fr})
        print(z, u1, f"Ts {st.T:.0f} K  Pr_w {pr_w:.3f}  SG {q_sg/1e4:.1f} W/cm2  FR {q_fr/1e4:.1f} W/cm2  ratio {q_sg/q_fr:.3f}")

json.dump({"generator": "tools/fay_riddell_compare.py", "nose_radius_m": RN, "wall_temperature_K": TW,
           "k_air": K_AIR, "enthalpy_zero_K": 0.0, "cases": cases}, open(sys.argv[1], "w"), indent=1)
