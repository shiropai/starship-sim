//! C28 — Super Heavy Block 2 ascent, spec §16.6 A1 calibration on Flight 7
//! (supervisor rulings 15 and 17). REPORT ONLY until the C87 propellant load
//! and the A1 validation on Flight 11 exist (§16.6 A1 boundary conditions).
//!
//! Model (along the Earth-relative velocity, steering taken from the webcast):
//!   dv/dt = (N F(τ, p_amb) − D − F_base) / m − g sin γ,  dm/dt = −N ṁ(τ),
//!   dh/dt = v sin γ,
//! with N = 33 Raptor 2 from the L1/L0 model (C84), γ(t) from a fit of the
//! Flight 7 webcast altitude and speed (vertical before the first reading at
//! T+13), the US1976 atmosphere, forebody drag D = q A_ref C_AF(M) from the
//! Saturn V analog curve (ruling 17; D5-15796-1 Fig. 2-8, AS-502/503) and the
//! powered base force F_base = −0.798 (P_b − P_∞) A_ref from the Saturn V base
//! pressure (Fig. 2-9), A_ref = π (4.5 m)².
//!
//! Calibration (A1): observables are the speed increments of 8 non-overlapping
//! windows between T+13 and MECO (T+152, sourced); parameters are the initial
//! stack mass M0 (booster dry mass = M0 − propellant − Ship, which needs the
//! unpublished loads) and 3 throttle levels τ1 (to the first break), τ2 (max-q
//! throttle bucket), τ3 (to MECO). Break times come from the webcast
//! acceleration (lowest acceleration and the end of its rise). Gauss–Newton
//! with a finite-difference Jacobian; identifiability: Jacobian rank and the
//! parameter correlation matrix (|ρ| ≥ 0.95 → not identifiable, §16.6). The
//! fit is repeated with C_AF × (1 ± u) (ruling 17); parameters whose result
//! changes by more than their own 1σ are reported as "affected by the ascent
//! Cd analog".
//! Not identifiable (full fit |ρ| ≥ 0.95) → §16.6 fallback: the liftoff mass
//! is fixed at the two ends of the priors (booster dry mass, unofficial
//! propellant loads, Ship prior) and only the throttle law is fitted; when
//! the two ends disagree the checkpoint stays report only (ruling 15).
//! Pass (report-only stage): the model and fits run and the report
//! data/reports/c28_calibration.json is current (UPDATE_C28=1 regenerates).

use serde_yaml::Value;
use starship_core::env::us1976::{at_geometric, P0};
use starship_core::raptor::l0::L0Table;
use starship_core::raptor::l1::{design_turbines, L1Params};

const G0: f64 = 9.80665;
const RE: f64 = 6.371e6;
/// Start of the fitted arc [s]: the first time the webcast altitude is
/// above 1 km (integer-km readings make the flight-path angle unusable
/// before that).
const T_START: f64 = 30.0;

fn root(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}
fn yaml(p: &str) -> Value {
    serde_yaml::from_str(&std::fs::read_to_string(root(p)).unwrap()).unwrap()
}
fn val(doc: &Value, path: &str) -> f64 {
    path.split('.').fold(doc, |v, k| &v[k])["value"].as_f64().unwrap_or_else(|| panic!("{path}"))
}

