//! C105 (Duet D-86): the truth atmosphere of a flight is the flight-day
//! profile, not US1976 (supervisor D-72 review 1).
//! Pass: the profiles are recomputed by tools/c105_flight_soundings.py (IGRA)
//! and data/reference/era5 (ERA5, SHA-256 checked against its manifest); the
//! junction above the profile top is continuous in value and slope; the
//! nominal atmosphere is unchanged; truth carries its data flags.
//!
//! Independent checks (not the code's own formulas):
//! * ERA5 against the IGRA radiosonde of the same day (NOAA NCEI): the ERA5
//!   truth must be closer to the sounding than US1976. This is a consistency
//!   check, not an independent one: ERA5 assimilates this station's
//!   soundings (D-86 review 1 R1). The RMS itself is reported only.
//! * Hydrostatic balance of ERA5's own levels: −Δp/Δh between two levels
//!   against ρ̄ g₀ from the dry-air density; ERA5 computes heights with the
//!   virtual temperature, so the difference bounds the dry-air【推導】.
//! * The nominal atmosphere against US1976 (us1976::at_geometric) directly.
//!
//! Thresholds are derived where they are used. Day inputs for NRLMSISE-00
//! above the profile come from data/entry.yaml, which has them for every
//! flight since D-97 (only heights above the profile top, 31 – 47 km and up,
//! depend on them). A flight without its own would use Flight 13's, carry
//! OTHER_DAY_SPACE_WEATHER_FLAG and be listed; the test checks that none does
//! (D-86 review 1 R2).

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use starship_core::env::dispersion::{try_faired, AtmosphereConfig, CvRow, NominalAtmosphere, TrueAtmosphere};
use starship_core::env::nrlmsise00::SpaceWeather;
use starship_core::env::sounding::{
    check_profile, dry_density, profile_at, time_blend, FlightProfile, ProfileLevel, ERA5T_FLAG, ERA5_FLAG, NO_LIFTOFF_FLAG,
    OTHER_DAY_SPACE_WEATHER_FLAG,
};
use starship_core::env::us1976;

fn path(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}

