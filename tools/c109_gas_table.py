r"""Gas of methane and oxygen from 0.1 to 100 bar, for the start and shutdown of an
engine (C109; ruling 126, section 2, points 5 and 7). Below the 100 bar at which the
tables of the steady engine (tools/raptor_l1_tables.py) begin.

Usage: tools/.venv/bin/python -I tools/c109_gas_table.py \
           data/combustion/raptor_l1_tables.json data/combustion/low_pressure_gas.json

Energies are ABSOLUTE: they hold the enthalpy of formation (elements at 298.15 K are
0), so lighting a mixture changes its composition and not its energy, and no heat may
be added. Energy and enthalpy in J/kg, R = p ÷ (ρ T) in J/(kg K).
  * burnt: equilibrium of the gases of C, H and O in NASA's polynomials (200 to
    6000 K, the data of CEA; Cantera's nasa_gas.yaml), against the mass fraction of
    oxygen, the pressure and the temperature. None where water would condense. `soot`
    counts the nodes where graphite would form: the gas there has too much carbon.
  * unburnt: the two gases, mixed and not reacting; the energy of a mixture is the
    sum over the mass fractions, exactly, at every pressure.
  * feed: enthalpy of the liquids at the inlet (tools/propellant_state.py).
Ideal gas: `unburnt.density_error` compares the two cold gases with NIST's equations.
Not in here: how fast a mixture lights or burns, soot, liquid drops. Real fuel-rich
gas is not in equilibrium (docs/findings on the fuel-rich preburner).
"""
import json
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import propellant_state  # noqa: E402
import cantera as ct
import cea
import numpy as np
from CoolProp.CoolProp import PhaseSI, PropsSI

STOICHIOMETRIC = 2 * 31.998 / 16.043
OF = [0.0, 0.08, 0.15, 0.2, 0.25, 0.32, 0.4, 0.5, 0.6, 0.8, 1.0, 1.25, 1.5, 1.75, 2.0, 2.3, 2.6, 2.8, 3.0, 3.2, 3.4, 3.55, 3.7, 3.85, STOICHIOMETRIC, 4.15, 4.3, 4.8, 5.6, 7.0, 9.0, 12.0, 18.0, 25.0, 40.0, 70.0, 130.0, math.inf]
P_BAR = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0]
T_K = [300.0 + 100.0 * i for i in range(38)]          # 300 to 4000
COLD_T = [200.0 + 50.0 * i for i in range(17)]        # 200 to 1000
# What the walls and the pumps may add to the liquids before they burn 【本專案自訂】:
# only where the table's error is listed, not a limit of the table.
SPARE = 1e6
FUEL, OX = 'CH4', 'O2'


def fraction(of):
    """Mass fraction of oxygen."""
    return 1.0 if math.isinf(of) else of / (1.0 + of)


def species(file, keep):
    return [s for s in ct.Species.list_from_file(file) if keep(s)]


GAS = ct.Solution(thermo='ideal-gas', species=species('nasa_gas.yaml', lambda s: s.charge == 0 and set(s.composition) <= set('CHO') and s.name != 'Jet-A(g)'))
GRAPHITE = species('nasa_condensed.yaml', lambda s: s.name == 'C(gr)')[0].thermo


def mix(z):
    return {FUEL: 1.0 - z, OX: z}


def settle(z, p, t):
    """The gas at equilibrium; from a hot start where the direct one fails."""
    for start in (t, 1500.0, 3000.0):
        try:
            GAS.TPY = start, p, mix(z)
            GAS.equilibrate('TP')
            GAS.TP = t, p
            GAS.equilibrate('TP')
            return
        except ct.CanteraError:
            continue
    raise RuntimeError(f'no equilibrium at oxygen {z}, {p} Pa, {t} K')


def condenses(p, t):
    share = GAS['H2O'].X[0] * p
    return t < 647.0 and share > PropsSI('P', 'T', t, 'Q', 0, 'Water')


def makes_soot():
    """Whether graphite is more stable than the carbon of 2 CO = C + CO2."""
    co, co2 = (GAS[n].chemical_potentials[0] for n in ('CO', 'CO2'))
    return 2 * co - co2 > GRAPHITE.h(GAS.T) - GAS.T * GRAPHITE.s(GAS.T)


