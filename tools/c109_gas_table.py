r"""Gas of methane and oxygen from 0.1 to 2,500 bar, for the start and shutdown of an
engine (C109; rulings 126 and 141). One table for the whole way, so that a program
never changes from one table to another; the tables of the steady engine
(tools/raptor_l1_tables.py) begin at 100 bar and hold no energy.

Usage: tools/.venv/bin/python -I tools/c109_gas_table.py \
           data/combustion/raptor_l1_tables.json data/combustion/low_pressure_gas.json

Energies are ABSOLUTE: they hold the enthalpy of formation (elements at 298.15 K are
0), so lighting a mixture changes its composition and not its energy, and no heat may
be added. Energy and enthalpy in J/kg, R = p ÷ (ρ T) in J/(kg K).
  * burnt: equilibrium of the gases of C, H and O in NASA's polynomials (200 to
    6000 K, the data of CEA; Cantera's nasa_gas.yaml), against the mass fraction of
    oxygen, the pressure and the temperature. Where water condenses, liquid water is
    in it: so much that the vapour left has the saturation pressure of water (IAPWS,
    from CoolProp). The energy is then that of gas and liquid together, R is
    p V ÷ (m T) of both, γ that of the gas alone, and the last column the mass
    fraction of the liquid. The table begins at the triple point, 273.16 K: no ice.
    `soot` counts the nodes where graphite would form: the gas there has too much
    carbon.
  * unburnt: the two gases, mixed and not reacting; the energy of a mixture is the
    sum over the mass fractions, exactly, at every pressure.
  * feed: enthalpy of the liquids at the inlet (tools/propellant_state.py).
Ideal gas, also next to the liquid: `unburnt.density_error` compares the two cold gases
with NIST's equations up to 600 bar. Close to the critical point of water (647 K,
221 bar) this is no more than a rough picture. The liquid is taken as incompressible.
Not in here: how fast a mixture lights, burns or condenses, soot, drops. Real fuel-rich
gas is not in equilibrium (docs/findings on the fuel-rich preburner).
"""
import functools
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
OF = [0.0, 0.08, 0.15, 0.2, 0.25, 0.32, 0.4, 0.5, 0.6, 0.8, 0.9, 1.0, 1.12, 1.25, 1.37, 1.5, 1.75, 2.0, 2.3, 2.6, 2.8, 3.0, 3.2, 3.4, 3.55, 3.7, 3.85, STOICHIOMETRIC, 4.15, 4.3, 4.8, 5.6, 7.0, 9.0, 12.0, 18.0, 25.0, 40.0, 55.0, 70.0, 80.0, 92.0, 110.0, 130.0, math.inf]
P_BAR = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 350.0, 600.0, 1000.0, 1600.0, 2500.0]
TRIPLE_K = 273.16                                     # of water
T_K = [TRIPLE_K] + [300.0 + 25.0 * i for i in range(16)] + [700.0 + 100.0 * i for i in range(34)]  # to 4000
COLD_T = [200.0 + 50.0 * i for i in range(17)]        # 200 to 1000
# What the walls and the pumps may add to the liquids before they burn 【本專案自訂】:
# only where the table's error is listed, not a limit of the table.
SPARE = 1e6
COLD_P_MAX = 600.0      # bar; NIST's equation of oxygen ends at 820
FUEL, OX = 'CH4', 'O2'


def fraction(of):
    """Mass fraction of oxygen."""
    return 1.0 if math.isinf(of) else of / (1.0 + of)


def species(file, keep):
    return [s for s in ct.Species.list_from_file(file) if keep(s)]


GAS = ct.Solution(thermo='ideal-gas', species=species('nasa_gas.yaml', lambda s: s.charge == 0 and set(s.composition) <= set('CHO') and s.name != 'Jet-A(g)'))
GRAPHITE = species('nasa_condensed.yaml', lambda s: s.name == 'C(gr)')[0].thermo


MOLAR = {n: GAS[n].molecular_weights[0] for n in (FUEL, OX, 'H2O')}   # kg/kmol


