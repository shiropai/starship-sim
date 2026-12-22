//! C105 (Duet D-106): ERA5 flight-day profiles against the IGRA radiosonde of
//! the same day (supervisor round 8 follow-up 5, D-85 review 2).
//!
//! Pass: data/reports/c105_era5_vs_sounding.json is what
//! tools/c105_era5_vs_sounding.py writes, recomputed here independently in
//! Rust from the two inputs in git (ERA5 CSV checked against its manifest
//! SHA-256; IGRA soundings.json); every flight day 7 - 14 has, at every ERA5
//! pressure level, either a difference or the reason there is none; the
//! threshold table is ECMWF TM926 Fig. 2 as digitized; flags follow D-86.
//!
//! Report only: no test here fails because ERA5 and the sounding disagree.
//! ERA5 assimilates this station's soundings, so the comparison is a
//! consistency check, not an independent one (D-86 review 1 R1).
//!
//! Threshold source (fixed before the differences were computed):
//! B. Ingleby, "Diagnostics of radiosonde uncertainties", ECMWF Technical
//! Memorandum 926, May 2025, Fig. 2 (a) temperature, (b) zonal wind, p. 7,
//! dashed "Stdev(FG departures)", global Vaisala radiosondes, Nov 2016 -
//! Feb 2017; CC BY 4.0; PDF SHA-256
//! 74b8f08993cc9f9d7ad2d1b6b57d46da4b11c160e7a8eda3a6e70f341dc286a7.
//! Digitized【推導】(±0.01); operational IFS O-B, not ERA5【類比】.
//! `python3 -I tools/c105_era5_vs_sounding.py --digitize PNG` redoes the
//! digitization from the page rendered at 200 dpi.

use starship_core::env::sounding::{dry_density, ERA5T_FLAG, ERA5_FLAG, NO_LIFTOFF_FLAG};

const ERA5_FLIGHTS: [u32; 8] = [7, 8, 9, 10, 11, 12, 13, 14];
const STD_LEVELS: [f64; 14] = [20.0, 30.0, 50.0, 70.0, 100.0, 150.0, 200.0, 250.0, 300.0, 400.0, 500.0, 700.0, 850.0, 925.0];
// TM926 Fig. 2 (a), dashed, K
const SIGMA_T: [f64; 14] = [1.437, 1.388, 1.370, 1.342, 1.067, 0.901, 0.888, 0.745, 0.649, 0.600, 0.642, 0.797, 1.046, 1.086];
// TM926 Fig. 2 (b), dashed, m/s; meridional wind uses it too (TM926 p. 6)
const SIGMA_U: [f64; 14] = [2.914, 2.812, 2.858, 2.852, 2.754, 2.614, 2.490, 2.421, 2.412, 2.267, 2.170, 2.184, 2.344, 2.291];
const N_ERA5_LEVELS: usize = 37;

fn path(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}

fn yaml(p: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&std::fs::read_to_string(path(p)).unwrap()).unwrap()
}

