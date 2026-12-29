//! C132 part 1 (Duet D-25), review 2 section 2: STS-1 BP 1801, report only.
//!
//! Flight temperatures of NASA CP-2283 Fig. 13(c) (PDF p. 19), read from
//! 1100 to 1250 s by data/reference/c132/digitize_sts1_fig13c.py into
//! data/reference/c132/sts1_fig13c_bp1801.yaml. The plan
//! (data/reference/c132/sts1_fig13c_plan.yaml) was committed before any model
//! temperature was computed.
//!
//! The surface reading and the 1.27 cm reading are fixed-temperature
//! boundaries of a 1.27 cm LI-900 slab (RP-1289 properties); the model
//! temperature at mid-depth (0.635 cm) is listed beside the 0.635 cm flight
//! reading for every reading after 1170 s. Runs: 0.0001 and 0.1 atm (table
//! ends, no local pressure derived), the middle start temperature ±50 K, and
//! the conductivity ×2 and ×0.5 beside them.
//!
//! Review 2 rules this comparison report only: the reading error (10-20 K)
//! is as large as the effect of a factor of two in k, so no threshold is set
//! on the model against the flight data. What is asserted: the data file
//! holds what the plan names, the solution is converged in cells and time
//! step to well under the reading bound, and every model value obeys the
//! maximum principle.

use starship_core::thermo::tps::{BackBc, ConductivityTable, Layer, Material, Solver, Stack, SurfaceBc, Table1};

type Y = serde_yaml::Value;

const R_TO_K: f64 = 5.0 / 9.0;
const K_BTU: f64 = 1.730734666; // W/(m K) per Btu_IT/(ft h R)
const CP_BTU: f64 = 4186.8; // J/(kg K) per Btu_IT/(lbm R)
const RHO_LB: f64 = 16.01846337; // kg/m3 per lbm/ft3
const ATM: f64 = 101325.0;
const DEPTH: f64 = 0.0127; // m, spacing of the surface and 1.27 cm thermocouples
const MID: f64 = 0.00635; // m
const T_COMPARE_FROM: f64 = 1170.0; // s, review 2, 2.2