fn raptor2(doc: &Value) -> L0Table {
    let r = val(doc, "raptor.raptor2.l1.throat_radius");
    let tm = |k: &str| val(doc, &format!("raptor.raptor3.l1.{k}"));
    let p = L1Params {
        throat_area: core::f64::consts::PI * r * r,
        area_ratio: val(doc, "raptor.raptor2.l1.nozzle_area_ratio"),
        chamber_pressure: val(doc, "raptor.raptor2.l1.chamber_pressure_100"),
        mixture_ratio: val(doc, "raptor.family.mixture_ratio"),
        cstar_efficiency: val(doc, "raptor.raptor2.l1.cstar_efficiency"),
        cf_efficiency: val(doc, "raptor.raptor2.l1.cf_efficiency"),
        film_fraction: val(doc, "raptor.family.film_fraction_2019"),
        opb_mixture_ratio: tm("opb_mixture_ratio"),
        fpb_mixture_ratio: tm("fpb_mixture_ratio"),
        eta_pump_ox: tm("eta_pump_ox"),
        eta_pump_fuel: tm("eta_pump_fuel"),
        eta_turbine_ox: tm("eta_turbine_ox"),
        eta_turbine_fuel: tm("eta_turbine_fuel"),
        k_main_injector: tm("k_main_injector"),
        k_preburner_injector: tm("k_preburner_injector"),
        k_cooling_jacket: tm("k_cooling_jacket"),
        pump_inlet_ox: tm("pump_inlet_ox"),
        pump_inlet_fuel: tm("pump_inlet_fuel"),
    };
    let d = design_turbines(&p, P0, tm("turbine_inlet_temperature_opb"), tm("turbine_inlet_temperature_fpb")).unwrap();
    L0Table::from_l1_design(&p, &d, val(doc, "raptor.raptor3.l0.throttle_min"), val(doc, "raptor.raptor3.l0.table_nodes") as usize).unwrap()
}

fn table(p: &str, x: &str, y: &str) -> Vec<(f64, f64)> {
    let d = yaml(p);
    d["rows"].as_sequence().unwrap().iter().map(|r| (r[x].as_f64().unwrap(), r[y].as_f64().unwrap())).collect()
}
fn interp(t: &[(f64, f64)], x: f64) -> f64 {
    if x <= t[0].0 {
        return t[0].1;
    }
    for w in t.windows(2) {
        if x <= w[1].0 {
            return w[0].1 + (x - w[0].0) * (w[1].1 - w[0].1) / (w[1].0 - w[0].0);
        }
    }
    t[t.len() - 1].1
}

/// Webcast speed (cleaned) and flight-path angle model.
struct Webcast {
    t: Vec<f64>,
    v: Vec<f64>,
    h_coef: Vec<f64>, // altitude polynomial in (t - 80) / 70, metres
}
impl Webcast {
    fn load() -> Self {
        let j: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(root("data/reference/webcast/f7_ascent_overlay.json")).unwrap()).unwrap();
        let rows = j["rows"].as_array().unwrap();
        let mut raw: Vec<(f64, f64, Option<f64>)> = rows
            .iter()
            .filter_map(|r| r["speed_kmh"].as_f64().map(|s| (r["T"].as_f64().unwrap(), s / 3.6, r["altitude_km"].as_f64())))
            .collect();
        // Remove OCR misreads ('5' read as '9'): keep points within 6 m/s of the
        // median of their neighbours.
        let med = |k: usize| {
            let mut w: Vec<f64> = raw[k.saturating_sub(4)..(k + 5).min(raw.len())].iter().map(|x| x.1).collect();
            w.sort_by(|a, b| a.partial_cmp(b).unwrap());
            w[w.len() / 2]
        };
        let keep: Vec<bool> = (0..raw.len()).map(|k| (raw[k].1 - med(k)).abs() < 6.0).collect();
        let mut alt: Vec<(f64, f64)> = Vec::new();
        for (k, r) in raw.iter().enumerate() {
            if let Some(mut h) = r.2 {
                if r.0 >= 140.0 && h > 60.0 {
                    h -= 40.0; // '5' read as '9' in the tens digit
                }
                if keep[k] {
                    alt.push((r.0, h * 1000.0));
                }
            }
        }
        raw = raw.into_iter().zip(keep).filter(|(_, k)| *k).map(|(r, _)| r).collect();
        // Least-squares degree-6 polynomial of altitude.
        let n = 7;
        let mut a = vec![vec![0.0; n]; n];
        let mut b = vec![0.0; n];
        for (t, h) in &alt {
            let x = (t - 80.0) / 70.0;
            for i in 0..n {
                b[i] += h * x.powi(i as i32);
                for jj in 0..n {
                    a[i][jj] += x.powi((i + jj) as i32);
                }
            }
        }
        let h_coef = solve(a, b);
        Webcast { t: raw.iter().map(|r| r.0).collect(), v: raw.iter().map(|r| r.1).collect(), h_coef }
    }
    fn alt(&self, t: f64) -> f64 {
        let x = (t - 80.0) / 70.0;
        (0..self.h_coef.len()).map(|i| self.h_coef[i] * x.powi(i as i32)).sum()
    }
    fn hdot(&self, t: f64) -> f64 {
        let x = (t - 80.0) / 70.0;
        (1..self.h_coef.len()).map(|i| i as f64 * self.h_coef[i] * x.powi(i as i32 - 1)).sum::<f64>() / 70.0
    }
    /// Speed at time t from a local linear fit (±3 s).
    fn speed(&self, t: f64) -> f64 {
        let pts: Vec<(f64, f64)> = self.t.iter().zip(&self.v).filter(|(x, _)| (*x - t).abs() <= 3.0).map(|(a, b)| (*a, *b)).collect();
        let n = pts.len() as f64;
        let mt = pts.iter().map(|p| p.0).sum::<f64>() / n;
        let mv = pts.iter().map(|p| p.1).sum::<f64>() / n;
        let sxx: f64 = pts.iter().map(|p| (p.0 - mt).powi(2)).sum();
        let sxy: f64 = pts.iter().map(|p| (p.0 - mt) * (p.1 - mv)).sum();
        mv + sxy / sxx * (t - mt)
    }
    fn sin_gamma(&self, t: f64, v: f64) -> f64 {
        if t < 13.0 || v < 1.0 {
            1.0
        } else {
            (self.hdot(t) / v).clamp(-1.0, 1.0)
        }
    }
}

fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for i in 0..n {
        let p = (i..n).max_by(|x, y| a[*x][i].abs().partial_cmp(&a[*y][i].abs()).unwrap()).unwrap();
        a.swap(i, p);
        b.swap(i, p);
        for k in i + 1..n {
            let f = a[k][i] / a[i][i];
            for j in i..n {
                a[k][j] -= f * a[i][j];
            }
            b[k] -= f * b[i];
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        x[i] = (b[i] - (i + 1..n).map(|j| a[i][j] * x[j]).sum::<f64>()) / a[i][i];
    }
    x
}

struct Model {
    l0: L0Table,
    n: f64,
    a_ref: f64,
    caf: Vec<(f64, f64)>,
    base: Vec<(f64, f64)>,
    wc: Webcast,
    breaks: [f64; 2],
    meco: f64,
}
impl Model {
    /// Speed history at the given times for parameters [M0, τ1, τ2, τ3] and
    /// drag scale `cd_scale`.
    fn speeds(&self, p: &[f64; 4], cd_scale: f64, at: &[f64]) -> Option<Vec<f64>> {
        // Start at T_START from the webcast state: the liftoff phase (before the
        // first altitude readings above 1 km) has no usable flight-path angle.
        let (mut t, mut v, mut h, mut m) = (T_START, self.wc.speed(T_START), self.wc.alt(T_START), p[0]);
        let dt = 0.05;
        let mut out = Vec::new();
        let mut k = 0;
        while t < self.meco + 1e-9 && k < at.len() {
            let atm = at_geometric(h.max(0.0))?;
            let q = 0.5 * atm.density * v * v;
            let mach = v / atm.speed_of_sound;
            let drag = q * self.a_ref * interp(&self.caf, mach) * cd_scale;
            let fb = -0.798 * interp(&self.base, h / 1000.0) * 1e4 * self.a_ref;
            // Segments 1 and 2: fixed throttle. Segment 3: acceleration hold,
            // (N F - D - F_base) / m = p[3] (the webcast shows a constant
            // 18.3 m/s2 from T+90 to MECO), throttle limited to the L0 domain.
            let tau = if t < self.breaks[0] {
                p[1]
            } else if t < self.breaks[1] {
                p[2]
            } else {
                let need = p[3] * m + drag + fb;
                let (f1, _) = self.l0.eval(1.0, atm.pressure)?;
                let (f0, _) = self.l0.eval(self.l0.throttle[0], atm.pressure)?;
                let x = (need / self.n - f0) / (f1 - f0);
                (self.l0.throttle[0] + x * (1.0 - self.l0.throttle[0])).clamp(self.l0.throttle[0], 1.0)
            };
            let (f, md) = self.l0.eval(tau, atm.pressure)?;
            let g = G0 * (RE / (RE + h)).powi(2);
            let sg = self.wc.sin_gamma(t, v);
            let acc = (self.n * f - drag - fb) / m - g * sg;
            v += acc * dt;
            h += v * sg * dt;
            m -= self.n * md * dt;
            t += dt;
            while k < at.len() && t >= at[k] - 1e-9 {
                out.push(v);
                k += 1;
            }
        }
        Some(out)
    }
}