fn yaml(p: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(path(p)).unwrap()).unwrap()
}

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for c in m.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([c[4 * i], c[4 * i + 1], c[4 * i + 2], c[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// Minutes since 2000-01-01T00:00Z of "YYYY-MM-DDTHH:MMZ".
fn minutes(t: &str) -> i64 {
    let n = |a: usize, b: usize| t[a..b].parse::<i64>().unwrap();
    let (y, mo, d) = (n(0, 4), n(5, 7), n(8, 10));
    let cum = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    let leap = |y: i64| (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let mut days = (2000..y).map(|y| if leap(y) { 366 } else { 365 }).sum::<i64>() + cum[(mo - 1) as usize] + d - 1;
    if mo > 2 && leap(y) {
        days += 1;
    }
    days * 1440 + n(11, 13) * 60 + n(14, 16)
}


/// Liftoff "YYYY-MM-DDTHH:MMZ" of a flight, from the ERA5 flight-day file.
fn liftoff_utc(flight: u32) -> String {
    let csv = era5_csv();
    let row = csv.lines().find(|l| l.starts_with(&format!("{flight},"))).unwrap_or_else(|| panic!("flight {flight} not in the ERA5 file"));
    row.split(',').nth(1).unwrap().to_string()
}

/// UTC day and second of liftoff: from the ERA5 flight-day file; Flight 15 is
/// not in it, so the day of its first launch-day sounding and the launch
/// second of data/entry.yaml (unofficial).
fn liftoff(flight: u32, entry: &serde_yaml::Value) -> (String, f64) {
    if ERA5_FLIGHTS.contains(&flight) {
        let t = liftoff_utc(flight);
        return (t[0..10].to_string(), 3600.0 * t[11..13].parse::<f64>().unwrap() + 60.0 * t[14..16].parse::<f64>().unwrap());
    }
    let s = soundings();
    let first = s["soundings"].as_array().unwrap().iter().find(|x| x["flight"] == flight).unwrap();
    let second = entry["space_weather"][format!("flight{flight}").as_str()]["launch_utc_seconds_of_day"]["value"].as_f64().unwrap();
    (first["nominal_utc"].as_str().unwrap()[0..10].to_string(), second)
}

fn day_of_year(y: i32, m: u32, d: u32) -> i32 {
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let cum = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    cum[(m - 1) as usize] + d as i32 + i32::from(leap && m > 2)
}

/// The flight whose NRLMSISE-00 day inputs are used, and the flag when it is
/// another flight's: the flight's own entry in data/entry.yaml if there is
/// one, otherwise Flight 13's with OTHER_DAY_SPACE_WEATHER_FLAG (see module
/// notes). Decided from the file, not from a list in this test.
fn space_weather_source(flight: u32) -> (u32, Option<&'static str>) {
    space_weather_source_in(&yaml("data/entry.yaml"), flight)
}

fn space_weather_source_in(e: &serde_yaml::Value, flight: u32) -> (u32, Option<&'static str>) {
    if e["space_weather"][format!("flight{flight}").as_str()].is_mapping() {
        (flight, None)
    } else {
        (13, Some(OTHER_DAY_SPACE_WEATHER_FLAG))
    }
}

/// NRLMSISE-00 day inputs of a flight at liftoff, from data/entry.yaml (see
/// module notes): flight<N>_liftoff where the entry falls on the next UTC day,
/// otherwise flight<N>. The day must be that of the liftoff for every flight.
fn space_weather(flight: u32) -> SpaceWeather {
    let source = space_weather_source(flight).0;
    let e = yaml("data/entry.yaml");
    let own = &e["space_weather"][format!("flight{source}_liftoff").as_str()];
    let sw = if own.is_mapping() { own } else { &e["space_weather"][format!("flight{source}").as_str()] };
    let v = |k: &str| sw[k]["value"].as_f64().unwrap();
    let (date, (day, sec)) = (sw["msis_day"].as_str().unwrap(), liftoff(source, &e));
    assert_eq!(date, day, "flight {source}: inputs are not for the liftoff day");
    let (y, m, d) = (date[0..4].parse().unwrap(), date[5..7].parse().unwrap(), date[8..10].parse().unwrap());
    SpaceWeather { iyd: (y % 100) * 1000 + day_of_year(y, m, d), sec, f107a: v("f107a"), f107: v("f107"), ap: [v("ap"); 7] }
}

fn density_cv() -> Vec<CvRow> {
    yaml("data/reference/tm2008_table3_15.yaml")["rows"]
        .as_sequence()
        .unwrap()
        .iter()
        .map(|r| CvRow {
            altitude_km: r["altitude_km"].as_f64().unwrap(),
            cv_percent: r["cv_density_percent"].as_f64().unwrap(),
        })
        .collect()
}

fn truth(flight: u32, k: f64) -> TrueAtmosphere {
    let ls = &yaml("data/vehicle.yaml")["launch_site"];
    TrueAtmosphere {
        cfg: AtmosphereConfig {
            space_weather: space_weather(flight),
            glat_deg: ls["starbase_latitude"]["value"].as_f64().unwrap(),
            glong_deg: ls["starbase_longitude"]["value"].as_f64().unwrap(),
        },
        density_sigmas: k,
        rows: density_cv(),
    }
}

/// (band_m, below_lowest_m) from data/reference/flight_day_soundings/fairing.yaml.
fn fairing() -> (f64, f64) {
    let f = yaml("data/reference/flight_day_soundings/fairing.yaml");
    for k in ["band_m", "below_lowest_m"] {
        assert_eq!(f[k]["label"].as_str(), Some("【推導】"), "{k} must carry its label");
        assert!(!f[k]["reason"].as_str().unwrap_or("").is_empty(), "{k} must give its reason");
    }
    (f["band_m"]["value"].as_f64().unwrap(), f["below_lowest_m"]["value"].as_f64().unwrap())
}

/// The ERA5 flight-day CSV, checked against the SHA-256 in manifest.yaml.
fn era5_csv() -> String {
    let man = yaml("data/reference/era5/manifest.yaml");
    let want = man["outputs"]["flight_day_profiles.csv"].as_str().expect("manifest sha256 of flight_day_profiles.csv");
    let bytes = std::fs::read(path("data/reference/era5/flight_day_profiles.csv")).unwrap();
    assert_eq!(sha256_hex(&bytes), want, "flight_day_profiles.csv does not match manifest.yaml");
    String::from_utf8(bytes).unwrap()
}

/// The two bracketing ERA5 analyses of a flight (levels sorted by height)
/// and the time weight of liftoff between them.
fn era5_analyses(csv: &str, flight: u32) -> (Vec<ProfileLevel>, Vec<ProfileLevel>, f64) {
    let mut times: Vec<(String, Vec<ProfileLevel>)> = Vec::new();
    let mut liftoff = String::new();
    for line in csv.lines().skip(1) {
        let c: Vec<&str> = line.split(',').collect();
        if c[0].parse::<u32>().unwrap() != flight {
            continue;
        }
        liftoff = c[1].to_string();
        let l = ProfileLevel { p_pa: c[3].parse::<f64>().unwrap() * 100.0, zh_m: c[4].parse().unwrap(), t_k: c[5].parse().unwrap() };
        match times.iter_mut().find(|(t, _)| t == c[2]) {
            Some((_, v)) => v.push(l),
            None => times.push((c[2].to_string(), vec![l])),
        }
    }
    assert_eq!(times.len(), 2, "flight {flight}: two bracketing analyses");
    times.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, v) in times.iter_mut() {
        v.sort_by(|a, b| a.zh_m.partial_cmp(&b.zh_m).unwrap());
    }
    let (t0, t1, tl) = (minutes(&times[0].0), minutes(&times[1].0), minutes(&liftoff));
    assert!(t0 <= tl && tl <= t1, "flight {flight}: liftoff between the analyses");
    let w = (tl - t0) as f64 / (t1 - t0) as f64;
    (times[0].1.clone(), times[1].1.clone(), w)
}

const ERA5_FLIGHTS: [u32; 8] = [7, 8, 9, 10, 11, 12, 13, 14];

fn era5_flag(flight: u32) -> &'static str {
    // manifest era5t_note: "the 2026 flight-day profiles (Flights 12-14) ... may be ERA5T".
    if flight >= 12 { ERA5T_FLAG } else { ERA5_FLAG }
}

fn era5_profile(csv: &str, flight: u32) -> FlightProfile {
    let (a, b, w) = era5_analyses(csv, flight);
    let (band_m, below_lowest_m) = fairing();
    FlightProfile { levels: time_blend(&a, &b, w).unwrap(), band_m, below_lowest_m, flag: era5_flag(flight) }
}

fn soundings() -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(path("data/reference/flight_day_soundings/soundings.json")).unwrap()).unwrap()
}

