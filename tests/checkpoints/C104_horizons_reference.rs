//! C104 (D-01) — JPL Horizons reference files for the "Sun/Moon direction
//! within 0.1°" pass condition of Duet.md D-01.
//!
//! The reference data are the raw Horizons API responses in
//! `data/reference/horizons/`, saved byte for byte with curl
//! (docs/duet-review/D-01-review-1.md item 4). Each file starts with `#`
//! header lines (full query URL, download time UTC, byte count, SHA-256 of
//! the response), then the unmodified response body.
//!
//! Source: NASA/JPL Horizons System, https://ssd.jpl.nasa.gov/api/horizons.api,
//! ephemeris DE441 (named in the response), downloaded 2026-12-11.
//!
//! Pass (fixed before running):
//!  1. The SHA-256 and byte count of each body equal its header, so any edit
//!     after download is caught (checked on a one-byte change too).
//!  2. The response echoes the query: target, centre Earth (399), frame
//!     ICRF, units KM-S, geometric cartesian states, 2026-01-01 to
//!     2026-12-31 TDB at 105 120 min (73 d), ephemeris DE441.
//!  3. The $$SOE … $$EOE block parses to 5 rows at JD 2461041.5 + 73 k (TDB).
//!
//! The comparison with the earth.rs Sun/Moon model is in C104_earth.rs. The
//! observer tables (airless apparent RA/Dec of date and range, with body
//! data) added for it on 2026-12-22 are checked here the same way (4, 5).
//!  4. The SHA-256 and byte count of each observer-table body equal its header.
//!  5. The response echoes the query: observer table from the geocentre,
//!     2026 at 73 d, TT, quantities 2 and 20, and the 'Units conversion'
//!     line that earth.yaml quotes for the au and c.

use std::fs;

/// One state row: Julian date (TDB) and geocentric ICRF position [km].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub jd_tdb: f64,
    pub r_km: [f64; 3],
}

pub struct Reference {
    pub header: Vec<String>,
    pub body: Vec<u8>,
    pub rows: Vec<Row>,
}

fn path(name: &str) -> String {
    format!("{}/../data/reference/horizons/{name}", env!("CARGO_MANIFEST_DIR"))
}

const MARK: &str = "# ---- response ----\n";

pub fn split(bytes: &[u8]) -> (Vec<String>, Vec<u8>) {
    let text = std::str::from_utf8(bytes).expect("reference file must be UTF-8");
    let at = text.find(MARK).expect("missing response marker") + MARK.len();
    let header = text[..at].lines().map(str::to_owned).collect();
    (header, bytes[at..].to_vec())
}

fn header_value<'a>(header: &'a [String], key: &str) -> &'a str {
    let k = format!("# {key}: ");
    header.iter().find_map(|l| l.strip_prefix(&k)).unwrap_or_else(|| panic!("header lacks {key}"))
}

fn rows(body: &str) -> Vec<Row> {
    let soe = body.find("$$SOE").expect("no $$SOE") + 5;
    let eoe = body.find("$$EOE").expect("no $$EOE");
    let lines: Vec<&str> = body[soe..eoe].lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    assert_eq!(lines.len() % 2, 0, "rows come as a date line and an X/Y/Z line");
    lines
        .chunks(2)
        .map(|c| {
            let jd: f64 = c[0].split_whitespace().next().unwrap().parse().unwrap();
            // " X = 2.6E+07 Y =-1.3E+08 Z =-5.7E+07": the sign can touch '='.
            let v = c[1].replace('=', " = ");
            let nums: Vec<f64> = v.split_whitespace().filter_map(|t| t.parse().ok()).collect();
            assert_eq!(nums.len(), 3, "X/Y/Z line: {}", c[1]);
            Row { jd_tdb: jd, r_km: [nums[0], nums[1], nums[2]] }
        })
        .collect()
}

