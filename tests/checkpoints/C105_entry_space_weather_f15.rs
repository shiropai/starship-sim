//! C105 / C76 (D-104): the Flight 15 NRLMSISE-00 81-day mean F10.7
//! (data/entry.yaml space_weather.flight15.f107a) recomputed day by day from
//! the CelesTrak rows in data/reference/space_weather/celestrak/sw_rows_d104.csv
//! (SW-All.csv downloaded 2026-12-20, manifest_d104.yaml).
//!
//! Pass conditions:
//! - The rows are the 81 consecutive days centred on the entry day
//!   2026-11-14 (2026-10-05 to 2026-12-24), each once.
//! - f107a equals the mean of F10.7_OBS over the rows with
//!   F10.7_DATA_TYPE = OBS, to the 0.05 sfu of its one printed decimal.
//! - The predicted (PRD) days are those after the last observed day and are
//!   left out; the note marks this as a model adjustment (spec §16.1 rule 9).
//! - Counterexample: the mean with the predicted days included (CelesTrak's
//!   F10.7_OBS_CENTER81 of 2026-11-14 in the same rows) differs from f107a by
//!   more than 0.05 and must be rejected by the same comparison.
//! - The rows file hash is the one in the manifest; the manifest hash of the
//!   full file is the one in the entry.yaml note.

use std::collections::BTreeSet;

const ROWS: &str = include_str!("../../data/reference/space_weather/celestrak/sw_rows_d104.csv");
const MANIFEST: &str = include_str!("../../data/reference/space_weather/celestrak/manifest_d104.yaml");
const ENTRY: &str = include_str!("../../data/entry.yaml");

const PRINT_TOL: f64 = 0.05;

struct Row {
    date: String,
    f107_obs: f64,
    kind: String,
    center81: f64,
}

fn rows() -> Vec<Row> {
    let mut it = ROWS.lines();
    let head: Vec<&str> = it.next().unwrap().split(',').collect();
    let col = |name: &str| head.iter().position(|h| *h == name).unwrap_or_else(|| panic!("column {name}"));
    let (d, f, k, c) = (col("DATE"), col("F10.7_OBS"), col("F10.7_DATA_TYPE"), col("F10.7_OBS_CENTER81"));
    it.filter(|l| !l.is_empty())
        .map(|l| {
            let v: Vec<&str> = l.split(',').collect();
            Row { date: v[d].to_string(), f107_obs: v[f].parse().unwrap(), kind: v[k].to_string(), center81: v[c].parse().unwrap() }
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

fn entry_f107a() -> f64 {
    let doc: serde_yaml::Value = serde_yaml::from_str(ENTRY).unwrap();
    doc["space_weather"]["flight15"]["f107a"]["value"].as_f64().unwrap()
}

fn sha256_hex(data: &[u8]) -> String {
    // FIPS 180-4 SHA-256, written out so the test needs no extra crate.
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
        0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut a = h;
        for i in 0..64 {
            let s1 = a[4].rotate_right(6) ^ a[4].rotate_right(11) ^ a[4].rotate_right(25);
            let ch = (a[4] & a[5]) ^ (!a[4] & a[6]);
            let t1 = a[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a[0].rotate_right(2) ^ a[0].rotate_right(13) ^ a[0].rotate_right(22);
            let maj = (a[0] & a[1]) ^ (a[0] & a[2]) ^ (a[1] & a[2]);
            let t2 = s0.wrapping_add(maj);
            a = [t1.wrapping_add(t2), a[0], a[1], a[2], a[3].wrapping_add(t1), a[4], a[5], a[6]];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(a[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[test]
fn c105_f15_window_is_81_days_centred_on_the_entry_day() {
    let r = rows();
    assert_eq!(r.len(), 81);
    let centre = day_number("2026-11-14");
    let days: BTreeSet<i64> = r.iter().map(|x| day_number(&x.date)).collect();
    assert_eq!(days.len(), 81, "a day is repeated");
    assert_eq!(days.iter().next(), Some(&(centre - 40)));
    assert_eq!(days.iter().last(), Some(&(centre + 40)));
    // Predicted days come only after the last observed day.
    let last_obs = r.iter().filter(|x| x.kind == "OBS").map(|x| day_number(&x.date)).max().unwrap();
    for x in &r {
        assert!(x.kind == "OBS" || x.kind == "PRD", "{}: type {}", x.date, x.kind);
        assert_eq!(x.kind == "PRD", day_number(&x.date) > last_obs, "{}", x.date);
    }
}

#[test]
fn c105_f15_f107a_is_the_observed_mean() {
    let r = rows();
    let obs: Vec<f64> = r.iter().filter(|x| x.kind == "OBS").map(|x| x.f107_obs).collect();
    let mean_obs = obs.iter().sum::<f64>() / obs.len() as f64;
    let mean_all = r.iter().map(|x| x.f107_obs).sum::<f64>() / r.len() as f64;
    let centre = r.iter().find(|x| x.date == "2026-11-14").unwrap();
    let f = entry_f107a();
    println!("C105 F15 f107a: observed {} of 81 days, mean {mean_obs:.3}; with predictions {mean_all:.3} (CelesTrak CENTER81 {}); entry.yaml {f}", obs.len(), centre.center81);
    assert!((f - mean_obs).abs() <= PRINT_TOL, "f107a {f} vs observed mean {mean_obs}");
    // CelesTrak's column is the 81-day mean with the predictions.
    assert!((centre.center81 - mean_all).abs() <= PRINT_TOL);
    // Counterexample: the predictions included are rejected.
    assert!((f - mean_all).abs() > PRINT_TOL, "counterexample passed");
    assert!((f - centre.center81).abs() > PRINT_TOL, "counterexample passed");
    // The note says so, and why 111.3 and 109.3 are not used.
    let doc: serde_yaml::Value = serde_yaml::from_str(ENTRY).unwrap();
    let note = doc["space_weather"]["flight15"]["f107a"]["note"].as_str().unwrap();
    assert!(note.contains("模型調整") && note.contains("111.3") && note.contains("109.3"));
}

#[test]
fn c105_f15_rows_and_file_hashes_are_recorded() {
    let m: serde_yaml::Value = serde_yaml::from_str(MANIFEST).unwrap();
    assert_eq!(m["rows_sha256"].as_str().unwrap(), sha256_hex(ROWS.as_bytes()));
    let full = m["file"]["sha256"].as_str().unwrap();
    assert!(ENTRY.contains(&full[..8]) && ENTRY.contains(&full[full.len() - 8..]), "entry.yaml note names the file hash");
    assert_eq!(m["window"]["observed"].as_i64(), Some(rows().iter().filter(|x| x.kind == "OBS").count() as i64));
}