def node(z, p, t):
    """[energy, R, frozen γ] and whether soot would form; None where water condenses."""
    settle(z, p, t)
    if condenses(p, t):
        return None, False
    soot = 0.0 < z < 1.0 and GAS['CO'].X[0] > 1e-30 and makes_soot()
    return [GAS.int_energy_mass, ct.gas_constant / GAS.mean_molecular_weight, GAS.cp_mass / GAS.cv_mass], bool(soot)


def cold():
    out = {}
    for name in (FUEL, OX):
        rows = []
        for t in COLD_T:
            GAS.TPY = t, 1e5, {name: 1.0}
            rows.append([GAS.int_energy_mass, ct.gas_constant / GAS.mean_molecular_weight, GAS.cp_mass / GAS.cv_mass])
        out[name] = rows
    return out


def density_error():
    """Largest |ideal density ÷ real - 1| of the two gases per pressure and temperature; None for a liquid."""
    def one(fluid, p, t):
        if PhaseSI('T', t, 'P', p, fluid) in ('liquid',):
            return math.inf
        return abs(p / (PropsSI('GAS_CONSTANT', fluid) / PropsSI('M', fluid) * t) / PropsSI('D', 'T', t, 'P', p, fluid) - 1.0)
    grid = [[max(one(f, p * 1e5, t) for f in ('Methane', 'Oxygen')) for t in COLD_T if t <= 600.0] for p in P_BAR]
    return [[None if math.isinf(x) else x for x in row] for row in grid]


REAC = cea.Mixture(['CH4(L)', 'O2(L)'])


LIQUIDS = [float(propellant_state.reactant_enthalpy(REAC, cea, np.array(w))) for w in ([1.0, 0.0], [0.0, 1.0])]


def feed(z):
    """Enthalpy of the liquids at the inlet temperatures, methane and oxygen."""
    return (1.0 - z) * LIQUIDS[0] + z * LIQUIDS[1]


class Table:
    """What a program would read: linear in oxygen, log pressure and temperature."""

    def __init__(self, burnt):
        self.z, self.logp, self.t, self.v = [fraction(o) for o in OF], [math.log(p) for p in P_BAR], T_K, burnt

    @staticmethod
    def cell(axis, x):
        if not axis[0] <= x <= axis[-1] + 1e-12:
            raise ValueError(f'{x} outside {axis[0]} to {axis[-1]}')
        i = min(max(int(np.searchsorted(axis, x, side='right')) - 1, 0), len(axis) - 2)
        return i, min((x - axis[i]) / (axis[i + 1] - axis[i]), 1.0)

    def at(self, z, p_bar, t):
        places = [self.cell(a, x) for a, x in ((self.z, z), (self.logp, math.log(p_bar)), (self.t, t))]
        out = np.zeros(3)
        for corner in range(8):
            index, weight = [], 1.0
            for d, (i, f) in enumerate(places):
                up = corner >> d & 1
                index.append(i + up)
                weight *= f if up else 1.0 - f
            if weight == 0.0:
                continue
            value = self.v[index[0]][index[1]][index[2]]
            if value is None:
                raise ValueError('water condenses')
            out += weight * np.array(value)
        return out

    def flame(self, z, p_bar, h):
        """Temperature at which u + R T is the enthalpy h."""
        def total(t):
            v = self.at(z, p_bar, t)
            return v[0] + v[1] * t

        def dry(t):
            try:
                return total(t) is not None
            except ValueError:
                return False
        low, high = next(t for t in self.t if dry(t)), self.t[-1]
        if not total(low) <= h <= total(high):
            return None
        for _ in range(60):
            mid = 0.5 * (low + high)
            low, high = (mid, high) if total(mid) < h else (low, mid)
        return 0.5 * (low + high)


def direct_flame(z, p, h):
    settle(z, p, 2500.0 if 0.6 < z < 0.95 else 900.0)
    GAS.HP = h, p
    GAS.equilibrate('HP')
    return GAS.T


def cea_flame(of, p_bar):
    prod = cea.Mixture(['CH4(L)', 'O2(L)'], products_from_reactants=True)
    solver = cea.EqSolver(prod, reactants=REAC)
    soln = cea.EqSolution(solver)
    z = fraction(of)
    solver.solve(soln, cea.HP, feed(z) / cea.R, p_bar, np.array([1.0 - z, z]))
    return float(soln.T) if soln.converged else None


