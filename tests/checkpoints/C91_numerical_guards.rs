//! C91 (part 1) — numerical holes in slosh, aero, heating and entry (spec
//! §16.9 C91; external audit #7, #10, #11). Each test fails on the old code.
//! Pass: (1) slosh pendulum under constant lateral acceleration a settles at
//! tan θ = −a/g (the old equation without cos θ settles at sin θ = −a/g),
//! within 1e−6 rad at a/g = 0.5; (2) free large-amplitude oscillation (60°)
//! has the exact period 4 K(sin(θ0/2)) / ω0 (complete elliptic integral by
//! the arithmetic–geometric mean, independent of the integrator) within
//! 1e−6 relative; (3) the pendulum length follows the liquid depth; (4)
//! cp_max is finite for M = 0…35, equals 1 at M = 0, is continuous at M = 1,
//! equals the known value 1.0641 at M = 0.5 (γ 1.4) and tends to the
//! hypersonic limit 1.8394; set_depth refuses an empty tank or zero g; (5) Tauber eq. (41) at V = 0, h∞ = 0 gives 0, not
//! NaN; (6) the entry predictor returns a finite state above the flip
//! altitude when the vehicle stops before reaching it, instead of
//! extrapolating to the flip altitude; (7) the tank step refuses a full tank
//! or a negative mass and stays finite with an empty liquid or gas node.

use starship_core::aero::newtonian::cp_max;
use starship_core::fluid::slosh::SloshPendulum;
use starship_core::gnc::entry::{try_predict, EntryModel, EntryState};
use starship_core::thermo::stagnation::tauber_swept_cylinder;
use starship_core::thermo::tank::{try_step_open, Flows, TankError, TankProps, TankState};

fn period(p: &mut SloshPendulum, g: f64, dt: f64) -> f64 {
    // Time between successive downward zero crossings of θ (linear interpolation).
    let mut t = 0.0;
    let mut crossings = Vec::new();
    let mut prev = p.theta;
    while crossings.len() < 3 {
        p.try_step(dt, g, 0.0).unwrap();
        t += dt;
        if prev > 0.0 && p.theta <= 0.0 {
            crossings.push(t - dt * p.theta / (p.theta - prev));
        }
        prev = p.theta;
    }
    crossings[2] - crossings[1]
}

fn agm(mut a: f64, mut b: f64) -> f64 {
    for _ in 0..60 {
        let (a1, b1) = (0.5 * (a + b), (a * b).sqrt());
        a = a1;
        b = b1;
    }
    a
}

#[test]
fn c91_slosh_lateral_equilibrium_and_large_angle_period() {
    let (g, r, h) = (9.80665, 4.5, 10.0); // test inputs
    let mut p = SloshPendulum::try_for_cylinder(g, r, h, 0.2).unwrap();
    let a = 0.5 * g;
    for _ in 0..200_000 {
        p.try_step(1e-3, g, a).unwrap();
    }
    let eq = -(a / g).atan();
    println!("C91: lateral a/g 0.5: θ {:.9} rad, atan {:.9}, old asin {:.9}", p.theta, eq, -(a / g).asin());
    assert!((p.theta - eq).abs() < 1e-6);

    let mut f = SloshPendulum::try_for_cylinder(g, r, h, 0.0).unwrap();
    let th0 = 60f64.to_radians();
    f.theta = th0;
    let w0 = (g / f.length).sqrt();
    let k = (0.5 * th0).sin();
    let exact = 4.0 * (core::f64::consts::FRAC_PI_2 / agm(1.0, (1.0 - k * k).sqrt())) / w0;
    let t = period(&mut f, g, 1e-3);
    println!("C91: 60° free swing period {t:.9} s, exact {exact:.9} s");
    assert!((t / exact - 1.0).abs() < 1e-6);

    let l_full = p.length;
    p.set_depth(g, r, 1.0).unwrap();
    assert!(p.length != l_full && p.length.is_finite());
    // Review 16 R16-3: empty tank or zero acceleration is an error, length kept.
    let l1 = p.length;
    assert!(p.set_depth(g, r, 0.0).is_err());
    assert!(p.set_depth(0.0, r, 1.0).is_err());
    assert!(p.set_depth(g, r, f64::NAN).is_err());
    assert_eq!(p.length, l1);
}

#[test]
fn c91_cp_max_finite_and_continuous() {
    let g = 1.4;
    assert_eq!(cp_max(0.0, g), 1.0);
    for i in 0..=350 {
        let m = 0.1 * i as f64;
        assert!(cp_max(m, g).is_finite(), "M {m}");
    }
    let below = cp_max(1.0 - 1e-12, g);
    let at = cp_max(1.0, g);
    assert!((below - at).abs() < 1e-9, "{below} vs {at}");
    // Known value (review 16 R16-3, not the same formula): M 0.5, γ 1.4:
    // p0/p = 1.05^3.5 = 1.18621 (NACA 1135 isentropic table), so
    // Cp0 = (1.18621 − 1)/(0.7 · 0.25) = 1.0641.
    assert!((cp_max(0.5, g) - 1.0641).abs() < 5e-5, "{}", cp_max(0.5, g));
    // Above M = 1: Rayleigh pitot, NACA 1135 gives p02/p1 = 1.8929 at M 1.0 → Cp 1.2756 … and the
    // hypersonic limit for γ 1.4 is 1.8394 (M → ∞).
    assert!((cp_max(1e6, g) - 1.8394).abs() < 5e-4, "{}", cp_max(1e6, g));
    println!("C91: cp_max M0 {:.4}, M0.3 {:.4}, M1 {:.4}, M10 {:.4}", cp_max(0.0, g), cp_max(0.3, g), at, cp_max(10.0, g));
}