fn sounding_levels(s: &serde_json::Value) -> Vec<ProfileLevel> {
    s["levels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| ProfileLevel { p_pa: l["p_pa"].as_f64().unwrap(), zh_m: l["zh_m"].as_f64().unwrap(), t_k: l["t_k"].as_f64().unwrap() })
        .collect()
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
fn soundings_file_matches_the_tool_pins_and_flags() {
    let s = soundings();
    assert_eq!(s["script"].as_str(), Some("tools/c105_flight_soundings.py"));
    let tool = std::fs::read_to_string(path("tools/c105_flight_soundings.py")).unwrap();
    let list = s["soundings"].as_array().unwrap();
    assert_eq!(list.len(), 10, "Flights 7-14 one sounding each, Flight 15 two");
    for x in list {
        let flight = x["flight"].as_u64().unwrap();
        let key = format!("'{} {}': '{}'", flight, x["nominal_utc"].as_str().unwrap(), x["raw_sha256"].as_str().unwrap());
        assert!(tool.contains(&key), "pin {key} missing from the tool");
        let levels = sounding_levels(x);
        assert_eq!(levels.len() as u64, x["n_levels_kept"].as_u64().unwrap());
        assert!(levels.windows(2).all(|w| w[1].zh_m > w[0].zh_m), "flight {flight}: heights strictly increasing");
        let flag = x["flag"].as_str();
        if flight == 15 {
            assert!(flag.unwrap_or("").contains("【無升空時刻】"), "Flight 15 carries 【無升空時刻】");
        } else {
            assert!(flag.is_none(), "flight {flight}: no flag");
        }
        assert!(!x["why"].as_str().unwrap_or("").is_empty(), "flight {flight}: why this sounding");
    }
    let f15: Vec<_> = list.iter().filter(|x| x["flight"] == 15).collect();
    assert_eq!(f15.len(), 2, "Flight 15: both soundings of the launch day");
}

#[test]
fn stored_levels_are_reproduced_exactly() {
    let csv = era5_csv();
    let s = soundings();
    let (band_m, below_lowest_m) = fairing();
    let mut profiles: Vec<FlightProfile> = ERA5_FLIGHTS.iter().map(|&f| era5_profile(&csv, f)).collect();
    for x in s["soundings"].as_array().unwrap().iter().filter(|x| x["flight"] == 15) {
        profiles.push(FlightProfile { levels: sounding_levels(x), band_m, below_lowest_m, flag: NO_LIFTOFF_FLAG });
    }
    for p in &profiles {
        check_profile(p).unwrap();
        let top = p.levels.len() - 1;
        for (i, l) in p.levels.iter().enumerate() {
            // The top level is checked 1 mm below: the h → z → h round trip
            // can land a few ulp above it, where the profile has no value.
            let h = if i == top { l.zh_m - 1e-3 } else { l.zh_m };
            let (t, rho) = profile_at(p, geometric(h), lat()).unwrap();
            // T is linear in h: 1 mm moves it by |dT/dh| × 1e-3 ≤ 0.1 K/m × 1e-3.
            let tol = if i == top { 1e-4 } else { 1e-9 };
            assert!((t - l.t_k).abs() < tol, "{}: level {i} T {t} vs {}", p.flag, l.t_k);
            let want = dry_density(l.p_pa, l.t_k);
            // ρ ∝ p/T: 1 mm is 1.2e-7 of a 8 km scale height, plus the T term.
            assert!(((rho - want) / want).abs() < if i == top { 1e-6 } else { 1e-12 }, "{}: level {i} rho", p.flag);
        }
    }
}

#[test]
fn dry_density_follows_the_ideal_gas_law_of_us1976() {
    // US1976 sea level: p0 = 101325 Pa, T0 = 288.15 K, rho0 = 1.2250 kg/m3
    // (NOAA-S/T 76-1562, Table I, 0 m); 5 significant digits printed.
    let rho = dry_density(101_325.0, 288.15);
    assert!((rho - 1.2250).abs() < 0.5e-4, "rho0 {rho}");
}

#[test]
fn era5_levels_are_in_hydrostatic_balance_with_the_dry_density() {
    let csv = era5_csv();
    let mut worst: f64 = 0.0;
    for &f in &ERA5_FLIGHTS {
        let p = era5_profile(&csv, f);
        for w in p.levels.windows(2) {
            let dh = w[1].zh_m - w[0].zh_m;
            let dpdh = -(w[1].p_pa - w[0].p_pa) / dh;
            // Mean density of the layer for T linear and ln p linear in h:
            // the midpoint of the profile's own interpolation.
            let (_, rho_mid) = profile_at(&p, geometric(w[0].zh_m + dh / 2.0), lat()).unwrap();
            let r = dpdh / (rho_mid * us1976::G0_PRIME) - 1.0;
            worst = worst.max(r.abs());
            // Bound: water vapour makes Tv ≈ T (1 + 0.61 q) (virtual
            // temperature, Wallace & Hobbs, Atmospheric Science 2nd ed., ch. 3);
            // q ≤ 0.022 kg/kg at the surface (a 26 °C dew point, Gulf coast
            // summer【推導】) gives 1.3 %. The midpoint density of an isothermal
            // layer of ln p thickness x gives the ratio 2 sinh(x/2)/x ≈ 1 + x²/24;
            // ERA5's thickest layer is 2 → 1 hPa, x = ln 2, so 2.0 %. Sum 3.4 %.
            assert!(r.abs() < 0.034, "flight {f}, {} hPa: hydrostatic ratio off by {r}", w[0].p_pa / 100.0);
        }
    }
    println!("ERA5 hydrostatic check, worst |-dp/dh / (rho g0) - 1| = {worst:.4}");
}

#[test]
fn era5_truth_is_closer_to_the_radiosonde_than_us1976() {
    let csv = era5_csv();
    let s = soundings();
    for &f in &ERA5_FLIGHTS {
        let p = era5_profile(&csv, f);
        let atm = truth(f, 0.0);
        let snd = s["soundings"].as_array().unwrap().iter().find(|x| x["flight"] == f).unwrap();
        let (mut se_truth, mut se_std, mut n) = (0.0, 0.0, 0);
        for l in sounding_levels(snd) {
            // Compare from 1 km (above the boundary layer the time offset of
            // the sounding matters less) to the sounding top.
            if l.zh_m < 1000.0 {
                continue;
            }
            let z = geometric(l.zh_m);
            let tr = atm.try_at_profile(&p, z).unwrap();
            let st = us1976::at_geometric(z).unwrap();
            se_truth += (tr.temperature - l.t_k).powi(2);
            se_std += (st.temperature - l.t_k).powi(2);
            n += 1;
        }
        let (rt, rs) = ((se_truth / n as f64).sqrt(), (se_std / n as f64).sqrt());
        println!("flight {f}: RMS T vs sounding {}: ERA5 truth {rt:.2} K, US1976 {rs:.2} K ({n} levels)", snd["nominal_utc"].as_str().unwrap());
        assert!(rt < rs, "flight {f}: ERA5 truth ({rt} K) not closer to the sounding than US1976 ({rs} K)");
        // The RMS is reported only (D-86 review 1 R1): a threshold set after
        // the first run is not a validation threshold, and ERA5 assimilates
        // USM00072250's soundings, so this is a consistency check, not an
        // independent one.
        println!("flight {f}: 一致性檢查，非獨立（ERA5 同化此站探空）: RMS {rt:.2} K reported only");
    }
}

#[test]
fn truth_differs_from_us1976_in_the_lower_atmosphere() {
    // Review D-72-1: troposphere 9-14 K warmer than US1976. The truth must
    // carry that, so on every flight some level below 30 km is ≥ 3 K off.
    let csv = era5_csv();
    for &f in &ERA5_FLIGHTS {
        let p = era5_profile(&csv, f);
        let atm = truth(f, 0.0);
        let max = p
            .levels
            .iter()
            .filter(|l| l.zh_m > 0.0 && l.zh_m < 30_000.0)
            .map(|l| {
                let z = geometric(l.zh_m);
                (atm.try_at_profile(&p, z).unwrap().temperature - us1976::at_geometric(z).unwrap().temperature).abs()
            })
            .fold(0.0, f64::max);
        println!("flight {f}: max |T_truth - T_US1976| below 30 km = {max:.1} K");
        assert!(max >= 3.0, "flight {f}: truth is still US1976 ({max} K)");
    }
}

#[test]
fn junction_above_the_profile_is_continuous() {
    let csv = era5_csv();
    let s = soundings();
    let (band_m, below_lowest_m) = fairing();
    let mut cases: Vec<(u32, FlightProfile)> = ERA5_FLIGHTS.iter().map(|&f| (f, era5_profile(&csv, f))).collect();
    for x in s["soundings"].as_array().unwrap().iter().filter(|x| x["flight"] == 15) {
        cases.push((15, FlightProfile { levels: sounding_levels(x), band_m, below_lowest_m, flag: NO_LIFTOFF_FLAG }));
    }
    let d = 0.01; // m
    for (f, p) in &cases {
        let atm = truth(*f, 0.0);
        let top = p.levels[p.levels.len() - 1].zh_m;
        let (z1, z2) = (geometric(top - band_m), geometric(top));
        let at = |z: f64| atm.try_at_profile(p, z).unwrap();
        for (name, z) in [("z1", z1), ("z2", z2)] {
            let (a, b) = (at(z - d), at(z + d));
            // Value: across 2 cm the change is the slope (≤ 0.01 K/m,
            // ≤ 1.3e-4 /m relative for density) × 0.02 m; a hard switch would
            // jump by |T_profile − T_MSIS| (printed below), K-sized.
            assert!((b.temperature - a.temperature).abs() < 2e-3, "flight {f} {name}: T jump {}", b.temperature - a.temperature);
            assert!(((b.density - a.density) / a.density).abs() < 1e-5, "flight {f} {name}: rho jump");
        }
        // Slope at z2: f and f' are 0 there, so both one-sided slopes equal
        // NRLMSISE-00's; the profile term adds f' × ΔT ~ (π/2)² (d/band)
        // ×ΔT/band, below 1e-6 K/m for ΔT ≤ 50 K. Tolerance 1e-5 K/m on
        // one-sided differences over d (NRLMSISE-00 curvature × d ≈ 1e-7).
        let sl = (at(z2).temperature - at(z2 - d).temperature) / d;
        let sr = (at(z2 + d).temperature - at(z2).temperature) / d;
        assert!((sl - sr).abs() < 1e-5, "flight {f}: slope jump at z2 {}", sl - sr);
        // Counterexample: a hard switch at z2.
        let (tp, _) = profile_at(p, geometric(top - 1e-3), lat()).unwrap();
        let tm = at(z2 + d).temperature;
        println!("flight {f} ({}): top {top:.0} m', T profile {tp:.2} K vs NRLMSISE-00 {tm:.2} K", p.flag);
        // The value test above has the power to see a hard switch: the step
        // it would make is ≥ 0.1 K on every flight here (smallest 0.27 K,
        // Flight 15), 50 times the 2e-3 K tolerance.
        assert!((tp - tm).abs() > 0.1, "flight {f}: hard-switch step {} K too small to test", tp - tm);
        assert_eq!(at(z1 - d).weight, 1.0);
        assert_eq!(at(z2 + d).weight, 0.0);
        assert_eq!(at(z2 + d).flag, "NRLMSISE-00");
        assert_eq!(at(z1 - d).flag, p.flag);
    }
}

#[test]
fn nominal_atmosphere_is_unchanged() {
    let csv = era5_csv();
    let p = era5_profile(&csv, 13);
    let atm = truth(13, 0.0);
    let nom = NominalAtmosphere { cfg: atm.cfg };
    for z in [0.0, 5_000.0, 11_000.0, 20_000.0, 32_000.0, 47_000.0, 79_000.0] {
        // Below 80 km the nominal is US1976 itself (D-16), read directly.
        let n = nom.try_at(z).unwrap();
        let u = us1976::at_geometric(z).unwrap();
        assert_eq!((n.temperature, n.density), (u.temperature, u.density), "nominal at {z} m");
        // try_at without a profile is untouched.
        let t = atm.try_at(z).unwrap();
        assert_eq!(t, try_faired(&atm.cfg, z).unwrap());
        // And the profile truth is a different atmosphere.
        if z > 0.0 && z < 45_000.0 {
            assert_ne!(atm.try_at_profile(&p, z).unwrap().temperature, n.temperature);
        }
    }
    for z in [100_000.0, 150_000.0] {
        assert_eq!(nom.try_at(z).unwrap(), try_faired(&atm.cfg, z).unwrap());
    }
}

#[test]
fn flags_and_density_dispersion_are_carried() {
    let csv = era5_csv();
    for &f in &ERA5_FLIGHTS {
        let p = era5_profile(&csv, f);
        let pt = truth(f, 0.0).try_at_profile(&p, 10_000.0).unwrap();
        assert_eq!(pt.flag, era5_flag(f));
        assert!(pt.flag.contains("Contains modified Copernicus Climate Change Service information"));
        assert_eq!(pt.flag.contains("【ERA5T 初步】"), f >= 12, "flight {f}");
    }
    // k σ scales density exactly as try_at does: (1 + k σ) at the same height.
    let p = era5_profile(&csv, 10);
    let z = 20_000.0;
    let base = truth(10, 0.0).try_at_profile(&p, z).unwrap().density;
    let k = 2.0;
    let disp = truth(10, k).try_at_profile(&p, z).unwrap().density;
    let ratio_try_at = truth(10, k).try_at(z).unwrap().density / truth(10, 0.0).try_at(z).unwrap().density;
    assert!((disp / base - ratio_try_at).abs() < 1e-12);
    assert!(disp != base);
}

#[test]
fn other_day_space_weather_is_flagged_and_listed() {
    // D-86 review 1 R2: every flight that uses another flight's NRLMSISE-00
    // day inputs carries the flag, and the list is printed as the report.
    let e = yaml("data/entry.yaml");
    let mut flagged = Vec::new();
    for f in ERA5_FLIGHTS.iter().copied().chain([15]) {
        let (src, flag) = space_weather_source(f);
        let own = e["space_weather"][format!("flight{f}").as_str()].is_mapping();
        assert_eq!(flag.is_some(), !own, "flight {f}");
        if let Some(flag) = flag {
            assert_eq!(flag, OTHER_DAY_SPACE_WEATHER_FLAG);
            assert!(flag.contains("【他日太空天氣輸入】"));
            assert_ne!(src, f);
            // The borrowed inputs are exactly the source flight's.
            let (a, b) = (space_weather(f), space_weather(src));
            assert_eq!((a.f107, a.f107a, a.ap, a.iyd), (b.f107, b.f107a, b.ap, b.iyd));
            flagged.push((f, src));
        } else {
            assert_eq!(src, f);
        }
    }
    for (f, src) in &flagged {
        println!("flight {f}: {OTHER_DAY_SPACE_WEATHER_FLAG} (Flight {src}), above the profile top only");
    }
    // Since D-97 every flight has its own inputs.
    assert!(flagged.is_empty(), "flights on borrowed inputs: {flagged:?}");
    // Counterexample: with Flight 9's entry removed, the rule borrows Flight
    // 13's inputs and flags them, and only for Flight 9.
    let mut without = e.clone();
    without["space_weather"].as_mapping_mut().unwrap().remove("flight9").unwrap();
    assert_eq!(space_weather_source_in(&without, 9), (13, Some(OTHER_DAY_SPACE_WEATHER_FLAG)));
    assert_eq!(space_weather_source_in(&without, 8), (8, None));
}

#[test]
fn counterexamples_are_rejected() {
    let csv = era5_csv();
    let good = era5_profile(&csv, 11);
    let atm = truth(11, 0.0);
    let bad = |m: &dyn Fn(&mut FlightProfile)| {
        let mut p = good.clone();
        m(&mut p);
        p
    };
    for (name, p) in [
        ("one level", bad(&|p| p.levels.truncate(1))),
        ("unsorted", bad(&|p| p.levels.swap(3, 4))),
        ("negative pressure", bad(&|p| p.levels[2].p_pa = -1.0)),
        ("NaN temperature", bad(&|p| p.levels[2].t_k = f64::NAN)),
        ("band wider than the profile", bad(&|p| p.band_m = 1.0e6)),
        ("zero band", bad(&|p| p.band_m = 0.0)),
        ("negative below_lowest", bad(&|p| p.below_lowest_m = -1.0)),
    ] {
        assert!(check_profile(&p).is_err(), "{name} accepted");
        assert!(atm.try_at_profile(&p, 10_000.0).is_err(), "{name} accepted by try_at_profile");
    }
    // Below the lowest level by more than below_lowest_m: no data.
    let low = geometric(good.levels[0].zh_m - good.below_lowest_m - 1.0);
    assert!(profile_at(&good, low, lat()).is_none());
    assert!(atm.try_at_profile(&good, low).is_err());
    // The pad (vehicle.yaml launch_site) is inside.
    assert!(atm.try_at_profile(&good, 0.0).is_ok());
    // Dispersion outside the TM-2008 table (above 90 km) is an error, as in try_at.
    assert!(truth(11, 1.0).try_at_profile(&good, 95_000.0).is_err());
    assert!(truth(11, 1.0).try_at(95_000.0).is_err());
    // Time blend: mismatched levels or w outside [0, 1].
    let (a, b, _) = era5_analyses(&csv, 11);
    assert!(time_blend(&a, &b[1..], 0.5).is_none());
    assert!(time_blend(&a, &b, 1.5).is_none());
    let mut c = b.clone();
    c[0].p_pa += 1.0;
    assert!(time_blend(&a, &c, 0.5).is_none());
    assert_eq!(time_blend(&a, &b, 0.0).unwrap(), a);
    assert_eq!(time_blend(&a, &b, 1.0).unwrap(), b);
}
