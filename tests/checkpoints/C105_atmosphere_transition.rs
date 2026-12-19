//! C105 part 1 (Duet D-16): atmosphere across 86 km, viscosity and mean free
//! path, truth and flight-computer atmospheres, day inputs from settings.
//! Pass: viscosity and mean free path match US 1976 Tables II and III within print
//! rounding; the 80-86 km fairing is Earth-GRAM's cos² weight, with density and
//! temperature continuous at 80 and 86 km and a slope jump that vanishes as h²
//! (a hard switch or a linear fairing fails); truth and nominal atmospheres and
//! the day inputs come from settings; invalid inputs return errors.
//!
//! Each threshold is derived where it is used. Two choices came after a run
//! and say so: the viscosity/mean-free-path check feeds the formulas the
//! tables' own printed inputs (a first version used our model's T and P, whose
//! 6e-5 pressure difference at 80 km is not print rounding), and the h²
//! convergence test was added after a probe of the slope jump at several h;
//! its window comes from the stencil order, not from the probe. Reference values come from the U.S. Standard Atmosphere, 1976
//! (NOAA-S/T 76-1562, NTRS 19770009539), read from the page images: Table II
//! (mean free path) and Table III (dynamic viscosity), geometric-altitude
//! pages. Page numbers are printed report pages, PDF pages in brackets.

use starship_core::env::dispersion::{
    fairing_weight, try_faired, AtmosphereConfig, CvRow, NominalAtmosphere, TrueAtmosphere, FAIR_LOWER_M, FAIR_UPPER_M,
};
use starship_core::env::nrlmsise00::{gtd7, Input, SpaceWeather, Switches};
use starship_core::env::us1976::{self, try_at_geometric, try_mean_free_path, try_viscosity};