pub fn load(name: &str) -> Reference {
    let bytes = fs::read(path(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
    let (header, body) = split(&bytes);
    let rows = rows(std::str::from_utf8(&body).unwrap());
    Reference { header, body, rows }
}

// ---- SHA-256 (FIPS 180-4), so the test needs no new dependency -------------

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut m = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend_from_slice(&bits.to_be_bytes());
    for block in m.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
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

#[test]
fn c104_sha256_matches_the_fips_180_examples() {
    // NIST FIPS 180-4 example digests ("abc", the 448-bit message) and the
    // well-known digest of the empty message.
    assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
}

const FILES: [(&str, &str, &str); 2] = [("sun_2026_step73d.txt", "10", "Sun (10)"), ("moon_2026_step73d.txt", "301", "Moon (301)")];

#[test]
fn c104_horizons_files_are_the_unmodified_curl_responses() {
    for (name, _, _) in FILES {
        let r = load(name);
        assert_eq!(header_value(&r.header, "response_bytes").parse::<usize>().unwrap(), r.body.len(), "{name}: byte count");
        assert_eq!(header_value(&r.header, "response_sha256"), sha256_hex(&r.body), "{name}: SHA-256");
        assert!(header_value(&r.header, "downloaded_utc").ends_with('Z'), "{name}: download time must be UTC");
        // A one-byte edit (a digit of the first X) is caught.
        let mut bad = r.body.clone();
        let at = std::str::from_utf8(&bad).unwrap().find(" X =").unwrap() + 6;
        bad[at] = if bad[at] == b'1' { b'2' } else { b'1' };
        assert_ne!(sha256_hex(&bad), header_value(&r.header, "response_sha256"), "{name}: an edited body must not pass");
    }
}

#[test]
fn c104_horizons_responses_echo_the_query() {
    for (name, command, target) in FILES {
        let r = load(name);
        let url = header_value(&r.header, "query_url");
        assert!(url.starts_with("https://ssd.jpl.nasa.gov/api/horizons.api?"), "{name}: {url}");
        for p in [format!("COMMAND='{command}'"), "EPHEM_TYPE='VECTORS'".into(), "CENTER='500@399'".into(), "REF_SYSTEM='ICRF'".into(), "START_TIME='2026-01-01'".into(), "STOP_TIME='2026-12-31'".into(), "STEP_SIZE='73d'".into(), "OUT_UNITS='KM-S'".into()] {
            assert!(url.contains(&p), "{name}: query lacks {p}");
        }
        let body = std::str::from_utf8(&r.body).unwrap();
        assert!(body.starts_with("API VERSION:"), "{name}: body must start as the API response does");
        let echo = |key: &str| -> String {
            body.lines().find_map(|l| l.strip_prefix(key)).unwrap_or_else(|| panic!("{name}: no '{key}'")).trim_start_matches([' ', ':']).trim().to_owned()
        };
        assert!(echo("Target body name").starts_with(target), "{name}: target");
        assert!(echo("Target body name").contains("DE441"), "{name}: ephemeris");
        assert!(echo("Center body name").starts_with("Earth (399)"), "{name}: centre");
        assert_eq!(echo("Start time"), "A.D. 2026-Jan-01 00:00:00.0000 TDB");
        assert_eq!(echo("Stop  time"), "A.D. 2026-Dec-31 00:00:00.0000 TDB");
        assert_eq!(echo("Step-size"), "105120 minutes", "{name}: 73 d");
        assert_eq!(echo("Output units"), "KM-S");
        assert_eq!(echo("Output type"), "GEOMETRIC cartesian states");
        assert_eq!(echo("Reference frame"), "ICRF");
    }
}

#[test]
fn c104_horizons_rows_parse() {
    for (name, _, _) in FILES {
        let r = load(name);
        assert_eq!(r.rows.len(), 5, "{name}");
        for (k, row) in r.rows.iter().enumerate() {
            assert_eq!(row.jd_tdb, 2461041.5 + 73.0 * k as f64, "{name}: epoch {k}");
            assert!(row.r_km.iter().all(|x| x.is_finite() && *x != 0.0), "{name}: {row:?}");
        }
    }
    // First Sun row, as printed in the response (spot check of the parser).
    let sun = load("sun_2026_step73d.txt");
    assert_eq!(sun.rows[0].r_km, [2.607213844816194E+07, -1.328317036500193E+08, -5.757989896221673E+07]);
}

const APPARENT: [(&str, &str, &str); 2] = [("sun_2026_step73d_apparent.txt", "10", "Sun (10)"), ("moon_2026_step73d_apparent.txt", "301", "Moon (301)")];

fn raw(name: &str) -> (Vec<String>, Vec<u8>) {
    split(&fs::read(path(name)).unwrap_or_else(|e| panic!("{name}: {e}")))
}

#[test]
fn c104_horizons_observer_tables_are_unmodified_and_echo_the_query() {
    for (name, command, target) in APPARENT {
        let (header, body) = raw(name);
        assert_eq!(header_value(&header, "response_bytes").parse::<usize>().unwrap(), body.len(), "{name}: byte count");
        assert_eq!(header_value(&header, "response_sha256"), sha256_hex(&body), "{name}: SHA-256");
        let url = header_value(&header, "query_url");
        for p in [format!("COMMAND='{command}'"), "EPHEM_TYPE='OBSERVER'".into(), "CENTER='500@399'".into(), "TIME_TYPE='TT'".into(), "QUANTITIES='2,20'".into(), "STEP_SIZE='73d'".into(), "OBJ_DATA='YES'".into()] {
            assert!(url.contains(&p), "{name}: query lacks {p}");
        }
        let text = std::str::from_utf8(&body).unwrap();
        assert!(text.contains(&format!("Target body name: {target}")) && text.contains("{source: DE441}"), "{name}: target");
        assert!(text.contains("Center body name: Earth (399)"), "{name}: centre");
        assert!(text.contains("Units conversion: 1 au= 149597870.700 km, c= 299792.458 km/s"), "{name}: units line");
        assert!(text.contains("Airless apparent right ascension and declination"), "{name}: quantity 2 definition");
        let rows = text[text.find("$$SOE").unwrap() + 5..text.find("$$EOE").unwrap()].lines().filter(|l| !l.trim().is_empty()).count();
        assert_eq!(rows, 5, "{name}: five epochs");
    }
}
