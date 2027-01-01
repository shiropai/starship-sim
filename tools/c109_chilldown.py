"""Propellant that cooling an engine down takes, by the balance of energy alone (C109;
ruling 126, section 2, point 3). The amount, NOT the time. simulated, not validated.

    tools/.venv/bin/python -I tools/c109_chilldown.py            the table
    tools/.venv/bin/python -I tools/c109_chilldown.py --check    hand-checked cases

Per kilogram of metal, from 300 K to the inlet temperature of the propellant:
  * most: only the heat of vaporization at 1 atm takes heat away;
  * least: the gas also leaves as warm as the metal is at that moment.
The liquid enters colder than it boils; warming it to boiling is left out of both and
listed. The specific heats of the metals: NIST, data/reference/c109/chilldown_metals.yaml.
"""
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import yaml
from CoolProp.CoolProp import PropsSI
import propellant_state

ROOT = pathlib.Path(__file__).resolve().parent.parent
WARM, ATM, STEPS = 300.0, 101325.0, 4000


def specific_heat(coefficients, t):
    """NIST's fit: log10 c = sum of a_i (log10 T)^i, J/(kg K)."""
    x = math.log10(t)
    return 10 ** sum(a * x**i for i, a in enumerate(coefficients))


def propellant(c, cold, boiling, latent, gas_heat):
    """(most, least) kg per kg of metal; c(T) of the metal, gas_heat(T) from boiling to T."""
    most = least = 0.0
    step = (WARM - cold) / STEPS
    for i in range(STEPS):
        t = cold + (i + 0.5) * step
        q = c(t) * step
        most += q / latent
        least += q / (latent + (gas_heat(t) if t > boiling else 0.0))
    return most, least


def fluid(name, cold):
    h = lambda **k: PropsSI('H', *[x for pair in k.items() for x in pair], name)
    boiling = PropsSI('T', 'P', ATM, 'Q', 0, name)
    vapour = h(P=ATM, Q=1)
    latent = vapour - h(P=ATM, Q=0)
    return boiling, latent, lambda t: PropsSI('H', 'P', ATM, 'T', t, name) - vapour, -propellant_state.liquid_dh(name, cold)


def main():
    metals = yaml.safe_load((ROOT / 'data/reference/c109/chilldown_metals.yaml').read_text())['metals']
    inlet = dict(zip(('Methane', 'Oxygen'), propellant_state.inlet_temperatures()))
    print('| 金屬 | 推進劑 | 冷到（K） | 放出的熱（kJ/kg 金屬） | 最多（kg/kg 金屬） | 最少 | 過冷沒算進去的熱 ÷ 蒸發熱 |\n|---|---|---|---|---|---|---|')
    for m in metals:
        c = lambda t, a=m['log10_c_coefficients']: specific_heat(a, t)
        for name, cold in inlet.items():
            boiling, latent, gas_heat, subcooled = fluid(name, cold)
            most, least = propellant(c, cold, boiling, latent, gas_heat)
            print(f"| {m['name']} | {name} | {cold:.2f} | {most * latent / 1000:.1f} | {most:.3f} | {least:.3f} | {subcooled / latent:.2f} |")


def check():
    most, least = propellant(lambda t: 400.0, 100.0, 100.0, 2e5, lambda t: 0.0)
    assert abs(most - 0.4) < 1e-12 and most == least                 # 400 x 200 ÷ 200,000
    # c ÷ (L + b (T - T_b)) integrates to (c ÷ b) ln(1 + b (T_w - T_b) ÷ L)
    _, least = propellant(lambda t: 400.0, 100.0, 100.0, 2e5, lambda t: 1000.0 * (t - 100.0))
    assert abs(least - 0.4 * math.log(2.0)) < 1e-7
    assert abs(specific_heat([2.0, 0.0], 77.0) - 100.0) < 1e-9
    print('hand-checked cases hold')


if __name__ == '__main__':
    check() if sys.argv[1:] == ['--check'] else main()
