//! C105 / C76 (D-111, replacing D-104): the Flight 15 NRLMSISE-00 81-day mean
//! F10.7 (data/entry.yaml space_weather.flight15.f107a) recomputed day by day
//! from the GFZ Potsdam rows in
//! data/reference/space_weather/gfz/kp_ap_f107_rows_d111.csv (file downloaded
//! 2026-12-25 after the 2026-12-24 value was published, manifest_d111.yaml).
//!
//! Pass conditions:
//! - The window is the 81 consecutive days centred on the entry day
//!   2026-11-14 (2026-10-05 to 2026-12-24), each once, and every day has an
//!   observed F10.7 (GFZ gives -1 for a day without one); the manifest names
//!   2026-12-24 as a day in the file.
//! - f107a equals the mean of the observed F10.7 (F10.7obs) over the 81 days,
//!   to the 0.05 sfu of its one printed decimal; the note no longer carries
//!   the D-104 model-adjustment flag.
//! - Counterexamples rejected by the same comparison: a window short of one
//!   day; the five days 2026-12-20 to 2026-12-24 replaced by the CelesTrak
//!   predictions of the D-104 download (sw_rows_d104.csv, type PRD); the 1 AU
//!   adjusted flux (F10.7adj) in place of the observed one; the D-104 value
//!   110.4 (76 observed days).

use std::collections::{BTreeMap, BTreeSet};

const ROWS: &str = include_str!("../../data/reference/space_weather/gfz/kp_ap_f107_rows_d111.csv");
const MANIFEST: &str = include_str!("../../data/reference/space_weather/gfz/manifest_d111.yaml");
const D104: &str = include_str!("../../data/reference/space_weather/celestrak/sw_rows_d104.csv");
const ENTRY: &str = include_str!("../../data/entry.yaml");

const PRINT_TOL: f64 = 0.05;
const CENTRE: &str = "2026-11-14";

/// GFZ rows by date: (observed F10.7, 1 AU adjusted F10.7).
fn gfz() -> BTreeMap<String, (f64, f64)> {
    let mut it = ROWS.lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
    let head: Vec<&str> = it.next().unwrap().split(',').collect();
    let col = |name: &str| head.iter().position(|h| *h == name).unwrap_or_else(|| panic!("column {name}"));
    let (d, o, a) = (col("date"), col("F107obs"), col("F107adj"));
    it.map(|l| {
        let v: Vec<&str> = l.split(',').collect();
        (v[d].to_string(), (v[o].parse().unwrap(), v[a].parse().unwrap()))
    })
    .collect()
}