def join(table, steady):
    """Flame temperature at 100 bar against the tables of the steady engine."""
    old = json.loads(pathlib.Path(steady).read_text())
    rows = []
    for name, key, pressure in (('main', 't_chamber', 'pc_bar'), ('opb', 'T', 'p_bar'), ('fpb', 'T', 'p_bar')):
        for line in old[name]:
            first = next(r for r in line if r[pressure] == 100.0)
            t = table.flame(fraction(first['of']), 100.0, feed(fraction(first['of'])))
            rows.append({'table': name, 'of': first['of'], 'steady_K': first[key], 'this_K': t, 'difference_K': None if t is None else t - first[key]})
    return rows


def between(table, spare):
    """Largest error of the table halfway between nodes, against the equilibrium itself,
    where the enthalpy is at most `spare` J/kg above that of the liquids fed."""
    worst = {'energy_as_temperature_K': [0.0], 'R_relative': [0.0]}
    for a, b in zip(OF, OF[1:]):
        z = 0.5 * (fraction(a) + fraction(b))
        for p, q in list(zip(P_BAR, P_BAR[1:]))[::2]:
            pressure = math.sqrt(p * q)
            for t in [0.5 * (a + b) for a, b in zip(T_K, T_K[1:])][1::2]:
                v, _ = node(z, pressure * 1e5, t)
                try:
                    w = table.at(z, pressure, t)
                except ValueError:
                    continue
                if v is None or v[0] + v[1] * t > feed(z) + spare:
                    continue
                # the energy per kelvin of the gas as its composition follows
                rise = table.at(z, pressure, t + 40.0)[0] - table.at(z, pressure, t - 40.0)[0]
                for k, e in (('energy_as_temperature_K', abs(w[0] - v[0]) * 80.0 / rise), ('R_relative', abs(w[1] / v[1] - 1.0))):
                    if e > worst[k][0]:
                        worst[k] = [e, {'oxygen': z, 'p_bar': pressure, 'T': t}]
    return worst


def main(steady, path):
    burnt, soot, wet = [], 0, 0
    for of in OF:
        block = [[node(fraction(of), p * 1e5, t) for t in T_K] for p in P_BAR]
        soot += sum(s for row in block for _, s in row)
        wet += sum(v is None for row in block for v, _ in row)
        burnt.append([[v for v, _ in row] for row in block])
    table = Table(burnt)
    spots = [(of, p) for of in (0.4, 1.0, 2.6, 3.6, 5.6, 25.0, 60.0) for p in (0.1, 1.0, 10.0, 100.0)]
    flames = []
    for of, p in spots:
        z = fraction(of)
        flames.append({'of': of, 'p_bar': p, 'table_K': table.flame(z, p, feed(z)), 'equilibrium_K': direct_flame(z, p * 1e5, feed(z)), 'cea_K': cea_flame(of, p)})
    out = {
        'description': 'Methane and oxygen gas, 0.1 to 100 bar, absolute energies (C109; ruling 126). Ideal gas; simulated, no engine data.',
        'generator': 'tools/c109_gas_table.py',
        'versions': {'cantera': ct.__version__, 'species': 'nasa_gas.yaml, C-H-O', 'cea': str(cea.lib_version()) if callable(getattr(cea, 'lib_version', None)) else ''},
        'columns': ['energy_J_per_kg', 'R_J_per_kg_K', 'gamma_frozen'],
        'burnt': {'oxygen_mass_fraction': [fraction(o) for o in OF], 'p_bar': P_BAR, 'T_K': T_K, 'values': burnt, 'nodes_where_water_condenses': wet, 'nodes_where_graphite_would_form': soot},
        'unburnt': {'T_K': COLD_T, **cold(), 'density_error': {'p_bar': P_BAR, 'T_K': [t for t in COLD_T if t <= 600.0], 'values': density_error()}},
        'feed_enthalpy_J_per_kg': {FUEL: feed(0.0), OX: feed(1.0)},
        'checks': {'halfway_between_nodes': {'above_the_liquids_by_at_most_J_per_kg': SPARE, 'worst': between(table, SPARE), 'worst_of_the_whole_table': between(table, math.inf)}, 'flame_temperatures': flames, 'at_100_bar_against_the_steady_tables': join(table, steady)},
    }
    pathlib.Path(path).write_text(json.dumps(out) + '\n')
    print('nodes', len(OF) * len(P_BAR) * len(T_K), 'wet', wet, 'soot', soot)
    print(json.dumps(out['checks']['halfway_between_nodes']))
    for r in flames + out['checks']['at_100_bar_against_the_steady_tables']:
        print(r)
    print('density error', [[None if x is None else round(x, 3) for x in row] for row in out['unburnt']['density_error']['values']])


if __name__ == '__main__':
    main(*sys.argv[1:])