fn yaml(name: &str) -> Y {
    let path = format!("{}/../data/reference/c132/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_yaml::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn nums(v: &Y) -> Vec<f64> {
    v.as_sequence().unwrap().iter().map(|x| x.as_f64().unwrap()).collect()
}

fn f(v: &Y, key: &str) -> f64 {
    v[key].as_f64().unwrap()
}

/// LI-900 of RP-1289 in SI, conductivity scaled by `k_factor`.
fn li900(k_factor: f64) -> Material {
    let y = yaml("rp1289_materials.yaml");
    let m = &y["materials"]["li900"];
    let cp = Table1::new(
        nums(&m["cp"]["t_r"]).iter().map(|t| t * R_TO_K).collect(),
        nums(&m["cp"]["cp"]).iter().map(|c| c * CP_BTU).collect(),
    );
    let k = ConductivityTable {
        t: nums(&m["k"]["t_r"]).iter().map(|t| t * R_TO_K).collect(),
        p: nums(&m["k"]["p_atm"]).iter().map(|p| p * ATM).collect(),
        k: m["k"]["rows"].as_sequence().unwrap().iter().map(|r| nums(r).iter().map(|k| k * K_BTU * k_factor).collect()).collect(),
    };
    Material { rho: f(m, "rho_lbm_ft3") * RHO_LB, cp, k }
}

/// A reading history, linear between readings, end readings held.
struct History(Vec<(f64, f64)>);

impl History {
    fn at(&self, t: f64) -> f64 {
        let h = &self.0;
        if t <= h[0].0 {
            return h[0].1;
        }
        if t >= h[h.len() - 1].0 {
            return h[h.len() - 1].1;
        }
        let i = h.windows(2).position(|w| t < w[1].0).unwrap();
        let (a, b) = (h[i], h[i + 1]);
        a.1 + (t - a.0) * (b.1 - a.1) / (b.0 - a.0)
    }
    fn last_t(&self) -> f64 {
        self.0[self.0.len() - 1].0
    }
}

struct Data {
    t0: f64,
    start: [f64; 3], // surface, 0.635 cm, 1.27 cm marker temperatures
    surface: History,
    back: History,
    /// (t, reading, bound) at 0.635 cm, t in [1170 s, last boundary reading].
    points: Vec<(f64, f64, f64)>,
}

fn data() -> Data {
    let y = yaml("sts1_fig13c_bp1801.yaml");
    let markers = y["markers"].as_sequence().unwrap();
    assert_eq!(markers.len(), 3);
    let mk = |name: &str| markers.iter().find(|m| m["curve"].as_str() == Some(name)).unwrap();
    let names = ["surface", "depth_0635", "depth_1270"];
    let t0 = names.iter().map(|n| f(mk(n), "t_s")).sum::<f64>() / 3.0;
    let start = [f(mk(names[0]), "temp_k"), f(mk(names[1]), "temp_k"), f(mk(names[2]), "temp_k")];
    let curves = y["curves"].as_sequence().unwrap();
    for c in curves.iter() {
        let t = f(c, "t_s");
        assert!((1100.0..=1250.0).contains(&t), "reading outside the window allowed by review 2: {t}");
        assert!(f(c, "reading_bound_k") > 0.0);
    }
    let history = |name: &str| {
        let mut h = vec![(f(mk(name), "t_s"), f(mk(name), "temp_k"))];
        h.extend(curves.iter().filter(|c| c["curve"].as_str() == Some(name)).map(|c| (f(c, "t_s"), f(c, "temp_k"))));
        h.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        assert!(h.windows(2).all(|w| w[1].0 > w[0].0));
        History(h)
    };
    let surface = history("surface");
    let back = history("depth_1270");
    let t_end = surface.last_t().min(back.last_t());
    let points = curves
        .iter()
        .filter(|c| c["curve"].as_str() == Some("depth_0635"))
        .map(|c| (f(c, "t_s"), f(c, "temp_k"), f(c, "reading_bound_k")))
        .filter(|p| p.0 >= T_COMPARE_FROM && p.0 <= t_end)
        .collect();
    Data { t0, start, surface, back, points }
}

#[derive(Clone, Copy)]
struct Run {
    p_atm: f64,
    mid_offset: f64,
    k_factor: f64,
}

/// Model T(0.635 cm) at each comparison time.
fn simulate(d: &Data, run: Run, cells: usize, dt: f64) -> Vec<f64> {
    assert!(cells % 2 == 0);
    let mut s = Stack::new(vec![li900(run.k_factor)], &[Layer::uniform(0, DEPTH, cells)], 300.0);
    let tm = d.start[1] + run.mid_offset;
    s.t = s
        .centres()
        .iter()
        .map(|&x| if x <= MID { d.start[0] + (tm - d.start[0]) * x / MID } else { tm + (d.start[2] - tm) * (x - MID) / MID })
        .collect();
    let solver = Solver { theta: 0.5, tol_k: 1e-9, max_iter: 50 };
    let p = run.p_atm * ATM;
    let mid = |s: &Stack| 0.5 * (s.t[cells / 2 - 1] + s.t[cells / 2]);
    let mut out = Vec::with_capacity(d.points.len());
    let mut t = d.t0;
    let mut prev = (t, mid(&s));
    for &(tp, _, _) in d.points.iter() {
        while t < tp {
            let h = dt.min(tp - t);
            let tc = t + 0.5 * h;
            s.try_step(h, p, &SurfaceBc::Temperature(d.surface.at(tc)), BackBc::Temperature(d.back.at(tc)), solver).unwrap();
            t += h;
            prev = (t, mid(&s));
        }
        assert!((prev.0 - tp).abs() < 1e-9);
        out.push(prev.1);
    }
    out
}

fn runs() -> Vec<(&'static str, Run)> {
    let mut v = Vec::new();
    for &p in &[1e-4, 0.1] {
        v.push(("base", Run { p_atm: p, mid_offset: 0.0, k_factor: 1.0 }));
        v.push(("start -50 K", Run { p_atm: p, mid_offset: -50.0, k_factor: 1.0 }));
        v.push(("start +50 K", Run { p_atm: p, mid_offset: 50.0, k_factor: 1.0 }));
        v.push(("k x2", Run { p_atm: p, mid_offset: 0.0, k_factor: 2.0 }));
        v.push(("k x0.5", Run { p_atm: p, mid_offset: 0.0, k_factor: 0.5 }));
    }
    v
}

#[test]
fn c132_sts1_bp1801_report_only() {
    let d = data();
    assert!(d.points.len() >= 10, "comparison points: {}", d.points.len());
    let min_bound = d.points.iter().map(|p| p.2).fold(f64::INFINITY, f64::min);

    // Range of every boundary and start temperature over the window.
    let t_end = d.points[d.points.len() - 1].0;
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for h in [&d.surface, &d.back] {
        for &(t, v) in h.0.iter() {
            if t <= t_end {
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
        lo = lo.min(h.at(t_end));
        hi = hi.max(h.at(t_end));
    }

    let mut table = Vec::new();
    let mut worst_change: f64 = 0.0;
    for (name, run) in runs() {
        let base = simulate(&d, run, 32, 0.25);
        let fine = simulate(&d, run, 64, 0.125);
        let change = base.iter().zip(fine.iter()).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        worst_change = worst_change.max(change);
        let start_lo = lo.min(d.start[1] + run.mid_offset);
        let start_hi = hi.max(d.start[1] + run.mid_offset);
        for &v in fine.iter() {
            assert!(v >= start_lo - 1e-6 && v <= start_hi + 1e-6, "{name} at {} atm: {v} outside [{start_lo}, {start_hi}]", run.p_atm);
        }
        table.push((name, run, fine));
    }
    assert!(worst_change < 0.5, "cells/time-step change {worst_change} K");
    assert!(worst_change < 0.2 * min_bound);

    eprintln!("STS-1 BP 1801, T(0.635 cm), report only (review 2): flight reading vs 1-D LI-900 model, K");
    eprintln!("t0 = {:.1} s, start {:.1} / {:.1} / {:.1} K; largest cells/time-step change {:.3} K", d.t0, d.start[0], d.start[1], d.start[2], worst_change);
    let mut head = String::from("    t      flight ± bound ");
    for (name, run, _) in table.iter() {
        head.push_str(&format!("| {:>11} {:<6}", name, run.p_atm));
    }
    eprintln!("{head}");
    for (i, &(t, v, b)) in d.points.iter().enumerate() {
        let mut row = format!("{t:7.1}  {v:7.1} ± {b:4.1} ");
        for (_, _, m) in table.iter() {
            row.push_str(&format!("| {:>18.1}", m[i]));
        }
        eprintln!("{row}");
    }
    for (name, run, m) in table.iter() {
        let diff: Vec<f64> = m.iter().zip(d.points.iter()).map(|(a, p)| a - p.1).collect();
        let mean = diff.iter().sum::<f64>() / diff.len() as f64;
        let max = diff.iter().fold(0.0f64, |a, &x| if x.abs() > a.abs() { x } else { a });
        let outside = m.iter().zip(d.points.iter()).filter(|(a, p)| (*a - p.1).abs() > p.2).count();
        eprintln!("{name:>11} at {:>6} atm: model - flight mean {mean:+6.1} K, largest {max:+6.1} K, {outside}/{} differ by more than the 0.635 cm reading bound (the boundary readings' own bounds are not added)", run.p_atm, diff.len());
    }
}