/// Days since 1970-01-01 of a proleptic Gregorian date "YYYY-MM-DD"
/// (H. Hinnant's days_from_civil), so the window is checked without a date
/// library.
fn day_number(s: &str) -> i64 {
    let p: Vec<i64> = s.split('-').map(|x| x.parse().unwrap()).collect();
    let (y, m, d) = (if p[1] <= 2 { p[0] - 1 } else { p[0] }, p[1], p[2]);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The 81 days centred on CENTRE.
fn window() -> Vec<String> {
    let c = day_number(CENTRE);
    let g = gfz();
    let by_number: BTreeMap<i64, String> = g.keys().map(|d| (day_number(d), d.clone())).collect();
    (c - 40..=c + 40).map(|n| by_number.get(&n).unwrap_or_else(|| panic!("no GFZ row for day {n}")).clone()).collect()
}

/// Mean of the values over the 81-day window; Err if a day is missing or
/// has no observed value.
fn mean81(days: &[String], value: &dyn Fn(&str) -> Option<f64>) -> Result<f64, String> {
    if days.len() != 81 || days.iter().collect::<BTreeSet<_>>().len() != 81 {
        return Err(format!("{} distinct days, not 81", days.iter().collect::<BTreeSet<_>>().len()));
    }
    let mut sum = 0.0;
    for d in days {
        match value(d) {
            Some(v) if v > 0.0 => sum += v,
            _ => return Err(format!("{d}: no observed F10.7")),
        }
    }
    Ok(sum / 81.0)
}

fn entry_f107a() -> f64 {
    let doc: serde_yaml::Value = serde_yaml::from_str(ENTRY).unwrap();
    doc["space_weather"]["flight15"]["f107a"]["value"].as_f64().unwrap()
}

/// The comparison every candidate goes through.
fn accepted(candidate: Result<f64, String>) -> bool {
    matches!(candidate, Ok(m) if (entry_f107a() - m).abs() <= PRINT_TOL)
}

#[test]
fn c105_f15_window_is_81_observed_days_centred_on_the_entry_day() {
    let w = window();
    assert_eq!(w.first().map(String::as_str), Some("2026-10-05"));
    assert_eq!(w.last().map(String::as_str), Some("2026-12-24"));
    let g = gfz();
    for d in &w {
        assert!(g[d].0 > 0.0, "{d}: no observed F10.7 in the GFZ file");
    }
    let m: serde_yaml::Value = serde_yaml::from_str(MANIFEST).unwrap();
    assert!(m["last_row_in_file"].as_str().unwrap().starts_with("2026-12-24"));
    assert_eq!(m["sha256"].as_str().unwrap().len(), 64);
    assert!(ROWS.contains(m["sha256"].as_str().unwrap()), "rows file names the downloaded file's hash");
}

#[test]
fn c105_f15_f107a_is_the_observed_81_day_mean() {
    let g = gfz();
    let w = window();
    let obs = mean81(&w, &|d| g.get(d).map(|x| x.0));
    let f = entry_f107a();
    println!("C105 F15 f107a: GFZ observed mean {:.3} over 81 days; entry.yaml {f}", obs.clone().unwrap());
    assert!(accepted(obs.clone()), "f107a {f} vs observed mean {obs:?}");
    let doc: serde_yaml::Value = serde_yaml::from_str(ENTRY).unwrap();
    let note = doc["space_weather"]["flight15"]["f107a"]["note"].as_str().unwrap();
    assert!(!note.contains("模型調整") && !note.contains('⚠'), "the D-104 flag is gone");
    assert!(note.contains("kp_ap_f107_rows_d111.csv"));
}

#[test]
fn c105_f15_counterexamples_are_rejected() {
    let g = gfz();
    let w = window();
    // One day short.
    let short: Vec<String> = w[1..].to_vec();
    assert!(!accepted(mean81(&short, &|d| g.get(d).map(|x| x.0))), "a window of 80 days passed");
    // The D-104 predictions in place of the observations of 2026-12-20..24.
    let mut lines = D104.lines();
    let head: Vec<&str> = lines.next().unwrap().split(',').collect();
    let col = |name: &str| head.iter().position(|h| *h == name).unwrap();
    let prd: BTreeMap<String, f64> = lines
        .filter(|l| !l.is_empty())
        .map(|l| l.split(',').collect::<Vec<_>>())
        .filter(|v| v[col("F10.7_DATA_TYPE")] == "PRD")
        .map(|v| (v[col("DATE")].to_string(), v[col("F10.7_OBS")].parse().unwrap()))
        .collect();
    assert_eq!(prd.len(), 5);
    let mixed = mean81(&w, &|d| prd.get(d).copied().or_else(|| g.get(d).map(|x| x.0)));
    assert!(!accepted(mixed.clone()), "predicted days passed: {mixed:?}");
    // The 1 AU adjusted flux.
    let adjusted = mean81(&w, &|d| g.get(d).map(|x| x.1));
    assert!(!accepted(adjusted.clone()), "adjusted flux passed: {adjusted:?}");
    // The D-104 value (76 observed days of the 2026-12-20 download).
    assert!((110.4 - mean81(&w, &|d| g.get(d).map(|x| x.0)).unwrap()).abs() > PRINT_TOL);
}