fn yaml(path: &str) -> serde_yaml::Value {
    let text = std::fs::read_to_string(format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    serde_yaml::from_str(&text).unwrap()
}

/// Day of year of an ISO date (proleptic Gregorian).
fn day_of_year(y: i32, m: u32, d: u32) -> i32 {
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let cum = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    cum[(m - 1) as usize] + d as i32 + i32::from(leap && m > 2)
}

/// Day inputs of one flight's entry, read from data/entry.yaml
/// (space_weather and interface_states). The entry date is the one the
/// f107 note states ("... the day before the entry day YYYY-MM-DD UTC").
fn space_weather(flight: &str) -> SpaceWeather {
    let e = yaml("data/entry.yaml");
    let sw = &e["space_weather"][flight];
    let v = |k: &str| sw[k]["value"].as_f64().unwrap();
    let note = sw["f107"]["note"].as_str().unwrap();
    let i = note.find("entry day ").expect("f107 note names the entry day") + "entry day ".len();
    let date = &note[i..i + 10];
    let (y, m, d) = (date[0..4].parse().unwrap(), date[5..7].parse().unwrap(), date[8..10].parse().unwrap());
    let t_plus = e["interface_states"][flight]["t_plus"]["value"].as_f64().unwrap();
    let sec = (v("launch_utc_seconds_of_day") + t_plus).rem_euclid(86_400.0);
    SpaceWeather { iyd: (y % 100) * 1000 + day_of_year(y, m, d), sec, f107a: v("f107a"), f107: v("f107"), ap: [v("ap"); 7] }
}

fn site(sw: SpaceWeather) -> AtmosphereConfig {
    let v = yaml("data/vehicle.yaml");
    let ls = &v["launch_site"];
    AtmosphereConfig {
        space_weather: sw,
        glat_deg: ls["starbase_latitude"]["value"].as_f64().unwrap(),
        glong_deg: ls["starbase_longitude"]["value"].as_f64().unwrap(),
    }
}

/// TM-2008-215633 Table 3-15 σ(ρ)/ρ rows (D-82 review 1 ruling (a): only the
/// row type changes; the assertions keep their meaning).
fn extremes() -> Vec<CvRow> {
    let y = yaml("data/reference/tm2008_table3_15.yaml");
    y["rows"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| CvRow { altitude_km: r["altitude_km"].as_f64().unwrap(), cv_percent: r["cv_density_percent"].as_f64().unwrap() })
        .collect()
}

/// Half a unit in the last printed digit of a 5-significant-digit table
/// value with mantissa m, as a relative error.
fn half_ulp(m: f64) -> f64 {
    0.5e-4 / m
}

fn mantissa(x: f64) -> f64 {
    x / 10f64.powi(x.log10().floor() as i32)
}

/// The formulas are fed the tables' own printed inputs, so the only error
/// left is print rounding (a first version fed them T and P of
/// `at_geometric` with a 1e-5 allowance; that allowance was wrong, since our
/// P at 80 km differs from the printed Table I value by 6e-5 and C09 allows
/// 1e-3, and the 80 km mean-free-path row failed by 2.3e-5 against 2.1e-5).
#[test]
fn c105_viscosity_and_mean_free_path_match_us1976_tables() {
    // Rows at or below 80 km: above 80 km the tables use T_M with M = M₀
    // although M/M₀ < 1 (report p. 9, Table 8), so 80–86 km rows carry a
    // known discrepancy of up to 0.04 %.
    // (Z [m], T [K] Table I, μ [N·s/m²] Table III, page of μ).
    // T printed to 3 decimals: Table I p. 53 [68] (−1000 m) and
    // data/reference/us1976_table1.yaml (C09) for the others.
    let mu_rows: [(f64, f64, f64, &str); 5] = [
        (-1000.0, 294.651, 1.8206e-5, "101 [116]"),
        (0.0, 288.150, 1.7894e-5, "101 [116]"),
        (60_000.0, 247.021, 1.5837e-5, "115 [130]"),
        (70_000.0, 219.585, 1.4377e-5, "115 [130]"),
        (80_000.0, 198.639, 1.3208e-5, "115 [130]"),
    ];
    for (z, t, mu_ref, page) in mu_rows {
        let mu = try_viscosity(t).unwrap();
        let rel = (mu / mu_ref - 1.0).abs();
        // d ln μ / d ln T = 3/2 − T/(T + S) ≤ 3/2 times the T rounding 5e-4 K.
        let tol = half_ulp(mantissa(mu_ref)) + 1.5 * 0.5e-3 / t;
        assert!(rel <= tol, "μ at {z} m: {mu:e} vs Table III {mu_ref:e} (p. {page}), rel {rel:e} > {tol:e}");
    }
    // (Z [m], n [m⁻³] and L [m] from Table II, page). With P = n R* T / N_A
    // eq. (47) is L = √2 / (2π σ² n): T, R* and N_A cancel, so any T works.
    let l_rows: [(f64, f64, f64, &str); 5] = [
        (-1000.0, 2.8007e25, 6.0324e-8, "77 [92]"),
        (0.0, 2.5470e25, 6.6332e-8, "77 [92]"),
        (60_000.0, 6.4387e21, 2.6239e-4, "91 [106]"),
        (70_000.0, 1.7222e21, 9.8102e-4, "91 [106]"),
        (80_000.0, 3.8378e20, 4.4022e-3, "91 [106]"),
    ];
    for (z, n, l_ref, page) in l_rows {
        let t = 250.0;
        let p = n * us1976::R_STAR * t / us1976::AVOGADRO;
        let l = try_mean_free_path(t, p).unwrap();
        let rel = (l / l_ref - 1.0).abs();
        let tol = half_ulp(mantissa(l_ref)) + half_ulp(mantissa(n)) + 4.0 * f64::EPSILON;
        assert!(rel <= tol, "L at {z} m: {l:e} vs Table II {l_ref:e} (p. {page}), rel {rel:e} > {tol:e}");
    }
    // Table 2B prints S = 110 K; the eq. (51) text and the errata sheet give
    // 110.4 K. With 110 K the sea-level viscosity misses Table III by
    // (288.15 + 110.4)/(288.15 + 110) − 1 = 1.0e-3, far outside the tolerance.
    let t0 = us1976::T0;
    let mu_110 = us1976::SUTHERLAND_BETA * t0 * t0.sqrt() / (t0 + 110.0);
    assert!((mu_110 / 1.7894e-5 - 1.0).abs() > 10.0 * (half_ulp(1.7894) + 1.5 * 0.5e-3 / t0));
    // Table 2B also prints σ = 3.65 × 10⁻¹ m; the p. 17 text value is used.
    assert_eq!(us1976::COLLISION_DIAMETER, 3.65e-10);
}

#[test]
fn c105_fairing_weight_is_the_earth_gram_cos_squared() {
    // Earth-GRAM 2024 User Guide eq. (32): f(z1) = 1, f(z2) = 0, monotone.
    assert_eq!(fairing_weight(FAIR_LOWER_M), 1.0);
    assert_eq!(fairing_weight(FAIR_LOWER_M - 1.0), 1.0);
    assert!(fairing_weight(FAIR_UPPER_M) < 1e-32, "cos²(π/2) in floating point is 3.7e-33");
    assert_eq!(fairing_weight(FAIR_UPPER_M + 1.0), 0.0);
    let mid = 0.5 * (FAIR_LOWER_M + FAIR_UPPER_M);
    assert!((fairing_weight(mid) - 0.5).abs() < 1e-15);
    let mut last = 1.0;
    for i in 1..=600 {
        let f = fairing_weight(FAIR_LOWER_M + 10.0 * i as f64);
        assert!(f <= last);
        last = f;
    }
}

/// Second-order one-sided first derivatives of `g` at a junction z0: the
/// left stencil uses z0 and points below (z0 itself belongs to the lower
/// branch), the right one the next float above z0 and points above.
fn one_sided(g: &dyn Fn(f64) -> f64, z0: f64, h: f64) -> (f64, f64) {
    let zr = z0.next_up();
    let left = (3.0 * g(z0) - 4.0 * g(z0 - h) + g(z0 - 2.0 * h)) / (2.0 * h);
    let right = (-3.0 * g(zr) + 4.0 * g(zr + h) - g(zr + 2.0 * h)) / (2.0 * h);
    (left, right)
}

/// Value and slope continuity of density and temperature at a junction.
///
/// Value: the two sides differ by one ulp of z (1.5e-11 m at 86 km) times
/// |d ln ρ/dz| ≤ 2e-4 /m (scale height ≥ 5 km, Table II H_P ≥ 5678 m below
/// 86 km) = 3e-15, plus a few roundings of the blend (each 1.1e-16) and
/// f(z2) = 3.7e-33: threshold 1e-13 (≈ 450 ε).
///
/// Slope: the 3-point one-sided stencil has truncation error (h²/3)|g‴|. The
/// shortest length on which g bends is min(H_P, Δz/π) = 6000 m/π = 1.9 km
/// (the cos² weight), so per side |error|/|g′| ≲ (h/1.9 km)²/3 = 9.2e-6 for
/// h = 10 m; rounding adds about 8 ε H/h = 1e-12. Two sides and a margin of
/// 2.7: threshold 5e-5 relative.
fn assert_continuous(g: &dyn Fn(f64) -> f64, z0: f64, what: &str) {
    let (a, b) = (g(z0), g(z0.next_up()));
    let jump = (a / b - 1.0).abs();
    assert!(jump <= 1e-13, "{what}: value jump {jump:e} at {z0} m");
    let (l, r) = one_sided(g, z0, 10.0);
    let kink = ((l - r) / r).abs();
    println!("C105: {what} at {z0} m: value jump {jump:.2e}, slope jump {kink:.2e}");
    assert!(kink <= 5e-5, "{what}: slope jump {kink:e} at {z0} m (left {l:e}, right {r:e})");
}

#[test]
fn c105_density_and_temperature_continuous_at_80_and_86_km() {
    for flight in ["flight10", "flight11", "flight13", "flight15"] {
        let cfg = site(space_weather(flight));
        let rho = |z: f64| try_faired(&cfg, z).unwrap().density;
        let t = |z: f64| try_faired(&cfg, z).unwrap().temperature;
        for z0 in [FAIR_LOWER_M, FAIR_UPPER_M] {
            assert_continuous(&rho, z0, &format!("{flight} density"));
            assert_continuous(&t, z0, &format!("{flight} temperature"));
        }
        // Below the band the model is US1976 bit for bit; above it NRLMSISE-00.
        for z in [-5000.0, 0.0, 11_000.0, 47_000.0, 79_999.0, FAIR_LOWER_M] {
            assert_eq!(try_faired(&cfg, z).unwrap().density.to_bits(), try_at_geometric(z).unwrap().density.to_bits());
        }
        assert_eq!(try_faired(&cfg, 86_001.0).unwrap().weight, 0.0);
    }
}

/// What the fairing fixes: US1976 and NRLMSISE-00 disagree at 86 km by more
/// than the thresholds above, so a hard switch (value) or a linear weight,
/// Earth-GRAM eq. (31) (slope), would fail `assert_continuous`.
#[test]
fn c105_hard_switch_and_linear_fairing_would_fail() {
    let cfg = site(space_weather("flight10"));
    let us = |z: f64| try_at_geometric(z).unwrap().density;
    let msis = |z: f64| gtd7(&Input::from_space_weather(&cfg.space_weather, z / 1000.0, cfg.glat_deg, cfg.glong_deg), &Switches::default()).density_si();
    assert_eq!(msis(86_001.0), try_faired(&cfg, 86_001.0).unwrap().density);
    let gap = (us(FAIR_UPPER_M) / msis(FAIR_UPPER_M) - 1.0).abs();
    println!("C105: flight10 day, 86 km: US1976 / NRLMSISE-00 − 1 = {:.4}", us(FAIR_UPPER_M) / msis(FAIR_UPPER_M) - 1.0);
    assert!(gap > 1e-3, "US1976 vs NRLMSISE-00 at 86 km differ by {gap:e}");
    // Hard switch: value jump = gap.
    let hard = |z: f64| if z <= FAIR_UPPER_M { us(z) } else { msis(z) };
    let (a, b) = (hard(FAIR_UPPER_M), hard(FAIR_UPPER_M.next_up()));
    assert!((a / b - 1.0).abs() > 1e-13);
    // Linear weight f = (z2 − z)/(z2 − z1): slope jump (A − B)/Δz at z2.
    let lin = |z: f64| {
        if z > FAIR_UPPER_M {
            msis(z)
        } else {
            let f = (FAIR_UPPER_M - z) / (FAIR_UPPER_M - FAIR_LOWER_M);
            f * us(z) + (1.0 - f) * msis(z)
        }
    };
    let (l, r) = one_sided(&lin, FAIR_UPPER_M, 10.0);
    println!("C105: linear fairing slope jump at 86 km {:.2e}", ((l - r) / r).abs());
    assert!(((l - r) / r).abs() > 5e-5, "linear fairing slope jump {:e}", ((l - r) / r).abs());
}

#[test]
fn c105_truth_and_nominal_atmospheres_are_set_separately() {
    let truth_day = space_weather("flight10");
    let nominal_day = space_weather("flight15");
    let rows = extremes();
    let nominal = NominalAtmosphere { cfg: site(nominal_day) };
    let truth0 = TrueAtmosphere { cfg: site(truth_day), density_sigmas: 0.0, rows: rows.clone() };
    let truth1 = TrueAtmosphere { cfg: site(truth_day), density_sigmas: 1.0, rows: rows.clone() };
    // Below 80 km, with no dispersion, both are US1976.
    for z in [0.0, 30_000.0, 60_000.0] {
        assert_eq!(truth0.try_at(z).unwrap().density, nominal.try_at(z).unwrap().density);
    }
    // Above 80 km the day inputs matter and differ between the two settings.
    let (t, n) = (truth0.try_at(100_000.0).unwrap().density, nominal.try_at(100_000.0).unwrap().density);
    assert!((t / n - 1.0).abs() > 1e-3, "flight 10 and flight 15 day inputs give {t:e} and {n:e} at 100 km");
    // Dispersion scales truth only: at 50 km, k = 1 gives 1 + 6.27/100
    // (TM-2008-215633 Table 3-15, 50 km row, σ(ρ)/ρ = 6.27 %).
    let r = truth1.try_at(50_000.0).unwrap().density / nominal.try_at(50_000.0).unwrap().density;
    assert!((r - (1.0 + 6.27 / 100.0)).abs() < 1e-14, "ratio {r}");
    // No dispersion data above 90 km: an error with k ≠ 0, not an extrapolation.
    assert!(truth1.try_at(95_000.0).is_err());
    assert!(truth0.try_at(95_000.0).is_ok());
    // Changing the truth's settings leaves the nominal atmosphere unchanged.
    let before = nominal.try_at(100_000.0).unwrap();
    let _ = TrueAtmosphere { cfg: site(nominal_day), density_sigmas: -2.0, rows }.try_at(50_000.0).unwrap();
    assert_eq!(nominal.try_at(100_000.0).unwrap(), before);
}

#[test]
fn c105_day_inputs_come_from_settings() {
    // Flight 10: entry day 2025-08-27 (day 239), 84600 + 2492.8 − 86400 = 692.8 s.
    let sw = space_weather("flight10");
    assert_eq!(sw.iyd, 25_239);
    assert!((sw.sec - 692.8).abs() < 1e-9);
    assert_eq!((sw.f107, sw.f107a, sw.ap[0]), (202.3, 155.4, 6.0));
    // The same altitude above 80 km answers to the settings.
    let a = try_faired(&site(sw), 120_000.0).unwrap();
    let quiet = SpaceWeather { f107: 70.0, f107a: 70.0, ap: [4.0; 7], ..sw };
    let b = try_faired(&site(quiet), 120_000.0).unwrap();
    assert!(a.density > b.density && a.temperature > b.temperature, "higher solar flux heats and expands the thermosphere");
}

#[test]
fn c105_invalid_inputs_are_errors() {
    assert!(try_viscosity(0.0).is_err());
    assert!(try_viscosity(f64::NAN).is_err());
    assert!(try_mean_free_path(-1.0, 101_325.0).is_err());
    assert!(try_mean_free_path(288.15, 0.0).is_err());
    let cfg = site(space_weather("flight10"));
    assert!(try_faired(&cfg, f64::NAN).is_err());
    assert!(try_faired(&cfg, -5001.0).is_err());
    assert!(try_faired(&AtmosphereConfig { glat_deg: 91.0, ..cfg }, 100_000.0).is_err());
    let bad_day = SpaceWeather { iyd: 25_000, ..cfg.space_weather };
    assert!(try_faired(&AtmosphereConfig { space_weather: bad_day, ..cfg }, 100_000.0).is_err());
    let bad_flux = SpaceWeather { f107: f64::NAN, ..cfg.space_weather };
    assert!(try_faired(&AtmosphereConfig { space_weather: bad_flux, ..cfg }, 100_000.0).is_err());
    let t = TrueAtmosphere { cfg, density_sigmas: f64::NAN, rows: extremes() };
    assert!(t.try_at(10_000.0).is_err());
}

/// Slope jump of a one-sided stencil pair, signed and relative.
fn slope_jump(g: &dyn Fn(f64) -> f64, z0: f64, h: f64) -> f64 {
    let (l, r) = one_sided(g, z0, h);
    (l - r) / r
}

/// The slope jump measured by `assert_continuous` is stencil truncation, not a
/// kink: both 3-point stencils are second order, so if the true derivative is
/// continuous the measured jump falls as h² (ratio 4 per halving of h); a real
/// kink of size K leaves the jump at K for every h (ratio 1). The window
/// [3, 5] around 4 comes from the stencil order: it lets the next, O(h³), term
/// be up to a quarter of the leading one, and rounding (8 ε H/h ≈ 2e-12 at
/// h = 5 m) is far below the jumps of `assert_continuous` (≥ 1e-7 at
/// h = 10 m). A kink of any size above rounding gives a ratio near 1 and
/// fails. The linear fairing (Earth-GRAM eq. 31) is the counterexample: its
/// jump does not shrink.
#[test]
fn c105_slope_jump_vanishes_as_h_squared() {
    for flight in ["flight10", "flight11", "flight13", "flight15"] {
        let cfg = site(space_weather(flight));
        let rho = |z: f64| try_faired(&cfg, z).unwrap().density;
        let t = |z: f64| try_faired(&cfg, z).unwrap().temperature;
        for z0 in [FAIR_LOWER_M, FAIR_UPPER_M] {
            for (name, g) in [("density", &rho as &dyn Fn(f64) -> f64), ("temperature", &t)] {
                for h in [20.0, 10.0] {
                    let ratio = slope_jump(g, z0, h) / slope_jump(g, z0, h / 2.0);
                    println!("C105: {flight} {name} at {z0} m: slope jump ratio h={h}/{} = {ratio:.3}", h / 2.0);
                    assert!((3.0..=5.0).contains(&ratio), "{flight} {name} at {z0} m: ratio {ratio} not second order");
                }
                let j0 = (4.0 * slope_jump(g, z0, 5.0) - slope_jump(g, z0, 10.0)) / 3.0;
                println!("C105: {flight} {name} at {z0} m: Richardson-extrapolated slope jump {j0:.2e}");
            }
        }
    }
    let cfg = site(space_weather("flight10"));
    let us = |z: f64| try_at_geometric(z).unwrap().density;
    let msis = |z: f64| gtd7(&Input::from_space_weather(&cfg.space_weather, z / 1000.0, cfg.glat_deg, cfg.glong_deg), &Switches::default()).density_si();
    let lin = |z: f64| {
        if z > FAIR_UPPER_M {
            msis(z)
        } else {
            let f = (FAIR_UPPER_M - z) / (FAIR_UPPER_M - FAIR_LOWER_M);
            f * us(z) + (1.0 - f) * msis(z)
        }
    };
    let ratio = slope_jump(&lin, FAIR_UPPER_M, 10.0) / slope_jump(&lin, FAIR_UPPER_M, 5.0);
    println!("C105: linear fairing slope jump ratio h=10/5 = {ratio:.3}");
    assert!(!(3.0..=5.0).contains(&ratio), "linear fairing would look continuous: ratio {ratio}");
}