#[test]
fn c28_flight7_ascent_calibration_report_only() {
    let doc = yaml("data/vehicle.yaml");
    let l0 = raptor2(&doc);
    let wc = Webcast::load();
    let meco = val(&doc, "flights.flight7.events.meco");
    let max_q = val(&doc, "flights.flight7.events.max_q");
    // Break times from the webcast acceleration: the minimum of the
    // acceleration before max-q (start of the throttle bucket) and the time
    // after which it stops rising steeply (end of the bucket).
    let acc = |t: f64| (wc.speed(t + 2.0) - wc.speed(t - 2.0)) / 4.0;
    let tmin = (44..=75).map(|t| t as f64).min_by(|a, b| acc(*a).partial_cmp(&acc(*b)).unwrap()).unwrap();
    let tend = (tmin as i64 + 5..=110).map(|t| t as f64).find(|t| acc(*t + 3.0) - acc(*t) < 0.15).unwrap();
    // C96: MECO is now the webcast engine-icon time (T+155.1 s); the speed
    // readings end at T+153 s, so the last window stops at the earlier of the
    // two (no extrapolation past the data).
    let t_end = (meco - 1.0).min(*wc.t.last().unwrap());
    let windows: Vec<f64> = (0..=8).map(|i| T_START + (t_end - T_START) * i as f64 / 8.0).collect();
    let obs: Vec<f64> = windows.iter().map(|t| wc.speed(*t)).collect();
    let r = 4.5f64;
    let model = Model {
        l0,
        n: val(&doc, "super_heavy.engine_count"),
        a_ref: core::f64::consts::PI * r * r,
        caf: table("data/reference/aero/saturn_v_forebody_caf.yaml", "mach", "caf"),
        base: table("data/reference/aero/saturn_v_base_pressure.yaml", "altitude_km", "dp_n_per_cm2"),
        wc,
        breaks: [tmin, tend],
        meco,
    };
    let resid = |p: &[f64; 4], s: f64| -> Option<Vec<f64>> {
        let v = model.speeds(p, s, &windows)?;
        Some((0..8).map(|i| (v[i + 1] - v[i]) - (obs[i + 1] - obs[i])).collect())
    };
    // Gauss–Newton (Levenberg-damped) on the free parameters. With `m0_fixed`
    // (the §16.6 fallback: booster dry mass fixed at a prior end) the mass at
    // T+30 is M0 − 30 s × N ṁ(τ1) and only the throttle law is fitted.
    let fit = |s: f64, m0_fixed: Option<f64>| -> serde_json::Value {
        let free: Vec<usize> = if m0_fixed.is_some() { vec![1, 2, 3] } else { vec![0, 1, 2, 3] };
        let scale = [1e5, 0.01, 0.01, 0.1];
        let set_mass = |p: &mut [f64; 4]| {
            if let Some(m0) = m0_fixed {
                let md = model.l0.eval(p[1], P0).map(|x| x.1).unwrap_or(f64::NAN);
                p[0] = m0 - T_START * model.n * md;
            }
        };
        let mut p = [4.5e6, 0.95, 0.8, 18.0];
        set_mass(&mut p);
        let nf = free.len();
        let mut jac = vec![vec![0.0; nf]; 8];
        let mut ok = true;
        for _ in 0..40 {
            let Some(r0) = resid(&p, s) else { ok = false; break };
            for (c, &j) in free.iter().enumerate() {
                let mut q = p;
                let h = if (j == 1 || j == 2) && p[j] + scale[j] > 1.0 { -scale[j] } else { scale[j] };
                q[j] += h;
                set_mass(&mut q);
                let Some(r1) = resid(&q, s) else { ok = false; break };
                for i in 0..8 {
                    jac[i][c] = (r1[i] - r0[i]) / h;
                }
            }
            if !ok {
                break;
            }
            let mut a = vec![vec![0.0; nf]; nf];
            let mut b = vec![0.0; nf];
            for (ci, &ji) in free.iter().enumerate() {
                for (cj, &jj) in free.iter().enumerate() {
                    a[ci][cj] = (0..8).map(|k| jac[k][ci] * jac[k][cj]).sum::<f64>() * scale[ji] * scale[jj];
                }
                a[ci][ci] *= 1.0 + 1e-3;
                b[ci] = -(0..8).map(|k| jac[k][ci] * r0[k]).sum::<f64>() * scale[ji];
            }
            let dx = solve(a, b);
            let step = dx.iter().map(|x| x.abs()).fold(0.0, f64::max);
            let damp = if step > 20.0 { 20.0 / step } else { 1.0 };
            for (c, &j) in free.iter().enumerate() {
                p[j] += damp * dx[c] * scale[j];
            }
            p[0] = p[0].clamp(1.0e6, 9.0e6);
            p[1] = p[1].clamp(0.4, 1.0);
            p[2] = p[2].clamp(0.4, 1.0);
            p[3] = p[3].clamp(5.0, 40.0);
            set_mass(&mut p);
        }
        let r = if ok { resid(&p, s) } else { None };
        let Some(r) = r else {
            return serde_json::json!({"converged": false, "note": "model left the L0 table or atmosphere domain"});
        };
        let rms = (r.iter().map(|x| x * x).sum::<f64>() / 8.0).sqrt();
        let mut a = vec![vec![0.0; nf]; nf];
        for (ci, &ji) in free.iter().enumerate() {
            for (cj, &jj) in free.iter().enumerate() {
                a[ci][cj] = (0..8).map(|k| jac[k][ci] * jac[k][cj]).sum::<f64>() * scale[ji] * scale[jj];
            }
        }
        let inv: Vec<Vec<f64>> = (0..nf).map(|c| solve(a.clone(), (0..nf).map(|r| if r == c { 1.0 } else { 0.0 }).collect())).collect();
        let corr: Vec<Vec<f64>> = (0..nf).map(|i| (0..nf).map(|j| inv[i][j] / (inv[i][i] * inv[j][j]).sqrt()).collect()).collect();
        let maxrho = (0..nf).flat_map(|i| (0..nf).filter(move |j| *j != i).map(move |j| (i, j))).map(|(i, j)| corr[i][j].abs()).fold(0.0, f64::max);
        let mut m = a.clone();
        let mut rank = 0;
        let maxd = (0..nf).map(|i| m[i][i].abs()).fold(0.0, f64::max);
        for i in 0..nf {
            let piv = (i..nf).max_by(|x, y| m[*x][i].abs().partial_cmp(&m[*y][i].abs()).unwrap()).unwrap();
            m.swap(i, piv);
            if m[i][i].abs() > 1e-10 * maxd {
                rank += 1;
                for k in i + 1..nf {
                    let f = m[k][i] / m[i][i];
                    for jj in i..nf {
                        m[k][jj] -= f * m[i][jj];
                    }
                }
            }
        }
        serde_json::json!({
            "converged": true,
            "mass_at_T30_kg": (p[0] * 1.0).round(), "throttle_1": (p[1] * 1e4).round() / 1e4, "throttle_2": (p[2] * 1e4).round() / 1e4,
            "accel_hold_mps2": (p[3] * 1e3).round() / 1e3, "rms_window_residual_mps": (rms * 1e3).round() / 1e3,
            "rms_fraction_of_window_dv": (rms / ((obs[8] - obs[0]) / 8.0) * 1e4).round() / 1e4,
            "rank": rank, "parameters": nf, "max_abs_correlation": (maxrho * 1e4).round() / 1e4,
            "identifiable": rank == nf && maxrho < 0.95,
        })
    };
    let cd_u = yaml("data/reference/aero/c28_cd_uncertainty.yaml")["relative_uncertainty"].as_f64().unwrap();
    let full = [fit(1.0, None), fit(1.0 - cd_u, None), fit(1.0 + cd_u, None)];
    for (lab, f) in ["nominal Cd", "Cd x (1 - u)", "Cd x (1 + u)"].iter().zip(&full) {
        println!("C28: all 4 parameters, {lab}: {f}");
    }
    // §16.6 fallback when not identifiable: booster dry mass at the two ends of
    // its prior (calibration_priors), booster propellant at the two ends of the
    // unofficial 3,400-3,650 t range and the Ship at the two ends of its prior
    // plus 1,500 t propellant (unofficial).
    let pri = |k: &str| val(&doc, &format!("calibration_priors.{k}"));
    let ship_prop = val(&doc, "ship.propellant_mass");
    let lo_m0 = pri("booster_dry_mass_block2_min") + 3.400e6 + pri("ship_dry_mass_block2_min") + ship_prop;
    let hi_m0 = pri("booster_dry_mass_block2_max") + 3.650e6 + pri("ship_dry_mass_block2_max") + ship_prop;
    let fb_lo = fit(1.0, Some(lo_m0));
    let fb_hi = fit(1.0, Some(hi_m0));
    println!("C28: fallback, liftoff mass {:.0} t: {fb_lo}", lo_m0 / 1e3);
    println!("C28: fallback, liftoff mass {:.0} t: {fb_hi}", hi_m0 / 1e3);
    println!("C28: breaks T+{tmin} / T+{tend} from the webcast acceleration (Flight 7 max-q event T+{max_q}, Wikipedia, report only); 8 windows T+{T_START}..T+{t_end}");
    let report = serde_json::json!({
        "status": "report only: the full fit is not identifiable or the fallback ends disagree (spec 16.6); C87 propellant load and the Flight 11 validation are pending",
        "model": "segments: fixed throttle to the first break, fixed throttle in the max-q bucket, acceleration hold to MECO (webcast shows (F - D)/m about 18.3 m/s2 constant from T+90)",
        "breaks_s": [tmin, tend], "windows_s": windows, "observed_speed_mps": obs, "cd_relative_uncertainty": cd_u,
        "full_fit": {"nominal": full[0], "cd_minus": full[1], "cd_plus": full[2]},
        "fallback": {"liftoff_mass_low_kg": lo_m0, "low": fb_lo, "liftoff_mass_high_kg": hi_m0, "high": fb_hi},
    });
    let path = root("data/reports/c28_calibration.json");
    let text = serde_json::to_string_pretty(&report).unwrap() + "\n";
    if std::env::var("UPDATE_C28").is_ok() {
        std::fs::write(&path, &text).unwrap();
    }
    assert_eq!(report["full_fit"]["nominal"]["converged"], true);
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), text, "data/reports/c28_calibration.json is out of date (UPDATE_C28=1)");
}

