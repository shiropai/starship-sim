//! C105 / C98 (D-105): virtual-temperature density in the flight-day truth
//! atmosphere (`TrueAtmosphere::try_at_moist_profile`,
//! core/src/env/sounding.rs).
//!
//! Formulas, each checked here against its source as written:
//! - NASA/TM-2008-215633 (NTRS 20090022159) eq. (3.1), p. 3-4, defines the
//!   virtual temperature (ρ = p M₀ / (R* T_v), w the mixing ratio, g/g). Its
//!   approximation T (1 + 0.61 w) is 2.9e-4 off at w = 0.0205 (D-105 review
//!   1), so the code uses the exact form T_v = T (1 + w/ε) / (1 + w), with
//!   ε = 0.62197 from the coefficient 621.97 of eq. (6.5)【推導】; it is
//!   checked here against the density summed from Dalton's partial pressures.
//! - w = q / (1 − q) from ERA5 specific humidity (definitions, TM-2008 § 6.2,
//!   p. 6-3)【推導】.
//! - Flight 15 radiosonde: TM-2008 eq. (6.3), p. 6-4,
//!   log10 e = −2949.1/T_D − 5.028 log10 T_D + 23.832 (e in mb), and
//!   eq. (6.5), r = 621.97 e / (p − e) (g/kg), recomputed here from the
//!   temperature and dewpoint depression in
//!   data/reports/c105_virtual_temperature.json.
//!
//! Pass conditions:
//! - Counterexample: with every mixing ratio 0 the moist truth equals the
//!   dry `try_at_profile` bit for bit at every height, on every flight.
//! - At each ERA5 level of the liftoff profile the moist density is
//!   ρ_dry (1 + w) / (1 + w/ε) of that level (relative 1e-9, the height round
//!   trip of the level), and below the dry density near the ground.
//! - The report is what tools/c105_virtual_temperature.py writes: every ERA5
//!   entry and every Flight 15 w recomputed here (relative 1e-8).
//! - The nominal atmosphere (US1976 to 86 km, flight computer) is not
//!   changed: `NominalAtmosphere` density equals the US1976 density.
//! - Dry-air edge (sounding.rs module notes): the correction left out where
//!   the humidity stops (ERA5 top level, highest radiosonde dewpoint) is
//!   below 1e-4 of the density on every profile.
//! - Report only (printed): the largest relative density change per flight.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use starship_core::env::dispersion::{try_faired, AtmosphereConfig, NominalAtmosphere, TrueAtmosphere};
use starship_core::env::nrlmsise00::SpaceWeather;
use starship_core::env::sounding::{
    dry_density, mixing_ratio_from_specific_humidity, moist_density, moist_profile_at, time_blend, virtual_temperature, FlightProfile,
    MoistProfile, ProfileLevel, ERA5_FLAG, EPSILON_WATER,
};
use starship_core::env::us1976;

fn path(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}

fn yaml(p: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(path(p)).unwrap()).unwrap()
}

fn report() -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(path("data/reports/c105_virtual_temperature.json")).unwrap()).unwrap()
}

/// ε of TM-2008-215633 eq. (6.5), p. 6-4 (621.97 g/kg), written here
/// independently of the code's constant.
const EPS: f64 = 621.97 / 1000.0;

/// Relative density change of the humidity, (ρ_dry − ρ_moist) / ρ_dry.
fn rel(w: f64) -> f64 {
    1.0 - (1.0 + w) / (1.0 + w / EPS)
}

fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * b.abs().max(1e-30)
}

