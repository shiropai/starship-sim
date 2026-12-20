//! C50 — Ship entry guidance: nominal and Monte Carlo (spec §13.6).
//! Pass: with closed-loop bank-angle guidance (re-solved every 2 s), the Ship
//! reaches the flip altitude within `limits.flip_miss` of the target range,
//! and peak stagnation heat flux (Sutton–Graves, C17) and peak dynamic
//! pressure stay below their limits — in the nominal case and in every
//! Monte Carlo run (entry flight-path angle, speed, density and aero
//! dispersions). All settings are design values in data/entry.yaml, fixed
//! before the runs; aero coefficients come from the modified-Newtonian panel
//! model (C14) of a cylinder with the sourced Ship length and diameter.
//! C95 (external audit §4.2 item 4, verification #28): the heat-flux limit is
//! the derived radiative-equilibrium limit limits.heat_flux_tps (358 kW/m²,
//! C76), no longer the unverified 1,000 kW/m² placeholder. With decision 0009
//! (symmetric ±25 % heating band) each peak is classified: "below" if
//! 1.25 × peak ≤ limit, "above" if 0.75 × peak > limit, otherwise "within
//! band". Flip miss and
//! dynamic pressure must pass in every run; the heat verdicts are recorded in
//! data/reports/c50_entry_heat.json (the test fails if the limit or the
//! verdicts change without the report being regenerated).
//! C105 part 3 (Duet D-39, supervisor D-39 review 1): guidance predicts with
//! the onboard `NominalAtmosphere`, the simulation flies through the
//! `TrueAtmosphere`, both from Flight 10's day inputs (data/entry.yaml
//! space_weather.flight10); the truth's density dispersion stays the
//! Monte Carlo `density_scale` (density_sigmas = 0, so it is not counted
//! twice). Entry location: 【找不到】 — no sourced splashdown or hazard-area
//! coordinates for Flights 10–15 were found (SpaceX pages say only "Indian
//! Ocean"; the FAA statements give hazard areas without coordinates), so the
//! site is a stand-in pending the supervisor's answer (ENTRY_SITE_FLAG) and
//! the C50 entry results are report-only.
//! C73 (spec §16): this checkpoint is 待補依據. Values that are now unverified are
//! read from their `placeholder` only so the mechanics regression keeps running;
//! the result is not a physical validation until the inputs get a basis.

#[path = "../support/c95_checks.rs"]
mod c95_checks;
use nalgebra::Vector3;
use starship_core::aero::newtonian::{cylinder, force_over_q};
use starship_core::determinism::SplitMix64;
use starship_core::env::dispersion::{AtmosphereConfig, ExtremeRow, NominalAtmosphere, TrueAtmosphere};
use starship_core::env::nrlmsise00::SpaceWeather;
use starship_core::gnc::entry::{try_guidance, try_loads, try_step, EntryModel, EntryState};

/// Entry location used for the NRLMSISE-00 part of both atmospheres.
const ENTRY_SITE_FLAG: &str =
    "【找不到】 entry location of Flights 10-15 not found from a sourced document; Starbase coordinates (data/vehicle.yaml) used as a stand-in pending the supervisor's ruling; C50 entry results report-only";

fn day_of_year(y: i32, m: usize, d: i32) -> i32 {
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let cum = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    cum[m - 1] + d + i32::from(leap && m > 2)
}

/// Guidance and truth atmospheres for Flight 10's entry day (data/entry.yaml
/// space_weather.flight10; entry UTC = launch + interface_states t_plus).
fn atmospheres(e: &serde_yaml::Value, v: &serde_yaml::Value) -> (NominalAtmosphere, TrueAtmosphere) {
    let sw = &e["space_weather"]["flight10"];
    let f = |k: &str| sw[k]["value"].as_f64().unwrap();
    let note = sw["f107"]["note"].as_str().unwrap();
    let i = note.find("entry day ").expect("f107 note names the entry day") + "entry day ".len();
    let (y, m, d): (i32, usize, i32) = (note[i..i + 4].parse().unwrap(), note[i + 5..i + 7].parse().unwrap(), note[i + 8..i + 10].parse().unwrap());
    let t_plus = e["interface_states"]["flight10"]["t_plus"]["value"].as_f64().unwrap();
    let space_weather = SpaceWeather { iyd: (y % 100) * 1000 + day_of_year(y, m, d), sec: (f("launch_utc_seconds_of_day") + t_plus).rem_euclid(86_400.0), f107a: f("f107a"), f107: f("f107"), ap: [f("ap"); 7] };
    let ls = &v["launch_site"];
    let cfg = AtmosphereConfig { space_weather, glat_deg: ls["starbase_latitude"]["value"].as_f64().unwrap(), glong_deg: ls["starbase_longitude"]["value"].as_f64().unwrap() };
    let ext = yaml("reference/tm2008_ksc_density_extremes.yaml");
    let rows = ext["rows"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| ExtremeRow { altitude_km: r["altitude_km"].as_f64().unwrap(), max_percent: r["max_percent"].as_f64().unwrap(), min_percent: r["min_percent"].as_f64().unwrap() })
        .collect();
    (NominalAtmosphere { cfg }, TrueAtmosphere { cfg, density_sigmas: 0.0, rows })
}

