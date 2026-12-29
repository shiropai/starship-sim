//! C105 (Duet D-108): how much does C50's entry atmosphere change when the
//! Starbase coordinates stand in for the Indian Ocean entry site?
//!
//! The design was committed before this file (data/reference/ocean_limits/
//! README.md): the Indian Ocean of IHO S-23 (3rd ed. 1953, section 45), the
//! 1° grid of tools/c105_entry_site_density.py (cell centres not on Natural
//! Earth land), heights 80, 100 and 120 km, Flight 10's entry day, time and
//! observed space weather (data/entry.yaml, read through
//! tests/support/entry_atm.rs as C50 does), the project's NRLMSISE-00 with
//! default switches. For each height the report gives the minimum, maximum
//! and median of Δ = ρ(grid point)/ρ(Starbase) − 1 and of ρ, for the primary
//! region (S-23 "line" edges straight in longitude and latitude, `in_pc`)
//! and for the great-circle variant (`in_gc`). Report only: no grid point is
//! the true entry site, and C50 is not changed.
//!
//! Checks:
//! 1. The committed report is what this file computes
//!    (tools/c105_entry_site_density.sh rewrites it).
//! 2. Every grid row's `in_pc` flag agrees with the even-odd rule on the
//!    resolved ring (data/reference/ocean_limits/indian_ocean_ring.json).
//!    Counterexamples: Starbase, the Bay of Bengal, the Arabian Sea and the
//!    Great Australian Bight are outside; the Mozambique Channel and the
//!    open ocean south of the Bight's limit are inside.
//! 3. The density varies over the grid at 100 and 120 km (counterexample: a
//!    model that ignored latitude and longitude would give Δ = 0
//!    everywhere), and the faired atmosphere C50 uses equals NRLMSISE-00 at
//!    100 and 120 km and US1976 at 80 km, where the site has no effect.
//!
//! Pass: checks 1 to 3 hold. The density differences themselves are reported
//! and have no pass limit.

#[path = "../support/entry_atm.rs"]
mod entry_atm;
#[path = "../support/unwrapped.rs"]
mod unwrapped;
use entry_atm::{msis_day, site, space_weather};
use serde_json::{json, Value};
use starship_core::env::dispersion::{fairing_weight, try_faired, AtmosphereConfig};
use unwrapped::nrlmsise00::{gtd7, Input, Switches};

const HEIGHTS_KM: [f64; 3] = [80.0, 100.0, 120.0];

fn root(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}

struct Point {
    lat: f64,
    lon: f64,
    in_pc: bool,
    in_gc: bool,
}

fn grid() -> Vec<Point> {
    let text = std::fs::read_to_string(root("data/reference/ocean_limits/indian_ocean_grid.csv")).unwrap();
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some("lat,lon,in_pc,in_gc"));
    lines
        .map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            assert_eq!(f.len(), 4, "{l}");
            Point { lat: f[0].parse().unwrap(), lon: f[1].parse().unwrap(), in_pc: f[2] == "1", in_gc: f[3] == "1" }
        })
        .collect()
}

fn ring() -> Vec<(f64, f64)> {
    let text = std::fs::read_to_string(root("data/reference/ocean_limits/indian_ocean_ring.json")).unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    v["vertices"].as_array().unwrap().iter().map(|p| (p["lon"].as_f64().unwrap(), p["lat"].as_f64().unwrap())).collect()
}

/// Even-odd rule, ray towards +longitude (as in the tool).
fn inside(poly: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut c = false;
    for i in 0..poly.len() {
        let (x1, y1) = poly[i];
        let (x2, y2) = poly[(i + 1) % poly.len()];
        if (y1 > y) != (y2 > y) && x < x1 + (y - y1) * (x2 - x1) / (y2 - y1) {
            c = !c;
        }
    }
    c
}

fn msis(cfg: &AtmosphereConfig, h_km: f64, lat: f64, lon: f64) -> f64 {
    gtd7(&Input::from_space_weather(&cfg.space_weather, h_km, lat, lon), &Switches::default()).density_si()
}

/// Round to `sig` significant digits (keeps the report stable in its last bits).
fn sig(x: f64, sig: usize) -> f64 {
    format!("{x:.*e}", sig - 1).parse().unwrap()
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { 0.5 * (v[n / 2 - 1] + v[n / 2]) }
}

fn stats(pts: &[&Point], rho: &[f64], rho_sb: f64) -> Value {
    let d: Vec<f64> = rho.iter().map(|r| r / rho_sb - 1.0).collect();
    let (imin, imax) = (0..d.len()).fold((0, 0), |(a, b), i| (if d[i] < d[a] { i } else { a }, if d[i] > d[b] { i } else { b }));
    let mut dm = d.clone();
    let mut rm = rho.to_vec();
    json!({
        "points": d.len(),
        "delta": {
            "min": sig(d[imin], 4), "min_at": { "lat": pts[imin].lat, "lon": pts[imin].lon },
            "max": sig(d[imax], 4), "max_at": { "lat": pts[imax].lat, "lon": pts[imax].lon },
            "median": sig(median(&mut dm), 4),
        },
        "density_kg_m3": {
            "min": sig(rho[imin], 6),
            "max": sig(rho[imax], 6),
            "median": sig(median(&mut rm), 6),
        },
    })
}