fn json(p: &str) -> serde_json::Value {
    serde_json::from_str(&std::fs::read_to_string(path(p)).unwrap()).unwrap()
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

fn era5_csv() -> String {
    let man = yaml("data/reference/era5/manifest.yaml");
    let want = man["outputs"]["flight_day_profiles.csv"].as_str().expect("manifest sha256 of flight_day_profiles.csv");
    let bytes = std::fs::read(path("data/reference/era5/flight_day_profiles.csv")).unwrap();
    assert_eq!(sha256_hex(&bytes), want, "flight_day_profiles.csv does not match manifest.yaml");
    String::from_utf8(bytes).unwrap()
}

/// Minutes since 2000-01-01 of "YYYY-MM-DDTHH:MMZ".
fn minutes(t: &str) -> i64 {
    let y: i64 = t[0..4].parse().unwrap();
    let m: usize = t[5..7].parse().unwrap();
    let d: i64 = t[8..10].parse().unwrap();
    let hh: i64 = t[11..13].parse().unwrap();
    let mm: i64 = t[14..16].parse().unwrap();
    let leap = |y: i64| (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let mut days: i64 = (2000..y).map(|yy| if leap(yy) { 366 } else { 365 }).sum();
    let ml = [31, if leap(y) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    days += ml[..m - 1].iter().sum::<i64>() + d - 1;
    days * 1440 + hh * 60 + mm
}

/// Release time of a sounding: IGRA's HHMM on the nominal day, or the day
/// before when it is more than 12 h after the nominal hour.
fn release(s: &serde_json::Value) -> i64 {
    let nom = s["nominal_utc"].as_str().unwrap();
    let hhmm = s["release_hhmm_utc"].as_str().unwrap();
    let (rh, rm): (i64, i64) = (hhmm[0..2].parse().unwrap(), hhmm[2..4].parse().unwrap());
    let nh: i64 = nom[11..13].parse().unwrap();
    let t = minutes(&format!("{}T{:02}:{:02}Z", &nom[0..10], rh, rm));
    if rh * 60 + rm > nh * 60 + 720 {
        t - 1440
    } else {
        t
    }
}

/// sigma at p [hPa]: Fig. 2 level, ln p between levels, 925 below 925, none above 20.
fn sigma(p: f64, table: &[f64; 14]) -> Option<f64> {
    if p < STD_LEVELS[0] {
        return None;
    }
    if p >= STD_LEVELS[13] {
        return Some(table[13]);
    }
    for i in 0..13 {
        let (a, b) = (STD_LEVELS[i], STD_LEVELS[i + 1]);
        if p >= a && p <= b {
            let f = (p.ln() - a.ln()) / (b.ln() - a.ln());
            return Some(table[i] + f * (table[i + 1] - table[i]));
        }
    }
    unreachable!()
}

struct Lv {
    p: f64,
    t: f64,
    u: Option<f64>,
    v: Option<f64>,
}

fn sounding_levels(s: &serde_json::Value) -> Vec<Lv> {
    s["levels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| Lv { p: l["p_pa"].as_f64().unwrap(), t: l["t_k"].as_f64().unwrap(), u: l["u_ms"].as_f64(), v: l["v_ms"].as_f64() })
        .collect()
}

/// (T, u, v, exact level?) of the sounding at p [Pa]; None outside it.
fn at(lv: &[Lv], p: f64) -> Option<(f64, Option<f64>, Option<f64>, bool)> {
    if p > lv[0].p || p < lv[lv.len() - 1].p {
        return None;
    }
    if let Some(l) = lv.iter().find(|l| l.p == p) {
        return Some((l.t, l.u, l.v, true));
    }
    let w = lv.windows(2).find(|w| w[0].p > p && p > w[1].p).unwrap();
    let f = (p.ln() - w[0].p.ln()) / (w[1].p.ln() - w[0].p.ln());
    let lin = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(a), Some(b)) => Some(a + f * (b - a)),
        _ => None,
    };
    Some((w[0].t + f * (w[1].t - w[0].t), lin(w[0].u, w[1].u), lin(w[0].v, w[1].v), false))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs()))
}

fn num(v: &serde_json::Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}