#[test]
fn c91_tauber_zero_speed_is_zero() {
    let q = tauber_swept_cylinder(1e-3, 0.0, 1.0, 0.0, 0.0, 0.0);
    assert_eq!(q, 0.0);
}

#[test]
fn c91_entry_predictor_does_not_extrapolate() {
    // Test inputs: a light, very draggy body (terminal speed about 0.6 m/s)
    // moving level 1.9 km above the flip altitude; step small enough for the
    // drag time constant.
    let m = EntryModel { mass: 100.0, sref: 100.0, cl: 0.0, cd: 50.0, nose_radius: 1.0, wall_enthalpy: 0.0, density_scale: 1.0, aero_scale_l: 1.0, aero_scale_d: 1.0 };
    let s0 = EntryState { h: 2_000.0, range: 0.0, v: 5.0, gamma: 0.0 };
    let r = try_predict(&s0, 0.0, &m, 100.0, 0.001, &entry_atm()).unwrap();
    println!("C91: stopped state h {:.1} m, v {:.3} m/s, range {:.1} m", r.h, r.v, r.range);
    assert!(r.h.is_finite() && r.v.is_finite() && r.range.is_finite());
    assert!(r.h > 100.0, "the predictor must not report the flip altitude for a vehicle that stopped above it");
}

#[test]
fn c91_tank_refuses_inputs_that_divided_by_zero() {
    // Test inputs (order of an oxygen tank); C134 owns the thermodynamics.
    let p = TankProps { c_l: 1700.0, c_v: 650.0, latent: 1.9e5, f_evap: 0.3, t_ref: 90.0, rho_l: 1141.0, r_gas: 259.8, v_tank: 10.0 };
    let f = Flows::default();
    let full = TankState { m_l: 10.0 * 1141.0, t_l: 91.0, m_g: 1.0, t_g: 120.0 };
    assert_eq!(try_step_open(&full, &p, 0.1, 1e3, 0.0, &f), Err(TankError::NoUllage));
    let neg = TankState { m_l: -1.0, t_l: 91.0, m_g: 1.0, t_g: 120.0 };
    assert_eq!(try_step_open(&neg, &p, 0.1, 1e3, 0.0, &f), Err(TankError::InvalidState));
    // Empty liquid and empty gas nodes: finite, no NaN.
    for s in [TankState { m_l: 0.0, t_l: 91.0, m_g: 5.0, t_g: 120.0 }, TankState { m_l: 5000.0, t_l: 91.0, m_g: 0.0, t_g: 120.0 }] {
        let n = try_step_open(&s, &p, 0.1, 1e3, 1e3, &f).unwrap();
        assert!(n.m_l.is_finite() && n.t_l.is_finite() && n.m_g.is_finite() && n.t_g.is_finite(), "{n:?}");
    }
}

/// Test atmosphere for the entry functions (D-39: they take it from the
/// caller). Test input, not a physical claim: Flight 10's day inputs from
/// data/entry.yaml space_weather and the Starbase coordinates of
/// data/vehicle.yaml; only bit identity / error behaviour is checked here.
fn entry_atm() -> starship_core::env::dispersion::NominalAtmosphere {
    use starship_core::env::dispersion::{AtmosphereConfig, NominalAtmosphere};
    use starship_core::env::nrlmsise00::SpaceWeather;
    let rd = |p: &str| -> serde_yaml::Value { serde_yaml::from_str(&std::fs::read_to_string(format!("{}/../data/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap() };
    let (e, v) = (rd("entry.yaml"), rd("vehicle.yaml"));
    let sw = &e["space_weather"]["flight10"];
    let f = |k: &str| sw[k]["value"].as_f64().unwrap();
    let t_plus = e["interface_states"]["flight10"]["t_plus"]["value"].as_f64().unwrap();
    // entry day 2025-08-27 (data/entry.yaml space_weather.flight10.f107 note): day 239
    let note = sw["f107"]["note"].as_str().unwrap();
    let i = note.find("entry day ").unwrap() + "entry day ".len();
    let (y, m, d): (i32, usize, i32) = (note[i..i + 4].parse().unwrap(), note[i + 5..i + 7].parse().unwrap(), note[i + 8..i + 10].parse().unwrap());
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let cum = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let doy = cum[m - 1] + d + i32::from(leap && m > 2);
    let space_weather = SpaceWeather { iyd: (y % 100) * 1000 + doy, sec: (f("launch_utc_seconds_of_day") + t_plus).rem_euclid(86_400.0), f107a: f("f107a"), f107: f("f107"), ap: [f("ap"); 7] };
    let ls = &v["launch_site"];
    NominalAtmosphere { cfg: AtmosphereConfig { space_weather, glat_deg: ls["starbase_latitude"]["value"].as_f64().unwrap(), glong_deg: ls["starbase_longitude"]["value"].as_f64().unwrap() } }
}