fn report() -> Value {
    let sw = space_weather("flight10");
    let sb = site(sw);
    let (day, _) = msis_day("flight10");
    let g = grid();
    let pc: Vec<&Point> = g.iter().filter(|p| p.in_pc).collect();
    let gc: Vec<&Point> = g.iter().filter(|p| p.in_gc).collect();
    let mut heights = Vec::new();
    for h in HEIGHTS_KM {
        let rho_sb = msis(&sb, h, sb.glat_deg, sb.glong_deg);
        let r_pc: Vec<f64> = pc.iter().map(|p| msis(&sb, h, p.lat, p.lon)).collect();
        let r_gc: Vec<f64> = gc.iter().map(|p| msis(&sb, h, p.lat, p.lon)).collect();
        let w = fairing_weight(h * 1000.0);
        heights.push(json!({
            "altitude_km": h,
            "fairing_weight": w,
            "c50_uses": if w == 1.0 { "US1976 (no site dependence): the stand-in changes nothing" } else if w == 0.0 { "NRLMSISE-00 (the differences below apply)" } else { "blend of US1976 and NRLMSISE-00" },
            "starbase_density_kg_m3": sig(rho_sb, 6),
            "primary_pc": stats(&pc, &r_pc, rho_sb),
            "great_circle_gc": stats(&gc, &r_gc, rho_sb),
        }));
    }
    json!({
        "_doc": "C105 / Duet D-108: NRLMSISE-00 density over the IHO S-23 Indian Ocean grid relative to Starbase, Flight 10 entry day. delta = rho(grid point)/rho(Starbase) - 1. Report only; no grid point is the true entry site and C50 is unchanged. Written by tools/c105_entry_site_density.sh (tests/checkpoints/C105_entry_site_density.rs). Design: data/reference/ocean_limits/README.md.",
        "day": {
            "flight": "flight10",
            "msis_day": day,
            "iyd": sw.iyd,
            "ut_seconds": sw.sec,
            "f107": sw.f107,
            "f107a": sw.f107a,
            "ap": sw.ap[0],
            "source": "data/entry.yaml space_weather.flight10 (GFZ Potsdam observed values, D-111)",
        },
        "starbase": { "lat": sb.glat_deg, "lon": sb.glong_deg, "source": "data/vehicle.yaml launch_site" },
        "grid": {
            "file": "data/reference/ocean_limits/indian_ocean_grid.csv",
            "spacing_deg": 1.0,
            "points_pc": pc.len(),
            "points_gc": gc.len(),
            "points_differ": g.iter().filter(|p| p.in_pc != p.in_gc).count(),
        },
        "model": "core/src/env/nrlmsise00 gtd7, default switches (as env::dispersion::faired)",
        "heights": heights,
    })
}

#[test]
fn c105_entry_site_density_report_is_current() {
    let text = serde_json::to_string_pretty(&report()).unwrap() + "\n";
    let path = root("data/reports/c105_entry_site_density.json");
    if std::env::var("UPDATE_C105_ENTRY_SITE").is_ok() {
        std::fs::write(&path, &text).unwrap();
    }
    println!("{text}");
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), text, "data/reports/c105_entry_site_density.json is out of date (tools/c105_entry_site_density.sh)");
}

#[test]
fn c105_entry_site_grid_matches_ring() {
    let r = ring();
    let g = grid();
    assert!(g.len() > 1000, "grid has {} points", g.len());
    for p in &g {
        assert_eq!(inside(&r, p.lon, p.lat), p.in_pc, "in_pc of ({}, {})", p.lat, p.lon);
        assert!(p.in_pc || p.in_gc, "({}, {}) is in neither region", p.lat, p.lon);
    }
    let sb = site(space_weather("flight10"));
    let outside = [("Starbase", sb.glat_deg, sb.glong_deg), ("Bay of Bengal", 8.5, 88.5), ("Arabian Sea", 15.5, 62.5), ("Great Australian Bight", -36.5, 130.5), ("Java Sea", -5.5, 110.5)];
    for (name, lat, lon) in outside {
        assert!(!inside(&r, lon, lat), "{name} must be outside the Indian Ocean ring");
    }
    let inside_pts = [("Mozambique Channel", -17.5, 41.5), ("south of the Bight's limit", -40.5, 130.5), ("west of Australia", -25.5, 105.5)];
    for (name, lat, lon) in inside_pts {
        assert!(inside(&r, lon, lat), "{name} must be inside the Indian Ocean ring");
        assert!(g.iter().any(|p| p.lat == lat && p.lon == lon && p.in_pc), "{name} must be a grid point");
    }
}

#[test]
fn c105_entry_site_density_varies_and_c50_sees_it_only_above_86_km() {
    let sb = site(space_weather("flight10"));
    let g = grid();
    for h in [100.0, 120.0] {
        let rho_sb = msis(&sb, h, sb.glat_deg, sb.glong_deg);
        // C50's faired atmosphere is NRLMSISE-00 here, bit for bit.
        assert_eq!(try_faired(&sb, h * 1000.0).unwrap().density, rho_sb, "faired at {h} km");
        let d: Vec<f64> = g.iter().filter(|p| p.in_pc).map(|p| msis(&sb, h, p.lat, p.lon) / rho_sb - 1.0).collect();
        let span = d.iter().cloned().fold(f64::MIN, f64::max) - d.iter().cloned().fold(f64::MAX, f64::min);
        assert!(span > 0.01, "density spread at {h} km is {span}: the model must depend on latitude and longitude");
    }
    // At 80 km C50 uses US1976 (fairing weight 1): moving the site changes nothing.
    let mut moved = sb;
    moved.glat_deg = -30.5;
    moved.glong_deg = 90.5;
    assert_eq!(fairing_weight(80_000.0), 1.0);
    assert_eq!(try_faired(&sb, 80_000.0).unwrap().density, try_faired(&moved, 80_000.0).unwrap().density);
    // ...while NRLMSISE-00 itself does differ there (counterexample to reading
    // the 80 km row as "no difference in the model").
    assert_ne!(msis(&sb, 80.0, sb.glat_deg, sb.glong_deg), msis(&sb, 80.0, -30.5, 90.5));
}
