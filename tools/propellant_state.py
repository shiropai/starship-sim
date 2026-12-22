"""Propellant inlet state shared by the combustion and L1 table generators
(supervisor ruling 19 §3.2, C99 step 2; C23 inlet enthalpy).

The inlet temperatures come from data/vehicle.yaml
(raptor.family.propellant_inlet_temperature_{ox,fuel}). NASA CEA's liquid
species CH4(L) and O2(L) are single-temperature data at the normal boiling
point (111.643 K, 90.17 K), so the reactant enthalpy at the inlet temperature
is the CEA value plus the liquid enthalpy change from the normal boiling point
to the inlet temperature, both on the saturated-liquid line, from the NIST
reference equations of state in CoolProp (oxygen: Schmidt & Wagner 1985;
methane: Setzmann & Wagner 1991). Densities and vapour pressures at the inlet
temperature come from the same equations.
"""
import pathlib

import numpy as np
import yaml
from CoolProp.CoolProp import PropsSI

ROOT = pathlib.Path(__file__).resolve().parent.parent
T_CEA = np.array([111.643, 90.17])  # CEA CH4(L), O2(L) data temperatures (fuel, oxidiser)
FLUIDS = ("Methane", "Oxygen")


def inlet_temperatures():
    doc = yaml.safe_load((ROOT / "data/vehicle.yaml").read_text())
    fam = doc["raptor"]["family"]
    return (float(fam["propellant_inlet_temperature_fuel"]["value"]),
            float(fam["propellant_inlet_temperature_ox"]["value"]))


def liquid_dh(fluid, t):
    """Saturated-liquid enthalpy at t minus that at the normal boiling point (J/kg)."""
    t_nbp = PropsSI("T", "P", 101325.0, "Q", 0, fluid)
    return PropsSI("H", "T", t, "Q", 0, fluid) - PropsSI("H", "T", t_nbp, "Q", 0, fluid)


def reactant_enthalpy(reac, cea, w):
    """Mixture enthalpy (J/kg) of fuel/oxidiser weights w = [fuel, ox] at the inlet temperatures."""
    h_nbp = reac.calc_property(cea.ENTHALPY, w, T_CEA)
    t = inlet_temperatures()
    y = np.asarray(w, dtype=float) / float(np.sum(w))
    return h_nbp + sum(y[i] * liquid_dh(FLUIDS[i], t[i]) for i in range(2))


def liquid_state():
    """Saturated-liquid density (kg/m^3) and vapour pressure (Pa) at the inlet temperatures."""
    tf, to = inlet_temperatures()
    return {
        "lch4": PropsSI("D", "T", tf, "Q", 0, "Methane"), "lch4_T": tf, "lch4_pvap": PropsSI("P", "T", tf, "Q", 0, "Methane"),
        "lox": PropsSI("D", "T", to, "Q", 0, "Oxygen"), "lox_T": to, "lox_pvap": PropsSI("P", "T", to, "Q", 0, "Oxygen"),
    }