/// C129 part 2 (external audit 2026-12-05 §4.2 item 3): the calibration test
/// above passes on any converged fit whose snapshot matches. This test checks
/// the internal consistency of the same `Model::speeds` integrator, with no
/// reported quantity used as a threshold: with drag, base force and gravity
/// switched off (zero C_AF and base tables, a level flight path so sin γ = 0,
/// constant altitude so the engines see one pressure) and a fixed throttle, the
/// speed must follow the rocket equation (momentum conservation for a
/// constant-exhaust-velocity rocket, Tsiolkovsky):
///   v(t) − v(t0) = c ln(m0 / (m0 − N ṁ (t − t0))),  c = F / ṁ per engine.
/// `speeds` is forward Euler with the mass at the start of each step, so each
/// step falls short of the exact increment by c (x²/2 + x³/3 + …) with
/// x = N ṁ dt / m; for x ≤ 1/2 that shortfall is at most c x², so
///   0 ≤ v_exact − v_euler ≤ c Σ_steps x²,
/// evaluated in the test over the same steps. Fixed before running.
/// Deliberately broken integrators (as in C95) must leave the bound.
#[test]
fn c28_integrator_follows_rocket_equation_without_drag_and_gravity() {
    let doc = yaml("data/vehicle.yaml");
    let l0 = raptor2(&doc);
    // Level flight at 10 km (test input): sin γ = 0 for t ≥ 13 s, h constant.
    let h0 = 10_000.0;
    let wc = Webcast { t: (25..=35).map(|t| t as f64).collect(), v: vec![500.0; 11], h_coef: vec![h0] };
    let n = val(&doc, "super_heavy.engine_count");
    let zero = vec![(0.0, 0.0), (1000.0, 0.0)];
    let model = Model { l0, n, a_ref: 1.0, caf: zero.clone(), base: zero, wc, breaks: [1e9, 1e9], meco: T_START + 41.0 };
    let tau = 0.9; // fixed throttle, test input
    let m0 = 4.5e6; // stack mass at T+30, test input
    let dt = 0.05; // the integrator's own step (Model::speeds)
    let at: Vec<f64> = (0..=8).map(|k| T_START + 5.0 * k as f64).collect();
    let v = model.speeds(&[m0, tau, tau, 0.0], 1.0, &at).expect("model left its domain");
    assert_eq!(v.len(), 9);
    let p = at_geometric(h0).unwrap().pressure;
    let (f, md) = model.l0.eval(tau, p).unwrap();
    let c = f / md;
    let mdot = n * md;
    // Output k ≥ 1 is taken after 100 k steps, output 0 after the first step.
    let steps = |k: usize| if k == 0 { 1 } else { 100 * k };
    let mass = |s: usize| m0 - mdot * dt * s as f64;
    // Error bound from the Euler steps between output 0 and output k:
    // shortfall per step = c (−ln(1 − x) − x) ≤ c x² for x ≤ 1/2.
    let bound = |k: usize| (steps(0)..steps(k)).map(|s| { let x = mdot * dt / mass(s); c * x * x }).sum::<f64>();
    let euler = |acc: &dyn Fn(f64) -> f64, mdot_used: f64, k: usize| {
        // in-test Euler with the same step count, for the broken versions
        let (mut vv, mut m) = (0.0, mass(steps(0)));
        for _ in steps(0)..steps(k) {
            vv += acc(m) * dt;
            m -= mdot_used * dt;
        }
        vv
    };
    let mut worst = 0.0f64;
    for k in 1..=8 {
        let exact = c * (mass(steps(0)) / mass(steps(k))).ln();
        let got = v[k] - v[0];
        let short = exact - got;
        worst = worst.max(short / bound(k));
        println!("C28: rocket equation check, T+{:.0}: Δv model {got:.4} m/s, exact {exact:.4} m/s, shortfall {short:.3e} (bound {:.3e})", at[k], bound(k));
        assert!(short >= -1e-9 * exact && short <= bound(k), "T+{}: Δv {got} vs rocket equation {exact}", at[k]);
    }
    println!("C28: worst shortfall / bound = {worst:.3}");
    // Broken 1: mass never decreases (propellant not burnt).
    // Broken 2: one engine's mass flow subtracted instead of N engines'.
    // Broken 3: thrust of one engine instead of N.
    let k = 8;
    let exact = c * (mass(steps(0)) / mass(steps(k))).ln();
    let thrust = n * f;
    for (name, dv) in [
        ("mass constant", euler(&|m| thrust / m, 0.0, k)),
        ("one engine's mass flow", euler(&|m| thrust / m, md, k)),
        ("one engine's thrust", euler(&|m| f / m, mdot, k)),
    ] {
        let short = exact - dv;
        println!("C28: broken ({name}): Δv {dv:.3} m/s vs exact {exact:.3} m/s");
        assert!(!(short >= -1e-9 * exact && short <= bound(k)), "broken integrator ({name}) was not caught");
    }
}
