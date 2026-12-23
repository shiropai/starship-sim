"""Table of equilibrium air for the turbulent heating of the barrel (C76 part 3,
ruling 42): enthalpy, density and viscosity over temperature and pressure.

    tools/.venv/bin/python tools/equilibrium_air_table.py data/reference/c76/equilibrium_air.csv

NASA CEA v3 (tools/requirements.txt), the same air and transport properties as
tools/fay_riddell_compare.py: N2/O2/Ar 0.78084/0.209476/0.00934 (US1976 table 3,
CO2 left out), neutral species, ions left out. Enthalpy counted from 0 K:
CEA's zero is the elements at 298.15 K, so H(298.15) - H(0) is added, from the
CODATA key values N2 8.670, O2 8.683, Ar 6.197 kJ/mol.
The rows are bilinear in T and log10 p; the largest differences from CEA half way
between the nodes are written in the header.
"""
import sys

import cea
import numpy as np

MOLES = np.array([0.78084, 0.209476, 0.00934])
MOLAR_MASS = np.array([28.0134, 31.9988, 39.948]) / 1e3  # kg/mol, US1976 table 3
H298 = float(MOLES @ np.array([8670.0, 8683.0, 6197.0]) / (MOLES @ MOLAR_MASS))  # J/kg
TEMPERATURES = list(range(200, 10001, 100))
LOG_P = [round(-1 + 0.25 * k, 2) for k in range(33)]  # 0.1 Pa to 10 MPa

names = ["N2", "O2", "Ar"]
reac = cea.Mixture(names)
solver = cea.EqSolver(cea.Mixture(names, products_from_reactants=True), reactants=reac, transport=True)
sol = cea.EqSolution(solver)
weights = reac.moles_to_weights(MOLES)


def state(t, log_p):
    """[enthalpy J/kg, log10(density / pressure), log10(viscosity Pa s)]"""
    solver.solve(sol, cea.TP, float(t), 10.0**log_p / 1e5, weights)
    if not sol.converged:
        raise RuntimeError(f"CEA did not converge at {t} K, 10^{log_p} Pa")
    return np.array([sol.enthalpy * 1e3 + H298, np.log10(sol.density / 10.0**log_p), np.log10(sol.viscosity * 1e-4)])


grid = np.array([[state(t, p) for p in LOG_P] for t in TEMPERATURES])
worst = np.zeros(3)
for i in range(len(TEMPERATURES) - 1):
    for j in range(len(LOG_P) - 1):
        exact = state(0.5 * (TEMPERATURES[i] + TEMPERATURES[i + 1]), 0.5 * (LOG_P[j] + LOG_P[j + 1]))
        d = 0.25 * (grid[i, j] + grid[i + 1, j] + grid[i, j + 1] + grid[i + 1, j + 1]) - exact
        worst = np.maximum(worst, np.abs([d[0] / exact[0], 10 ** d[1] - 1, 10 ** d[2] - 1]))

with open(sys.argv[1], "w") as f:
    f.write("# Equilibrium air, NASA CEA v3 (cea==3.3.4, Apache-2.0). Written by tools/equilibrium_air_table.py.\n")
    f.write("# Enthalpy from 0 K. Neutral species only. Bilinear in T and log10 p.\n")
    f.write("# Largest interpolation errors: enthalpy %.2f %%, density %.2f %%, viscosity %.2f %%\n" % tuple(100 * worst))
    f.write("temperature_K,log10_pressure_Pa,enthalpy_J_kg,log10_density_over_pressure,log10_viscosity_Pa_s\n")
    for t, row in zip(TEMPERATURES, grid):
        for p, (h, d, m) in zip(LOG_P, row):
            f.write(f"{t},{p},{h:.0f},{d:.5f},{m:.5f}\n")
print("errors %", 100 * worst, "H298", H298)