/// (valid time, levels sorted by height, mixing ratios) of each analysis of a flight.
fn era5(flight: u32) -> (Vec<(String, Vec<ProfileLevel>, Vec<f64>)>, String) {
    let csv = std::fs::read_to_string(path("data/reference/era5/flight_day_profiles.csv")).unwrap();
    let head: Vec<&str> = csv.lines().next().unwrap().split(',').collect();
    assert_eq!(head.last(), Some(&"q_kgkg"));
    let mut out: Vec<(String, Vec<(ProfileLevel, f64)>)> = Vec::new();
    let mut liftoff = String::new();
    for line in csv.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        if c[0].parse::<u32>().unwrap() != flight {
            continue;
        }
        liftoff = c[1].to_string();
        let l = ProfileLevel { p_pa: c[3].parse::<f64>().unwrap() * 100.0, zh_m: c[4].parse().unwrap(), t_k: c[5].parse().unwrap() };
        let w = mixing_ratio_from_specific_humidity(c[8].parse().unwrap());
        match out.iter_mut().find(|(t, _)| t == c[2]) {
            Some((_, v)) => v.push((l, w)),
            None => out.push((c[2].to_string(), vec![(l, w)])),
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    let v = out
        .into_iter()
        .map(|(t, mut v)| {
            v.sort_by(|a, b| a.0.zh_m.partial_cmp(&b.0.zh_m).unwrap());
            (t, v.iter().map(|x| x.0).collect(), v.iter().map(|x| x.1).collect())
        })
        .collect();
    (v, liftoff)
}

fn minutes(t: &str) -> i64 {
    let n = |a: usize, b: usize| t[a..b].parse::<i64>().unwrap();
    n(8, 10) * 1440 + n(11, 13) * 60 + n(14, 16)
}

/// Liftoff moist profile: both analyses blended in time (levels with
/// `time_blend`, w linearly with the same weight【推導】).
fn moist_liftoff(flight: u32) -> MoistProfile {
    let (a, lift) = era5(flight);
    assert_eq!(a.len(), 2);
    let (t0, t1, tl) = (minutes(&a[0].0), minutes(&a[1].0), minutes(&lift));
    let (t0, t1) = if t1 < t0 { (t0, t1 + 1440 * 31) } else { (t0, t1) };
    let tl = if tl < t0 { tl + 1440 * 31 } else { tl };
    let wt = (tl - t0) as f64 / (t1 - t0) as f64;
    let levels = time_blend(&a[0].1, &a[1].1, wt).unwrap();
    let w = a[0].2.iter().zip(&a[1].2).map(|(x, y)| x + wt * (y - x)).collect();
    let f = yaml("data/reference/flight_day_soundings/fairing.yaml");
    MoistProfile {
        profile: FlightProfile { levels, band_m: f["band_m"]["value"].as_f64().unwrap(), below_lowest_m: f["below_lowest_m"]["value"].as_f64().unwrap(), flag: ERA5_FLAG },
        mixing_ratio: w,
    }
}

fn config() -> AtmosphereConfig {
    let e = yaml("data/entry.yaml");
    let sw = &e["space_weather"]["flight13"];
    let v = |k: &str| sw[k]["value"].as_f64().unwrap();
    let ls = &yaml("data/vehicle.yaml")["launch_site"];
    AtmosphereConfig {
        // Flight 13 day inputs (2026-07-24, day 205); only heights above the
        // profile top depend on them.
        space_weather: SpaceWeather { iyd: 26205, sec: v("launch_utc_seconds_of_day"), f107a: v("f107a"), f107: v("f107"), ap: [v("ap"); 7] },
        glat_deg: ls["starbase_latitude"]["value"].as_f64().unwrap(),
        glong_deg: ls["starbase_longitude"]["value"].as_f64().unwrap(),
    }
}

fn truth() -> TrueAtmosphere {
    TrueAtmosphere { cfg: config(), density_sigmas: 0.0, rows: Vec::new() }
}

/// Geodetic latitude of Starbase [rad] (data/vehicle.yaml), as in the atmosphere
/// model's site.
fn lat() -> f64 {
    let v: serde_yaml::Value = serde_yaml::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../data/vehicle.yaml")).unwrap()).unwrap();
    v["launch_site"]["starbase_latitude"]["value"].as_f64().unwrap().to_radians()
}

/// Height of geopotential height `h` with the gravity of the site (D-112;
/// checked in C105_geopotential_height.rs).
fn geometric(h: f64) -> f64 {
    unwrapped::geometric_height(h, lat())
}

#[test]
fn c105_moist_formulas_are_tm2008() {
    assert!(close(EPSILON_WATER, EPS, 1e-15));
    assert!(close(virtual_temperature(300.0, 0.01), 300.0 * (1.0 + 0.01 / EPS) / 1.01, 1e-15));
    assert_eq!(mixing_ratio_from_specific_humidity(0.02), 0.02 / 0.98);
    for (p, t) in [(101_325.0, 288.15), (50_000.0, 252.0), (1_000.0, 230.0)] {
        assert_eq!(moist_density(p, t, 0.0).to_bits(), dry_density(p, t).to_bits(), "w = 0 must be the dry density");
        // Independent: Dalton's law, vapour pressure e = p w / (ε + w), each
        // part an ideal gas, M_w = ε M₀.
        for w in [0.001, 0.015, 0.0205] {
            let e = p * w / (EPS + w);
            let want = ((p - e) * us1976::m0() + e * EPS * us1976::m0()) / (us1976::R_STAR * t);
            assert!(close(moist_density(p, t, w), want, 1e-13), "p {p} t {t} w {w}");
        }
    }
    // Counterexample: the approximation of eq. (3.1) would miss the module's
    // own 1e-4 threshold at w = 0.0205 (review 1: about 2.9e-4).
    let w = 0.0205;
    let approx = 1.0 / (1.0 + 0.61 * w);
    let exact = (1.0 + w) / (1.0 + w / EPS);
    assert!((approx - exact).abs() > 1e-4 && (approx - exact).abs() < 4e-4, "{}", approx - exact);
}

#[test]
fn c105_moist_with_zero_humidity_is_the_dry_truth() {
    let atm = truth();
    for f in 7..=14 {
        let m = moist_liftoff(f);
        let dry = MoistProfile { profile: m.profile.clone(), mixing_ratio: vec![0.0; m.mixing_ratio.len()] };
        let top = geometric(m.profile.levels.last().unwrap().zh_m);
        let bottom = geometric(m.profile.levels[0].zh_m);
        let mut z = bottom;
        let mut n = 0;
        while z < top + 20_000.0 {
            let a = atm.try_at_moist_profile(&dry, z).unwrap();
            let b = atm.try_at_profile(&m.profile, z).unwrap();
            assert_eq!(a.density.to_bits(), b.density.to_bits(), "flight {f}, z {z}");
            assert_eq!(a.temperature.to_bits(), b.temperature.to_bits(), "flight {f}, z {z}");
            z += 250.0;
            n += 1;
        }
        assert!(n > 100);
        // With the humidity the density near the ground is lower.
        let wet = atm.try_at_moist_profile(&m, bottom + 10.0).unwrap();
        let dryp = atm.try_at_profile(&m.profile, bottom + 10.0).unwrap();
        assert!(wet.density < dryp.density, "flight {f}");
    }
}

#[test]
fn c105_moist_density_at_each_level() {
    for f in 7..=14 {
        let m = moist_liftoff(f);
        for (l, w) in m.profile.levels.iter().zip(&m.mixing_ratio) {
            // The top level itself, round-tripped through the height
            // conversion, can land a hair above the profile: read it 1 µm lower.
            let (t, rho, wi) = moist_profile_at(&m, geometric(l.zh_m), lat()).or_else(|| moist_profile_at(&m, geometric(l.zh_m) - 1e-6, lat())).unwrap();
            assert!(close(t, l.t_k, 1e-9) && close(wi, *w, 1e-9), "flight {f} level {}", l.p_pa);
            let want = l.p_pa * us1976::m0() / (us1976::R_STAR * l.t_k) * (1.0 + w) / (1.0 + w / EPS);
            assert!(close(rho, want, 1e-9), "flight {f} level {}: {rho} vs {want}", l.p_pa);
        }
    }
}

#[test]
fn c105_moist_report_recomputes() {
    let r = report();
    for e in r["era5"].as_array().unwrap() {
        let f = e["flight"].as_u64().unwrap() as u32;
        let vt = e["valid_time_utc"].as_str().unwrap();
        let (a, _) = era5(f);
        let (_, lv, ws) = a.iter().find(|x| x.0 == vt).unwrap();
        let (i, wmax) = ws.iter().enumerate().fold((0, 0.0), |b, (i, w)| if *w > b.1 { (i, *w) } else { b });
        assert!(close(e["max_rel_density_change"].as_f64().unwrap(), rel(wmax), 1e-8), "flight {f} {vt}");
        assert_eq!(e["at_level_hpa"].as_f64().unwrap(), (lv[i].p_pa / 100.0).round());
        assert!(close(e["w_top"].as_f64().unwrap(), *ws.last().unwrap(), 1e-8));
        assert!(rel(*ws.last().unwrap()) < 1e-4, "flight {f} {vt}: dry-air edge");
        println!("C105 moist: flight {f} {vt}: largest density change {:.3} % at {} hPa; dry-air edge (top) {:.2e}", 100.0 * rel(wmax), e["at_level_hpa"], rel(*ws.last().unwrap()));
    }
    assert_eq!(r["era5"].as_array().unwrap().len(), 16);
    let s = r["flight15_igra"].as_array().unwrap();
    assert_eq!(s.len(), 2);
    for snd in s {
        let lv = snd["levels"].as_array().unwrap();
        let mut top = None;
        for (i, l) in lv.iter().enumerate() {
            let p = l["p_pa"].as_f64().unwrap();
            let t = l["t_k"].as_f64().unwrap();
            let w = l["w"].as_f64().unwrap();
            match l["dpdp_k"].as_f64() {
                Some(dp) => {
                    let td = t - dp;
                    let e = 10f64.powf(-2949.1 / td - 5.028 * td.log10() + 23.832);
                    let want = 621.97 * e / (p / 100.0 - e) / 1000.0;
                    assert!(close(w, want, 1e-8), "{}: level {p}: {w} vs {want}", snd["nominal_utc"]);
                    top = Some(i);
                }
                None => assert!(w >= 0.0 && l["w_source"].as_str().is_some()),
            }
        }
        let top = top.unwrap();
        assert!(lv[top + 1..].iter().all(|l| l["w"].as_f64() == Some(0.0)), "dry above the highest dewpoint");
        let edge = rel(lv[top]["w"].as_f64().unwrap());
        assert!(edge < 1e-4, "{}: dry-air edge {edge}", snd["nominal_utc"]);
        assert!(close(snd["dry_edge_rel_density_change"].as_f64().unwrap(), edge, 1e-8));
        let mx = lv.iter().map(|l| rel(l["w"].as_f64().unwrap())).fold(0.0, f64::max);
        assert!(close(snd["max_rel_density_change"].as_f64().unwrap(), mx, 1e-8));
        println!("C105 moist: flight 15 {}: largest density change {:.3} %; dry-air edge at {} Pa: {:.2e}", snd["nominal_utc"], 100.0 * mx, lv[top]["p_pa"], edge);
    }
}

#[test]
fn c105_moist_nominal_atmosphere_unchanged() {
    let cfg = config();
    let nominal = NominalAtmosphere { cfg: cfg.clone() };
    for z in [0.0, 5_000.0, 11_000.0, 20_000.0, 50_000.0, 79_000.0] {
        let a = nominal.try_at(z).unwrap();
        let b = try_faired(&cfg, z).unwrap();
        assert_eq!(a.density.to_bits(), b.density.to_bits());
        let us = us1976::try_at_geometric(z).unwrap().density;
        assert!(close(a.density, us, 1e-12), "z {z}: nominal {} vs US1976 {us}", a.density);
    }
}