def mix(z):
    """Moles of the two in one kilogram."""
    return {FUEL: (1.0 - z) / MOLAR[FUEL], OX: z / MOLAR[OX]}


# Relative end of the equilibrium: far below the 1e-9 of the recomputation (ruling 144).
EQUILIBRIUM = 1e-13


def settle(moles, p, t):
    """The gas at equilibrium; from a hot start where the direct one fails."""
    for start in (t, 1500.0, 3000.0):
        try:
            GAS.TPX = start, p, moles
            GAS.equilibrate('TP', rtol=EQUILIBRIUM)
            if start != t:
                GAS.TP = t, p
                GAS.equilibrate('TP', rtol=EQUILIBRIUM)
            return
        except ct.CanteraError:
            continue
    raise RuntimeError(f'no equilibrium of {moles}, {p} Pa, {t} K')


CRITICAL_K = PropsSI('Tcrit', 'Water')
GAS.TPX = 298.15, 1e5, 'H2O:1'
# IAPWS counts from the liquid at the triple point; the vapour is the same in both at 298.15 K
WATER_SHIFT = GAS.enthalpy_mass - PropsSI('H', 'T', 298.15, 'D', 1e-6, 'Water')


@functools.lru_cache(None)
def liquid_water(t):
    """Saturation pressure, enthalpy there on the scale of the gas and density of the liquid."""
    p, h, d = (float(PropsSI(k, 'T', t, 'Q', 0, 'Water')) for k in 'PHD')
    return p, h + WATER_SHIFT, d


def liquid_enthalpy(t, p):
    """Of a liquid that pressure does not compress: its energy does not change with pressure."""
    p_sat, h, density = liquid_water(t)
    return h + (p - p_sat) / density


def condenses(p, t):
    return t < CRITICAL_K and GAS['H2O'].X[0] * p > liquid_water(t)[0]


def part_liquid(z, p, t):
    """Kilograms of liquid water in one kilogram; leaves GAS as the gas beside it."""
    c, o = (1.0 - z) / MOLAR[FUEL], 2.0 * z / MOLAR[OX]
    share = liquid_water(t)[0] / p           # of the vapour that may stay
    low, high = 0.0, min(2.0 * c, o)
    w = 0.0
    for turn in range(200):
        settle({'C': c, 'H': 4.0 * c - 2.0 * w, 'O': o - w}, p, t)
        moles = (1.0 - w * MOLAR['H2O']) / GAS.mean_molecular_weight
        vapour = moles * GAS['H2O'].X[0]
        low, high = (w, high) if vapour > share * moles else (low, w)
        # the vapour that the other gases can hold; the rest goes to the liquid
        rest = w + vapour - (moles - vapour) * share / (1.0 - share)
        if abs(rest - w) < EQUILIBRIUM * o or high - low < EQUILIBRIUM * o:
            break
        # every third time halve, in case the vapour feeds the other reactions
        w = rest if low < rest < high and turn % 3 < 2 else 0.5 * (low + high)
    else:
        raise RuntimeError(f'no liquid fraction at oxygen {z}, {p} Pa, {t} K')
    return w * MOLAR['H2O']


def makes_soot():
    """Whether graphite is more stable than the carbon of 2 CO = C + CO2."""
    co, co2 = (GAS[n].chemical_potentials[0] for n in ('CO', 'CO2'))
    return 2 * co - co2 > GRAPHITE.h(GAS.T) - GAS.T * GRAPHITE.s(GAS.T)