/// Recompute every flight of `rep` from the inputs; Err names the first mismatch.
fn check_report(rep: &serde_json::Value) -> Result<usize, String> {
    let csv = era5_csv();
    let snd = json("data/reference/flight_day_soundings/soundings.json");
    let flights = rep["flights"].as_array().ok_or("no flights")?;
    if flights.len() != ERA5_FLIGHTS.len() {
        return Err(format!("{} flights, want 8", flights.len()));
    }
    let mut n = 0;
    for (fr, &f) in flights.iter().zip(ERA5_FLIGHTS.iter()) {
        if fr["flight"].as_u64() != Some(f as u64) {
            return Err(format!("flight order at {f}"));
        }
        let s: Vec<&serde_json::Value> = snd["soundings"].as_array().unwrap().iter().filter(|x| x["flight"].as_u64() == Some(f as u64)).collect();
        if s.len() != 1 {
            return Err(format!("flight {f}: {} soundings", s.len()));
        }
        let lv = sounding_levels(s[0]);
        // the two analyses
        let rows: Vec<Vec<&str>> = csv.lines().skip(1).map(|l| l.split(',').collect::<Vec<_>>()).filter(|c| c[0].parse::<u32>().unwrap() == f).collect();
        let mut times: Vec<&str> = rows.iter().map(|c| c[2]).collect();
        times.sort();
        times.dedup();
        if times.len() != 2 {
            return Err(format!("flight {f}: {} analyses", times.len()));
        }
        let (ta, tb, tr) = (minutes(times[0]), minutes(times[1]), release(s[0]));
        let (w, gap) = if tr < ta {
            (0.0, tr - ta)
        } else if tr > tb {
            (1.0, tr - tb)
        } else {
            ((tr - ta) as f64 / (tb - ta) as f64, 0)
        };
        if !close(num(&fr["era5_time_weight"]), w) || fr["time_gap_min"].as_i64() != Some(gap) {
            return Err(format!("flight {f}: time weight/gap"));
        }
        let want_flag = if f >= 12 { ERA5T_FLAG } else { ERA5_FLAG };
        if fr["flag"].as_str() != Some(want_flag) {
            return Err(format!("flight {f}: flag"));
        }
        let get = |t: &str, lev: &str, col: usize| -> f64 { rows.iter().find(|c| c[2] == t && c[3] == lev).unwrap()[col].parse().unwrap() };
        let levels = fr["levels"].as_array().ok_or("levels")?;
        if levels.len() != N_ERA5_LEVELS {
            return Err(format!("flight {f}: {} levels", levels.len()));
        }
        for l in levels {
            let lev = l["level_hPa"].as_u64().unwrap();
            let ls = lev.to_string();
            let p = lev as f64 * 100.0;
            let bl = |col: usize| get(times[0], &ls, col) + w * (get(times[1], &ls, col) - get(times[0], &ls, col));
            let (te, ue, ve) = (bl(5), bl(6), bl(7));
            let e = &l["era5"];
            if !(close(num(&e["t_K"]), te) && close(num(&e["u_ms"]), ue) && close(num(&e["v_ms"]), ve) && close(num(&e["rho_kgm3"]), dry_density(p, te))) {
                return Err(format!("flight {f} {lev} hPa: ERA5 values"));
            }
            match at(&lv, p) {
                None => {
                    let why = l["missing"].as_str().unwrap_or("");
                    if !(why.starts_with("below the lowest") || why.starts_with("above the highest")) {
                        return Err(format!("flight {f} {lev} hPa: outside the sounding but no reason"));
                    }
                }
                Some((ts, us, vs, exact)) => {
                    let so = &l["sounding"];
                    let method = so["method"].as_str().unwrap_or("");
                    if exact != (method == "sounding level") {
                        return Err(format!("flight {f} {lev} hPa: method"));
                    }
                    let d = &l["difference"];
                    if !(close(num(&so["t_K"]), ts) && close(num(&d["t_K"]), te - ts) && close(num(&d["rho_rel"]), dry_density(p, te) / dry_density(p, ts) - 1.0)) {
                        return Err(format!("flight {f} {lev} hPa: temperature/density"));
                    }
                    match (us, vs) {
                        (Some(us), Some(vs)) => {
                            if !(close(num(&d["u_ms"]), ue - us) && close(num(&d["v_ms"]), ve - vs)) {
                                return Err(format!("flight {f} {lev} hPa: wind"));
                            }
                        }
                        _ => {
                            if l["wind_missing"].as_str().is_none() {
                                return Err(format!("flight {f} {lev} hPa: no wind and no reason"));
                            }
                        }
                    }
                    match (sigma(lev as f64, &SIGMA_T), sigma(lev as f64, &SIGMA_U)) {
                        (Some(st), Some(su)) => {
                            let sg = &l["sigma"];
                            let ns = &l["n_sigma"];
                            if !(close(num(&sg["t_K"]), st) && close(num(&sg["uv_ms"]), su) && close(num(&ns["t"]), (te - ts) / st)) {
                                return Err(format!("flight {f} {lev} hPa: sigma"));
                            }
                            if !close(num(&ns["rho"]), num(&d["rho_rel"]) / (st / ts)) {
                                return Err(format!("flight {f} {lev} hPa: density sigma"));
                            }
                            if let (Some(us), Some(vs)) = (us, vs) {
                                if !(close(num(&ns["u"]), (ue - us) / su) && close(num(&ns["v"]), (ve - vs) / su)) {
                                    return Err(format!("flight {f} {lev} hPa: wind sigma"));
                                }
                            }
                        }
                        _ => {
                            if !l["sigma"].is_null() || !l["sigma_source"].as_str().unwrap_or("").starts_with("none above 20 hPa") {
                                return Err(format!("flight {f} {lev} hPa: sigma above 20 hPa"));
                            }
                        }
                    }
                    n += 1;
                }
            }
        }
    }
    Ok(n)
}

fn report() -> serde_json::Value {
    json("data/reports/c105_era5_vs_sounding.json")
}

#[test]
fn c105_era5_vs_sounding_report_recomputes() {
    let n = check_report(&report()).unwrap();
    // 8 flight days x 37 levels, minus the levels above burst
    assert!(n >= 8 * 30, "only {n} compared levels");
    println!("C105 ERA5 vs IGRA: {n} flight-day levels recomputed");
}

#[test]
fn c105_era5_vs_sounding_rejects_a_changed_report() {
    // counterexamples: a report off by 0.01 K at one level, a dropped reason,
    // or ERA5 taken at liftoff instead of the release time must not pass
    let mut r = report();
    let d = &mut r["flights"][3]["levels"][10]["difference"]["t_K"];
    *d = serde_json::json!(d.as_f64().unwrap() + 0.01);
    assert!(check_report(&r).is_err());

    let mut r = report();
    let lv = r["flights"][0]["levels"].as_array_mut().unwrap();
    let top = lv.iter_mut().find(|l| l.get("missing").is_some()).unwrap();
    top.as_object_mut().unwrap().remove("missing");
    assert!(check_report(&r).is_err());

    let mut r = report();
    r["flights"][7]["era5_time_weight"] = serde_json::json!(0.8);
    assert!(check_report(&r).is_err());
}