fn yaml(p: &str) -> serde_yaml::Value {
    let text = std::fs::read_to_string(format!("{}/../data/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    serde_yaml::from_str(&text).unwrap()
}
fn val(d: &serde_yaml::Value, a: &str, b: &str) -> f64 {
    d[a][b]["value"].as_f64().or(d[a][b]["placeholder"].as_f64()).unwrap_or_else(|| panic!("{a}.{b}"))
}

/// CL, CD at angle of attack α from the panel model (reference area = sref).
fn aero(len: f64, dia: f64, alpha_deg: f64, sref: f64) -> (f64, f64) {
    let panels = cylinder(0.5 * dia, len, 60, 72);
    let a = alpha_deg.to_radians();
    // Body axis +x; flow at α in the x–z plane, coming from −x/+z towards the belly (−z side faces flow).
    let v = Vector3::new(a.cos(), 0.0, a.sin());
    let (f, _) = force_over_q(&panels, &v, 20.0, 1.4);
    let drag = f.dot(&v);
    let lift_dir = Vector3::new(-a.sin(), 0.0, a.cos());
    (f.dot(&lift_dir) / sref, drag / sref)
}

struct Run {
    miss: f64,
    q_max: f64,
    heat_max: f64,
}

fn fly(e: &serde_yaml::Value, nominal: &EntryModel, truth: &EntryModel, s0: EntryState, guid: &NominalAtmosphere, sim: &TrueAtmosphere) -> Run {
    let target = val(e, "entry", "target_range");
    let h_flip = val(e, "entry", "flip_altitude");
    let mut s = s0;
    let (mut q_max, mut heat_max) = (0.0f64, 0.0f64);
    let mut sigma = try_guidance(&s, nominal, target, h_flip, guid).unwrap();
    let dt = 0.1;
    let mut t = 0.0;
    loop {
        if (t / 2.0f64).fract() < 1e-9 || (t / 2.0f64).fract() > 1.0 - 1e-9 {
            sigma = try_guidance(&s, nominal, target, h_flip, guid).unwrap();
        }
        let n = try_step(&s, sigma, truth, dt, sim).unwrap();
        let (heat, q) = try_loads(&n, truth, sim).unwrap();
        heat_max = heat_max.max(heat);
        q_max = q_max.max(q);
        if n.h <= h_flip {
            let f = (s.h - h_flip) / (s.h - n.h);
            let range = s.range + f * (n.range - s.range);
            return Run { miss: range - target, q_max, heat_max };
        }
        s = n;
        t = ((t + dt) * 10.0).round() / 10.0;
        assert!(t < 5000.0, "entry did not finish");
    }
}

#[test]
fn c50_nominal_and_monte_carlo() {
    let e = yaml("entry.yaml");
    let v = yaml("vehicle.yaml");
    let len = v["ship"]["height_block2"]["value"].as_f64().or(v["ship"]["height_block2"]["placeholder"].as_f64()).unwrap();
    let dia = v["ship"]["diameter"]["value"].as_f64().or(v["ship"]["diameter"]["placeholder"].as_f64()).unwrap();
    let sref = val(&e, "vehicle", "reference_area");
    assert!((sref - len * dia).abs() < 0.5, "reference area must be length × diameter");
    let (cl, cd) = aero(len, dia, val(&e, "vehicle", "angle_of_attack"), sref);
    println!("C50: panel aero at α {}°: CL {cl:.3}, CD {cd:.3}, L/D {:.3}", val(&e, "vehicle", "angle_of_attack"), cl / cd);
    let model = EntryModel {
        mass: val(&e, "vehicle", "entry_mass"),
        sref,
        cl,
        cd,
        nose_radius: val(&e, "vehicle", "nose_radius"),
        wall_enthalpy: val(&e, "vehicle", "wall_enthalpy"),
        density_scale: 1.0,
        aero_scale_l: 1.0,
        aero_scale_d: 1.0,
    };
    let s0 = EntryState {
        h: val(&e, "entry", "interface_altitude"),
        range: 0.0,
        v: val(&e, "entry", "interface_speed"),
        gamma: val(&e, "entry", "interface_fpa").to_radians(),
    };
    let (miss_lim, q_lim) = (val(&e, "limits", "flip_miss"), val(&e, "limits", "dynamic_pressure"));
    assert!(e["limits"]["heat_flux"].is_null(), "the unverified 1 MW/m² placeholder must not come back");
    assert_eq!(e["limits"]["heat_flux_tps"]["status"].as_str(), Some("analog"));
    let heat_lim = e["limits"]["heat_flux_tps"]["value"].as_f64().unwrap();
    // Decision 0009's band is symmetric (re-audit #25): certainly above only
    // if even 0.75 × peak exceeds the limit.
    let verdict = |q: f64| c95_checks::heat_verdict(q, heat_lim);

    let (guid, sim) = atmospheres(&e, &v);
    println!("C50: entry site: {ENTRY_SITE_FLAG}");
    let nom = fly(&e, &model, &model, s0, &guid, &sim);
    println!("C50: nominal: flip miss {:.1} m, peak heat {:.0} kW/m² ({} the {:.0} kW/m² limit), peak q {:.1} kPa", nom.miss, nom.heat_max / 1e3, verdict(nom.heat_max), heat_lim / 1e3, nom.q_max / 1e3);
    assert!(nom.miss.abs() <= miss_lim && nom.q_max <= q_lim);

    let runs = val(&e, "monte_carlo", "runs") as usize;
    let mut rng = SplitMix64(50);
    let (mut worst_miss, mut worst_heat, mut worst_q) = (0.0f64, 0.0f64, 0.0f64);
    let mut fails = 0;
    let (mut n_above, mut n_band, mut n_below) = (0, 0, 0);
    for _ in 0..runs {
        let mut truth = model;
        truth.density_scale = 1.0 + val(&e, "monte_carlo", "density_scale") * rng.next_signed();
        truth.aero_scale_l = 1.0 + val(&e, "monte_carlo", "aero_scale") * rng.next_signed();
        truth.aero_scale_d = 1.0 + val(&e, "monte_carlo", "aero_scale") * rng.next_signed();
        let mut s = s0;
        s.gamma += val(&e, "monte_carlo", "sigma_fpa").to_radians() * rng.gaussian();
        s.v += val(&e, "monte_carlo", "sigma_speed") * rng.gaussian();
        let r = fly(&e, &model, &truth, s, &guid, &sim);
        worst_miss = worst_miss.max(r.miss.abs());
        worst_heat = worst_heat.max(r.heat_max);
        worst_q = worst_q.max(r.q_max);
        if r.miss.abs() > miss_lim || r.q_max > q_lim {
            fails += 1;
        }
        match verdict(r.heat_max) {
            "below" => n_below += 1,
            "above" => n_above += 1,
            _ => n_band += 1,
        }
    }
    println!(
        "C50: Monte Carlo {runs} runs: failures {fails}; worst flip miss {worst_miss:.0} m (limit {miss_lim}), worst heat {:.0} kW/m² (limit {:.0}), worst q {:.1} kPa (limit {:.1})",
        worst_heat / 1e3,
        heat_lim / 1e3,
        worst_q / 1e3,
        q_lim / 1e3
    );
    assert_eq!(fails, 0);
    println!("C50: heat verdicts (decision 0009 band): nominal {}, Monte Carlo above {n_above}, within band {n_band}, below {n_below}", verdict(nom.heat_max));
    let text = format!(
        "{{\n \"note\": \"C50 heat-flux verdicts against limits.heat_flux_tps with decision 0009 (+/-25 %): below if 1.25 x peak <= limit, above if 0.75 x peak > limit, otherwise within band. Inputs (angle of attack, mass, nose radius) are still unverified placeholders, so this is a report of the mechanics regression, not a physical verdict (C50 is pending a basis). Atmosphere (D-39): guidance NominalAtmosphere, simulation TrueAtmosphere, Flight 10 day inputs; entry location not found (Starbase stand-in), so the entry results are report-only.\",\n \"limit_W_m2\": {heat_lim:.0},\n \"nominal_peak_W_m2\": {:.0},\n \"nominal_verdict\": \"{}\",\n \"monte_carlo\": {{\"runs\": {runs}, \"above\": {n_above}, \"within_band\": {n_band}, \"below\": {n_below}, \"worst_peak_W_m2\": {worst_heat:.0}}}\n}}\n",
        nom.heat_max,
        verdict(nom.heat_max)
    );
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/reports/c50_entry_heat.json");
    if std::env::var("UPDATE_C50").is_ok() {
        std::fs::write(path, &text).unwrap();
    }
    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "c50_entry_heat.json out of date (UPDATE_C50=1)");
}