def node(z, p, t):
    """[energy, R, frozen γ of the gas, liquid mass fraction] and whether soot would form."""
    settle(mix(z), p, t)
    wet = part_liquid(z, p, t) if condenses(p, t) else 0.0
    volume, enthalpy = (1.0 - wet) / GAS.density, (1.0 - wet) * GAS.enthalpy_mass
    if wet:
        volume, enthalpy = volume + wet / liquid_water(t)[2], enthalpy + wet * liquid_enthalpy(t, p)
    soot = 0.0 < z < 1.0 and GAS['CO'].X[0] > 1e-30 and makes_soot()
    return [enthalpy - p * volume, p * volume / t, GAS.cp_mass / GAS.cv_mass, wet], bool(soot)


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
    grid = [[max(one(f, p * 1e5, t) for f in ('Methane', 'Oxygen')) for t in COLD_T if t <= 600.0] for p in P_BAR if p <= COLD_P_MAX]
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
        out = np.zeros(4)
        for corner in range(8):
            index, weight = [], 1.0
            for d, (i, f) in enumerate(places):
                up = corner >> d & 1
                index.append(i + up)
                weight *= f if up else 1.0 - f
            if weight > 0.0:
                out += weight * np.array(self.v[index[0]][index[1]][index[2]])
        return out

    def flame(self, z, p_bar, h):
        """Temperature at which u + R T is the enthalpy h."""
        def total(t):
            v = self.at(z, p_bar, t)
            return v[0] + v[1] * t

        low, high = self.t[0], self.t[-1]
        if not total(low) <= h <= total(high):
            return None
        for _ in range(60):
            mid = 0.5 * (low + high)
            low, high = (mid, high) if total(mid) < h else (low, mid)
        return 0.5 * (low + high)


def direct_flame(z, p, h):
    """The same from the equilibrium itself, liquid water included."""
    low, high = T_K[0], T_K[-1]
    for _ in range(40):
        t = 0.5 * (low + high)
        v = node(z, p, t)[0]
        low, high = (t, high) if v[0] + v[1] * t < h else (low, t)
    return 0.5 * (low + high)


def cea_flame(of, p_bar):
    prod = cea.Mixture(['CH4(L)', 'O2(L)'], products_from_reactants=True)
    solver = cea.EqSolver(prod, reactants=REAC)
    soln = cea.EqSolution(solver)
    z = fraction(of)
    solver.solve(soln, cea.HP, feed(z) / cea.R, p_bar, np.array([1.0 - z, z]))
    return float(soln.T) if soln.converged else None


def join(table, steady):
    """Flame temperatures against every node of the steady engine's tables, which hold
    gas only. `liquid` is the mass fraction of liquid water in this table."""
    old = json.loads(pathlib.Path(steady).read_text())
    rows = []
    for name, key, pressure in (('main', 't_chamber', 'pc_bar'), ('opb', 'T', 'p_bar'), ('fpb', 'T', 'p_bar')):
        for was in (r for line in old[name] for r in line):
            z, p = fraction(was['of']), was[pressure]
            t = table.flame(z, p, feed(z))
            rows.append({'table': name, 'of': was['of'], 'p_bar': p, 'steady_K': was[key], 'this_K': t,
                         'liquid': None if t is None else float(table.at(z, p, t)[3])})
    return rows


def between(table, spare):
    """Largest error of the table halfway between nodes, against the equilibrium itself,
    where the enthalpy is at most `spare` J/kg above that of the liquids fed; apart
    where all is gas and where some of the water is liquid."""
    worst = {k: {'energy_as_temperature_K': [0.0], 'R_relative': [0.0], 'places': 0} for k in ('gas', 'with_liquid')}
    for a, b in zip(OF, OF[1:]):
        z = 0.5 * (fraction(a) + fraction(b))
        for p, q in list(zip(P_BAR, P_BAR[1:]))[::2]:
            pressure = math.sqrt(p * q)
            for low, high in list(zip(T_K, T_K[1:]))[1::2]:
                t = 0.5 * (low + high)
                v, w = node(z, pressure * 1e5, t)[0], table.at(z, pressure, t)
                if v[0] + v[1] * t > feed(z) + spare:
                    continue
                # the energy per kelvin of the gas as its composition follows
                step = 0.4 * (high - low)
                rise = (table.at(z, pressure, t + step)[0] - table.at(z, pressure, t - step)[0]) / (2.0 * step)
                into = worst['with_liquid' if v[3] > 0.0 or w[3] > 0.0 else 'gas']
                into['places'] += 1
                for k, e in (('energy_as_temperature_K', abs(w[0] - v[0]) / rise), ('R_relative', abs(w[1] / v[1] - 1.0))):
                    if e > into[k][0]:
                        into[k] = [float(e), {'oxygen': z, 'p_bar': pressure, 'T': t}]
    return worst


