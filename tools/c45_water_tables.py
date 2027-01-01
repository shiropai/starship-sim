"""Oxygen-rich preburner tables with the water that condenses, for a REPORT ONLY
comparison with the steady engine (C45, C75; ruling 141, section 3). The steady model
keeps its own tables (tools/raptor_l1_tables.py), which hold gas only.

Usage: tools/.venv/bin/python -I tools/c45_water_tables.py data/combustion/c45_water_tables.json

Four tables against O/F and pressure, all on the same axes, in the form the engine
model reads: temperature T, cp and γ, with turbine work = cp T (1 - PR^(-(γ-1)/γ)) and
turbine flow ∝ p ÷ √T.
  * gas_only: no liquid, as in the steady model but on these axes and with the gas data
    of tools/c109_gas_table.py. It shows what the axes and the data change by themselves.
  * liquid_passes: gas and liquid water in equilibrium at the inlet. In the turbine the
    drops do nothing: no evaporation, no condensation, no work.
  * equilibrium: the same inlet, and in the turbine gas and liquid stay in equilibrium
    all the way (constant entropy). Water that condenses there gives its heat to the
    gas. Work at two pressure ratios fixes cp and γ.
The truth about the drops lies between the last two (time to condense is not known).
T in these tables is T_flow = T x (moles of gas with the liquid ÷ without), so that the
choked flow feels that the liquid takes no room; `temperature_ratio` is T ÷ T_flow.
Gas only and equilibrium differ by nothing where no water condenses on the way.

Neglected: real-gas effects, among them the rise of the vapour pressure of water under
300 bar of oxygen (about 17 %, 4 to 6 K of dew point), water taking up oxygen.
"""
import json
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import c109_gas_table as c109  # noqa: E402

OF = [25.0, 28.0, 31.0, 34.0, 37.0, 40.0, 44.0, 48.0, 52.0, 56.0, 60.0, 65.0, 70.0, 72.5, 75.0, 77.5, 80.0, 82.5, 85.0, 87.5, 90.0, 93.0, 97.0, 102.0, 110.0]
P_BAR = [100.0, 150.0, 200.0, 250.0, 300.0, 350.0, 400.0, 500.0, 650.0, 800.0, 1200.0, 1600.0]
RATIOS = (1.6, 2.2)      # the turbine runs between them where water condenses; the test checks it
GAS = c109.GAS


def state(z, p, t, wet):
    """Enthalpy, entropy, moles of gas per kilogram and liquid fraction, with the gas
    left in GAS. `wet`: whether water may condense."""
    c109.settle(c109.mix(z), p, t)
    w = c109.part_liquid(z, p, t) if wet and c109.condenses(p, t) else 0.0
    h, s, n = ((1.0 - w) * x for x in (GAS.enthalpy_mass, GAS.entropy_mass, 1.0 / GAS.mean_molecular_weight))
    if w:
        p_sat, h_liquid, _ = c109.liquid_water(t)     # both at the saturation pressure
        # at the saturation pressure vapour and liquid have the same Gibbs energy
        x = GAS.X
        GAS.TPX = t, p_sat, 'H2O:1'
        s_liquid = GAS.entropy_mass - (GAS.enthalpy_mass - h_liquid) / t
        GAS.TPX = t, p, x
        # pressure adds v (p - p_sat) to the enthalpy of the liquid and nothing to its entropy
        h, s = h + w * c109.liquid_enthalpy(t, p), s + w * s_liquid
    return h, s, n, w


def find(value, target, low, high):
    """Temperature at which the rising function reaches the target (regula falsi, Illinois)."""
    a, b = value(low) - target, value(high) - target
    if a > 0.0 or b < 0.0:
        raise ValueError(f'no temperature between {low} and {high} K')
    for _ in range(100):
        t = high - b * (high - low) / (b - a)
        f = value(t) - target
        if abs(f) < 1e-7 * abs(b - a) or high - low < 1e-7:
            return t
        if f > 0.0:
            high, b, a = t, f, a * 0.5
        else:
            low, a, b = t, f, b * 0.5
    raise ValueError('no end')


def flame(z, p, wet):
    return find(lambda t: state(z, p, t, wet)[0], c109.feed(z), 273.2 if wet else 205.0, 1700.0)