#[test]
fn c105_era5_vs_sounding_every_level_has_a_value_or_a_reason() {
    let r = report();
    for f in r["flights"].as_array().unwrap() {
        for l in f["levels"].as_array().unwrap() {
            let has = l.get("difference").is_some() || l["missing"].as_str().map_or(false, |s| !s.is_empty());
            assert!(has, "flight {} {} hPa: neither difference nor reason", f["flight"], l["level_hPa"]);
            if l.get("difference").is_some() {
                assert!(l["difference"].get("u_ms").is_some() || l["wind_missing"].as_str().is_some());
            }
        }
    }
    let f15 = &r["flight15"];
    assert_eq!(f15["flag"].as_str(), Some(NO_LIFTOFF_FLAG));
    assert!(f15["missing"].as_str().unwrap().contains("no ERA5 profile"));
    assert!(r["not_independent"].as_str().unwrap().contains("assimilates"));
}

#[test]
fn c105_era5_vs_sounding_threshold_is_tm926_fig2() {
    let r = report();
    let t = &r["threshold"];
    let arr = |k: &str| t[k].as_array().unwrap().iter().map(num).collect::<Vec<f64>>();
    assert_eq!(arr("levels_hPa"), STD_LEVELS.to_vec());
    assert_eq!(arr("sigma_t_K"), SIGMA_T.to_vec());
    assert_eq!(arr("sigma_uv_ms"), SIGMA_U.to_vec());
    assert!(t["source"].as_str().unwrap().contains("Technical Memorandum 926"));
    assert!(t["source"].as_str().unwrap().contains("74b8f08993cc9f9d7ad2d1b6b57d46da4b11c160e7a8eda3a6e70f341dc286a7"));
    let tool = std::fs::read_to_string(path("tools/c105_era5_vs_sounding.py")).unwrap();
    for (name, tab) in [("SIGMA_T", SIGMA_T), ("SIGMA_U", SIGMA_U)] {
        let line = tool.lines().find(|l| l.starts_with(&format!("{name} = ["))).unwrap();
        let v: Vec<f64> = line.split('[').nth(1).unwrap().trim_end_matches(']').split(',').map(|x| x.trim().parse().unwrap()).collect();
        assert_eq!(v, tab.to_vec(), "{name} in the tool");
    }
    // The text of TM926 p. 5 puts the upper-tropospheric minimum of the
    // temperature O-B standard deviation at "~0.5K" (European stations, Fig. 1)
    // and Fig. 2 is global; the digitized minimum must sit in the mid / upper
    // troposphere (300 - 500 hPa) and within 0.1 K of 0.5 to 0.7 K.
    let (imin, vmin) = SIGMA_T.iter().enumerate().fold((0, f64::MAX), |a, (i, &v)| if v < a.1 { (i, v) } else { a });
    assert!((300.0..=500.0).contains(&STD_LEVELS[imin]) && vmin > 0.4 && vmin < 0.8, "minimum {vmin} at {}", STD_LEVELS[imin]);
    // interpolation reproduces the table at its own levels
    for (i, &p) in STD_LEVELS.iter().enumerate() {
        assert!(close(sigma(p, &SIGMA_T).unwrap(), SIGMA_T[i]) && close(sigma(p, &SIGMA_U).unwrap(), SIGMA_U[i]));
    }
    assert!(sigma(10.0, &SIGMA_T).is_none());
    assert_eq!(sigma(1000.0, &SIGMA_T), Some(SIGMA_T[13]));
}

#[test]
fn c105_era5_vs_sounding_standard_levels_are_mostly_sounding_levels() {
    // IGRA reports the mandatory levels, so at nearly every Fig. 2 level inside
    // the sounding the comparison uses the sounding's own value; the few that
    // were dropped by the D-86 level rule (pressure, height and temperature
    // all present) are interpolated and listed here. check_report already
    // ties "interpolated" to "no sounding level at that pressure".
    let r = report();
    let (mut exact, mut interp) = (0, Vec::new());
    for f in r["flights"].as_array().unwrap() {
        for l in f["levels"].as_array().unwrap() {
            let p = num(&l["level_hPa"]);
            if STD_LEVELS.contains(&p) && l.get("sounding").is_some() {
                if l["sounding"]["method"].as_str() == Some("sounding level") {
                    exact += 1;
                } else {
                    interp.push(format!("F{} {p} hPa", f["flight"]));
                }
            }
        }
    }
    println!("Fig. 2 levels interpolated in the sounding: {interp:?}");
    assert!(exact >= 8 * 14 - 8 && interp.len() <= 8, "{exact} exact, {interp:?}");
}