def short(x):
    """Twelve figures: the recomputation allows 1e-9, and nine would round on both sides of it."""
    return float(f'{x:.12g}')


def main(steady, path):
    burnt, soot = [], 0
    for of in OF:
        block = [[node(fraction(of), p * 1e5, t) for t in T_K] for p in P_BAR]
        soot += sum(s for row in block for _, s in row)
        burnt.append([[[short(x) for x in v] for v, _ in row] for row in block])
    wet = sum(v[3] > 0.0 for block in burnt for row in block for v in row)
    table = Table(burnt)
    spots = [(of, p) for of in (0.4, 1.0, 2.6, 3.6, 5.6, 25.0, 60.0) for p in (0.1, 1.0, 10.0, 100.0, 1000.0)]
    # the oxygen-rich preburner near 40, 45, 50 and 55 % throttle, from the scan of C45 with
    # the fuel-rich design temperature 1 K up (ruling 142, section 4)
    spots += [(92.4, 263.0), (86.4, 309.0), (80.7, 358.0), (75.5, 409.0), (0.1, 30.0), (130.0, 100.0)]
    flames = []
    for of, p in spots:
        z = fraction(of)
        flames.append({'of': of, 'p_bar': p, 'table_K': table.flame(z, p, feed(z)), 'equilibrium_K': direct_flame(z, p * 1e5, feed(z)), 'cea_K': cea_flame(of, p)})
    out = {
        'description': 'Methane and oxygen gas with liquid water where it condenses, 0.1 to 2,500 bar, absolute energies (C109; rulings 126 and 141). Ideal gas; simulated, no engine data.',
        'generator': 'tools/c109_gas_table.py',
        'versions': {'cantera': ct.__version__, 'species': 'nasa_gas.yaml, C-H-O', 'cea': str(cea.lib_version()) if callable(getattr(cea, 'lib_version', None)) else ''},
        'columns': ['energy_J_per_kg', 'R_J_per_kg_K', 'gamma_frozen_of_the_gas', 'liquid_water_mass_fraction'],
        'burnt': {'oxygen_mass_fraction': [fraction(o) for o in OF], 'p_bar': P_BAR, 'T_K': T_K, 'values': burnt, 'nodes_with_liquid_water': wet, 'nodes_where_graphite_would_form': soot},
        'unburnt': {'T_K': COLD_T, **cold(), 'density_error': {'p_bar': [p for p in P_BAR if p <= COLD_P_MAX], 'T_K': [t for t in COLD_T if t <= 600.0], 'values': density_error()}},
        'feed_enthalpy_J_per_kg': {FUEL: feed(0.0), OX: feed(1.0)},
        'checks': {'halfway_between_nodes': {'above_the_liquids_by_at_most_J_per_kg': SPARE, 'worst': between(table, SPARE), 'worst_of_the_whole_table': between(table, math.inf)}, 'flame_temperatures': flames, 'against_the_steady_tables': join(table, steady)},
    }
    pathlib.Path(path).write_text(json.dumps(out) + '\n')
    print('nodes', len(OF) * len(P_BAR) * len(T_K), 'wet', wet, 'soot', soot)
    print(json.dumps(out['checks']['halfway_between_nodes'], indent=1))
    for r in flames:
        print(r)
    for name in ('main', 'opb', 'fpb'):
        rows = [r for r in out['checks']['against_the_steady_tables'] if r['table'] == name]
        dry = [abs(r['this_K'] - r['steady_K']) for r in rows if r['liquid'] == 0.0]
        print(name, len(rows), 'gas', len(dry), 'at most', max(dry, default=None), 'K; with liquid', [(r['of'], r['p_bar'], round(r['steady_K']), round(r['this_K'])) for r in rows if r['liquid']], 'outside', [(r['of'], r['p_bar']) for r in rows if r['this_K'] is None])
    print('density error', [[None if x is None else round(x, 3) for x in row] for row in out['unburnt']['density_error']['values']])


if __name__ == '__main__':
    main(*sys.argv[1:])
