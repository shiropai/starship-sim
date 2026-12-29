"""C119 part 1 (Duet D-117): fly data/reference/c119/case.json in RocketPy.

RocketPy is an external tool here (Duet.md D-117): it is not installed by CI,
which reads the committed output. To regenerate:

    python3 -m venv /path/outside/repo/venv
    /path/outside/repo/venv/bin/pip install -r tools/c119_rocketpy/requirements.txt
    /path/outside/repo/venv/bin/python -I tools/c119_rocketpy/run_case.py \\
        data/reference/c119/case.json > data/reference/c119/rocketpy_results.json

The script builds an Environment (standard atmosphere, Somigliana gravity,
no wind), a GenericMotor, a Rocket with a LinearGenericSurface, and a Flight
(rail without buttons, terminated at impact), at two solver settings
(convergence, data/reference/c119/plan.yaml). It prints the compared
quantities (burn-out speed, apogee height and time, range) and the mass
properties it used, so the Rust test can check that both sides built the
same rocket.
"""

import hashlib
import json
import math
import sys

from rocketpy import Environment, Flight, GenericMotor, LinearGenericSurface, Rocket
from importlib.metadata import version

SETTINGS = [
    {"name": "rtol_1e-6", "rtol": 1e-6, "atol": 1e-9, "max_time_step": 0.01},
    {"name": "rtol_1e-9", "rtol": 1e-9, "atol": 1e-12, "max_time_step": 0.01},
]


def constant(value):
    """A coefficient that does not depend on its seven inputs (RocketPy wants a callable)."""

    def c(alpha, beta, mach, reynolds, pitch_rate, yaw_rate, roll_rate):  # noqa: ARG001
        return value

    return c


def build(case):
    site, rail, rk, mo, ae = case["site"], case["rail"], case["rocket"], case["motor"], case["aero"]
    env = Environment(latitude=site["latitude_deg"], longitude=site["longitude_deg"], elevation=site["elevation_m"])
    env.set_atmospheric_model(type="standard_atmosphere")
    motor = GenericMotor(
        thrust_source=mo["thrust_n"],
        burn_time=mo["burn_time_s"],
        chamber_radius=mo["chamber_radius_m"],
        chamber_height=mo["chamber_height_m"],
        chamber_position=mo["chamber_position_m"],
        propellant_initial_mass=mo["propellant_initial_mass_kg"],
        nozzle_radius=mo["nozzle_radius_m"],
        dry_mass=mo["dry_mass_kg"],
        center_of_dry_mass_position=mo["center_of_dry_mass_position_m"],
        dry_inertia=(mo["dry_inertia_kg_m2"]["i11"], mo["dry_inertia_kg_m2"]["i22"], mo["dry_inertia_kg_m2"]["i33"]),
        nozzle_position=mo["nozzle_position_m"],
        coordinate_system_orientation="nozzle_to_combustion_chamber",
    )
    i = rk["inertia_without_motor_kg_m2"]
    rocket = Rocket(
        radius=rk["radius_m"],
        mass=rk["mass_without_motor_kg"],
        inertia=(i["i11"], i["i22"], i["i33"]),
        power_off_drag=rk["drag_coefficient"]["power_off"],
        power_on_drag=rk["drag_coefficient"]["power_on"],
        center_of_mass_without_motor=rk["axial_cm_m"],
        coordinate_system_orientation="tail_to_nose",
    )
    rocket.add_motor(motor, position=mo["position_m"])
    area = math.pi * rk["radius_m"] ** 2
    surface = LinearGenericSurface(
        reference_area=area,
        reference_length=2.0 * rk["radius_m"],
        coefficients={k: constant(ae[k]) for k in ("cL_alpha", "cQ_beta", "cm_q", "cn_r")},
        center_of_pressure=(0, 0, 0),
        name="C119 linear surface",
    )
    rocket.add_surfaces(surface, positions=ae["cp_position_m"])
    return env, motor, rocket, rail


def fly(env, rocket, rail, s):
    return Flight(
        rocket=rocket,
        environment=env,
        rail_length=rail["length_m"],
        inclination=rail["inclination_deg"],
        heading=rail["heading_deg"],
        terminate_on_apogee=False,
        max_time=600,
        max_time_step=s["max_time_step"],
        rtol=s["rtol"],
        atol=s["atol"],
    )


def main():
    raw = open(sys.argv[1], "rb").read()
    case = json.loads(raw)
    env, motor, rocket, rail = build(case)
    tb = motor.burn_out_time
    runs = []
    for s in SETTINGS:
        f = fly(env, rocket, rail, s)
        runs.append(
            {
                "setting": s["name"],
                "rtol": s["rtol"],
                "atol": s["atol"],
                "max_time_step_s": s["max_time_step"],
                "burnout_time_s": float(tb),
                "burnout_speed_m_s": float(f.speed(tb)),
                "apogee_altitude_m": float(f.apogee - env.elevation),
                "apogee_time_s": float(f.apogee_time),
                "range_m": float(math.hypot(f.x_impact, f.y_impact)),
                "x_impact_m": float(f.x_impact),
                "y_impact_m": float(f.y_impact),
                "out_of_rail_time_s": float(f.out_of_rail_time),
                "out_of_rail_speed_m_s": float(f.out_of_rail_velocity),
                "impact_time_s": float(f.t_final),
                "max_angle_of_attack_deg_after_rail": float(max(abs(a) for t, a in f.angle_of_attack.source if t > f.out_of_rail_time + 0.1 and t < f.t_final - 0.1)),
            }
        )
    mass = []
    for t in (0.0, 1.0, 2.0, 3.0, 4.0, 5.0):
        it = rocket.get_inertia_tensor_at_time(t)
        mass.append(
            {
                "t_s": t,
                "total_mass_kg": float(rocket.total_mass(t)),
                "center_of_mass_m": float(rocket.center_of_mass(t)),
                "i11_cdm_kg_m2": float(it[0][0]),
                "i33_cdm_kg_m2": float(it[2][2]),
                "mass_flow_kg_s": float(rocket.total_mass_flow_rate(t)),
            }
        )
    out = {
        "generated_by": "tools/c119_rocketpy/run_case.py (do not edit by hand)",
        "rocketpy_version": version("rocketpy"),
        "numpy_version": version("numpy"),
        "scipy_version": version("scipy"),
        "case_sha256": hashlib.sha256(raw).hexdigest(),
        "environment": {
            "gravity_at_launch_m_s2": float(env.gravity(env.elevation)),
            "earth_rotation_vector_rad_s": [float(v) for v in env.earth_rotation_vector],
            "density_at_launch_kg_m3": float(env.density(env.elevation)),
            "speed_of_sound_at_launch_m_s": float(env.speed_of_sound(env.elevation)),
        },
        "nozzle_to_cdm_m": float(rocket.nozzle_to_cdm),
        "mass_properties": mass,
        "runs": runs,
    }
    print(json.dumps(out, indent=2))


if __name__ == "__main__":
    main()