def works(z, p, t, wet):
    """Work per kilogram of the whole flow at constant entropy, at the two ratios."""
    h, s, _, _ = state(z, p, t, wet)
    return [h - state(z, p / r, find(lambda x: state(z, p / r, x, wet)[1], s, 273.2 if wet else 201.0, t), wet)[0] for r in RATIOS]


def fit(pair, guess):
    """cp T and γ that give these works at the two ratios."""
    def quotient(k):
        return (1.0 - RATIOS[1] ** -k) / (1.0 - RATIOS[0] ** -k)
    low, high = 0.2 * guess, 3.0 * guess     # k = (γ-1)/γ; the quotient falls with k
    for _ in range(80):
        k = 0.5 * (low + high)
        low, high = (k, high) if quotient(k) > pair[1] / pair[0] else (low, k)
    return pair[0] / (1.0 - RATIOS[0] ** -k), 1.0 / (1.0 - k)


def node(of, p):
    z = c109.fraction(of)
    dry = flame(z, p, False)
    _, _, n_dry, _ = state(z, p, dry, False)
    cp, gamma = GAS.cp_mass, GAS.cp_mass / GAS.cv_mass
    plain = {'T': dry, 'cp': cp, 'gamma': gamma, 'ratio': 1.0, 'liquid': 0.0}
    t = flame(z, p, True)
    _, _, n, w = state(z, p, t, True)
    cp_wet, gamma_wet = (1.0 - w) * GAS.cp_mass, GAS.cp_mass / GAS.cv_mass
    flow = t * n / n_dry
    passes = {'T': flow, 'cp': cp_wet * t / flow, 'gamma': gamma_wet, 'ratio': t / flow, 'liquid': w}
    # What condensing changes, put on the work of the model's own formula.
    change = [a / b for a, b in zip(works(z, p, t, True), works(z, p, t, False))]
    if w == 0.0 and max(abs(c - 1.0) for c in change) < 1e-6:
        return plain, passes, dict(passes)
    k = (gamma_wet - 1.0) / gamma_wet
    # gas-only work from this temperature by the formula, with the gas of the whole flow
    c109.settle(c109.mix(z), p, t)
    cp_all, k_all = GAS.cp_mass, 1.0 - GAS.cv_mass / GAS.cp_mass
    pair = [c * cp_all * t * (1.0 - r ** -k_all) for c, r in zip(change, RATIOS)]
    cp_t, gamma_fit = fit(pair, k)
    return plain, passes, {**passes, 'cp': cp_t / flow, 'gamma': gamma_fit}


def dew_point(z, p):
    """Temperature at which the water of the burnt gas begins to condense."""
    c109.settle(c109.mix(z), p, 700.0)
    partial = GAS['H2O'].X[0] * p
    if partial >= c109.PropsSI('Pcrit', 'Water'):
        return c109.CRITICAL_K      # no liquid above it
    return float(c109.PropsSI('T', 'P', partial, 'Q', 1, 'Water'))


def main(path):
    rows = [[node(of, p * 1e5) for p in P_BAR] for of in OF]
    def grid(i, key):
        return [[c109.short(cell[i][key]) for cell in row] for row in rows]
    out = {
        'description': 'Oxygen-rich preburner with condensed water, for a report-only comparison with the steady engine (ruling 141, section 3). Simulated; equilibrium, ideal gas.',
        'provenance': {'kind': 'generated', 'generator': 'tools/c45_water_tables.py'},
        'mixture_ratio': OF, 'p_bar': P_BAR, 'pressure_ratios_of_the_fit': list(RATIOS),
        'tables': {name: [grid(i, k) for k in ('T', 'cp', 'gamma')] for i, name in enumerate(('gas_only', 'liquid_passes', 'equilibrium'))},
        'temperature_ratio': grid(1, 'ratio'), 'liquid_water_mass_fraction': grid(1, 'liquid'),
    }
    out['dew_point_K'] = [[c109.short(dew_point(c109.fraction(of), p * 1e5)) for p in P_BAR] for of in OF]
    pathlib.Path(path).write_text(json.dumps(out) + '\n')
    for i in (10, 14, 16, 20, 23):
        for j in (2, 4, 6):
            print(OF[i], P_BAR[j], [[round(c[k], 4) for k in ('T', 'cp', 'gamma', 'ratio', 'liquid')] for c in rows[i][j]])


if __name__ == '__main__':
    main(*sys.argv[1:])
