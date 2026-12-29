//! C28 — Super Heavy Block 2 ascent, spec §16.6 A1 calibration on Flight 7
//! (supervisor rulings 15 and 17). REPORT ONLY: the masses are not identifiable
//! and the A1 validation on Flight 11 is pending (§16.6 A1 boundary conditions).
//!
//! Model (along the Earth-relative velocity, steering taken from the webcast):
//!   dv/dt = (N F(τ, p_amb) − D − F_base) / m − g sin γ,  dm/dt = −N ṁ(τ),
//!   dh/dt = v sin γ,
//! with N = 33 Raptor 2 from the L1/L0 model (C84), γ(t) from a fit of the
//! Flight 7 webcast altitude and speed (vertical before the first reading at
//! T+13), WGS84 normal gravity at the pad's latitude and the flight altitude
//! (supervisor review 2026-12-22-e section 3), the US1976 atmosphere, forebody
//! drag D = q A_ref C_AF(M) from the Saturn V analog curve (ruling 17; D5-15796-1 Fig. 2-8, AS-502/503) and the
//! powered base force F_base = −0.798 (P_b − P_∞) A_ref from the Saturn V base
//! pressure (Fig. 2-9), A_ref = π (4.5 m)².
//!
//! Calibration (A1): observables are the speed increments of 8 non-overlapping
//! windows between T+13 and MECO (T+152, sourced); parameters are the initial
//! stack mass M0 (booster dry mass = M0 − propellant − Ship, whose dry mass is
//! unpublished) and 3 throttle levels τ1 (to the first break), τ2 (max-q
//! throttle bucket), τ3 (to MECO). Break times come from the webcast
//! acceleration (lowest acceleration and the end of its rise). Least squares
//! with bounds by an active set (tests/support/bounded_fit.rs; the former
//! clipping stopped short of the minimum while the report said converged,
//! supervisor review 2026-12-22-c section 8.2); identifiability, with
//! parameters at a bound fixed there: Jacobian rank and the
//! parameter correlation matrix (|ρ| ≥ 0.95 → not identifiable, §16.6). The
//! fit is repeated with C_AF × (1 ± u) (ruling 17); parameters whose result
//! changes by more than their own 1σ are reported as "affected by the ascent
//! Cd analog".
//! Not identifiable (supervisor ruling 2026-12-22-d: a throttle at its bound,
//! and a residual nearly flat in the liftoff mass) → §16.6 fallback: the liftoff mass
//! is fixed at the two ends of the priors (booster and Ship dry mass; both
//! propellant loads are sourced) and only the throttle law is fitted; when
//! the two ends disagree the checkpoint stays report only (ruling 15).
//! Pass (report-only stage): the model and fits run and the report
//! data/reports/c28_calibration.json is current (UPDATE_C28=1 regenerates).

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use unwrapped::{geopotential_height, normal_gravity};
#[path = "../support/bounded_fit.rs"]
mod bounded_fit;
use bounded_fit::{normal_matrix, root_mean_square, solve, sum_of_squares, Bounds, Fit};
use serde_yaml::Value;
use starship_core::env::earth::{wgs84_f, WGS84_A, WGS84_M};
use starship_core::env::us1976::{at_geometric, P0};
use starship_core::raptor::l0::L0Table;
use starship_core::raptor::l1::{design_turbines, L1Params};

/// Normal gravity [m/s²] at height `h` [m] and geodetic latitude `lat` [rad]:
/// TR8350.2 eq. (4-3), the integrand of `unwrapped::geopotential_height`.
fn gravity(lat: f64, h: f64) -> f64 {
    let (f, x) = (wgs84_f(), h / WGS84_A);
    normal_gravity(lat) * (1.0 - 2.0 * (1.0 + f + WGS84_M - 2.0 * f * lat.sin().powi(2)) * x + 3.0 * x * x)
}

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

struct Model {
    l0: L0Table,
    n: f64,
    /// Geodetic latitude of the pad [rad].
    lat: f64,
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
            let g = gravity(self.lat, h);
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

/// The model of Flight 7 with the readings it is fitted to.
struct Problem {
    model: Model,
    windows: Vec<f64>,
    obs: Vec<f64>,
    max_q: f64,
}

fn problem(doc: &Value) -> Problem {
    let l0 = raptor2(doc);
    let wc = Webcast::load();
    let meco = val(doc, "flights.flight7.events.meco");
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
        n: val(doc, "super_heavy.engine_count"),
        lat: val(doc, "launch_site.starbase_latitude").to_radians(),
        a_ref: core::f64::consts::PI * r * r,
        caf: table("data/reference/aero/saturn_v_forebody_caf.yaml", "mach", "caf"),
        base: table("data/reference/aero/saturn_v_base_pressure.yaml", "altitude_km", "dp_n_per_cm2"),
        wc,
        breaks: [tmin, tend],
        meco,
    };
    Problem { model, windows, obs, max_q: val(doc, "flights.flight7.events.max_q") }
}

const NAMES: [&str; 4] = ["mass_at_T30_kg", "throttle_1", "throttle_2", "accel_hold_mps2"];
const LOW: [f64; 4] = [1.0e6, 0.4, 0.4, 5.0];
const HIGH: [f64; 4] = [9.0e6, 1.0, 1.0, 40.0];
const SCALE: [f64; 4] = [1e5, 0.01, 0.01, 0.1];
/// Starting points: the first is the one used since the first version.
const STARTS: [[f64; 4]; 4] = [[4.5e6, 0.95, 0.8, 18.0], [3.0e6, 0.6, 0.55, 15.0], [6.5e6, 0.7, 0.9, 15.0], [3.8e6, 0.8, 0.6, 20.0]];

/// Holds outside the throttle range: full throttle gives 6,500 t less than
/// 25 m/s², the lowest throttle gives 2,000 t more than 12 m/s². The hold
/// parameter then has no effect: a flat region, not a minimum.
const UNREACHABLE_HOLDS: [[f64; 4]; 2] = [[6.5e6, 0.7, 0.9, 25.0], [2.0e6, 0.45, 0.45, 12.0]];

impl Problem {
    fn residual(&self, p: &[f64; 4], cd_scale: f64) -> Option<Vec<f64>> {
        let v = self.model.speeds(p, cd_scale, &self.windows)?;
        Some((0..8).map(|i| (v[i + 1] - v[i]) - (self.obs[i + 1] - self.obs[i])).collect())
    }

    /// All four parameters from the free ones. With `m0` (the §16.6 fallback:
    /// liftoff mass fixed at a prior end) the mass at T+30 is
    /// M0 − 30 s × N ṁ(τ1) and only the throttle law is fitted.
    fn parameters(&self, x: &[f64], m0: Option<f64>) -> Option<[f64; 4]> {
        match m0 {
            None => Some([x[0], x[1], x[2], x[3]]),
            Some(m0) => Some([m0 - T_START * self.model.n * self.model.l0.eval(x[0], P0)?.1, x[0], x[1], x[2]]),
        }
    }

    fn free(m0: Option<f64>) -> core::ops::Range<usize> {
        if m0.is_some() { 1..4 } else { 0..4 }
    }

    fn bounds(m0: Option<f64>) -> Bounds {
        let k = Self::free(m0);
        Bounds { low: LOW[k.clone()].to_vec(), high: HIGH[k.clone()].to_vec(), scale: SCALE[k].to_vec() }
    }

    fn fit(&self, cd_scale: f64, m0: Option<f64>, start: &[f64; 4]) -> Option<Fit> {
        bounded_fit::fit(|x| self.residual(&self.parameters(x, m0)?, cd_scale), &start[Self::free(m0)], &Self::bounds(m0))
    }

    /// The best fit of all starting points as a report entry.
    fn entry(&self, cd_scale: f64, m0: Option<f64>) -> serde_json::Value {
        let fits: Vec<Fit> = STARTS.iter().filter_map(|s| self.fit(cd_scale, m0, s)).collect();
        let Some(best) = fits.iter().min_by(|a, b| sum_of_squares(&a.residual).total_cmp(&sum_of_squares(&b.residual))) else {
            return serde_json::json!({"converged": false, "note": "model left the L0 table or atmosphere domain"});
        };
        let p = self.parameters(&best.x, m0).unwrap();
        let rms = root_mean_square(&best.residual);
        let names = &NAMES[Self::free(m0)];
        let held: Vec<&str> = (0..names.len()).filter(|&i| best.at_bound[i]).map(|i| names[i]).collect();
        let inner: Vec<usize> = (0..names.len()).filter(|&i| !best.at_bound[i]).collect();
        let (rank, max_rho) = identifiability(&normal_matrix(&best.jacobian, &inner));
        let reached = fits.iter().filter(|f| f.converged && same_minimum(f, best)).count();
        println!("C28 fit: {reached} of {} starts, last step {:.1e}", STARTS.len(), best.last_step);
        let digits = |x: f64, d: i32| (x * 10f64.powi(d)).round() / 10f64.powi(d);
        serde_json::json!({
            "converged": best.converged, "found_from_three_or_more_starts": reached >= 3,
            "mass_at_T30_kg": digits(p[0], -2), "throttle_1": digits(p[1], 4), "throttle_2": digits(p[2], 4),
            "accel_hold_mps2": digits(p[3], 3), "rms_window_residual_mps": digits(rms, 3),
            "rms_fraction_of_window_dv": digits(rms / ((self.obs[8] - self.obs[0]) / 8.0), 4),
            "fixed_at_bound": held, "parameters": names.len(), "parameters_inside_bounds": inner.len(),
            "rank": rank, "max_abs_correlation": digits(max_rho, 4),
            "identifiable_with_the_bound_parameters_fixed": best.converged && rank == inner.len() && max_rho < 0.95,
        })
    }
}

/// (liftoff mass [kg], residual [m/s]) of the best throttle law at nine liftoff
/// masses between the two ends.
fn fixed_mass_profile(problem: &Problem, [lo, hi]: [f64; 2]) -> Vec<(f64, f64)> {
    (0..=8)
        .map(|k| lo + (hi - lo) * f64::from(k) / 8.0)
        .map(|m0| (m0, root_mean_square(&problem.fit(1.0, Some(m0), &STARTS[0]).unwrap().residual)))
        .collect()
}

/// Two fits at the same minimum: residuals within 1e-3 m/s of each other.
fn same_minimum(a: &Fit, b: &Fit) -> bool {
    (root_mean_square(&a.residual) - root_mean_square(&b.residual)).abs() < 1e-3
}

/// Rank of JᵀJ and the largest correlation between two parameters.
fn identifiability(a: &[Vec<f64>]) -> (usize, f64) {
    let n = a.len();
    let mut m = a.to_vec();
    let largest = (0..n).map(|i| m[i][i].abs()).fold(0.0, f64::max);
    let mut rank = 0;
    for i in 0..n {
        let pivot = (i..n).max_by(|x, y| m[*x][i].abs().total_cmp(&m[*y][i].abs())).unwrap();
        m.swap(i, pivot);
        if m[i][i].abs() > 1e-10 * largest {
            rank += 1;
            for k in i + 1..n {
                let f = m[k][i] / m[i][i];
                for j in i..n {
                    m[k][j] -= f * m[i][j];
                }
            }
        }
    }
    let inverse: Vec<Vec<f64>> = (0..n).map(|c| solve(a.to_vec(), (0..n).map(|r| if r == c { 1.0 } else { 0.0 }).collect())).collect();
    let rho = |i: usize, j: usize| (inverse[i][j] / (inverse[i][i] * inverse[j][j]).sqrt()).abs();
    (rank, (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| rho(i, j)).fold(0.0, f64::max))
}

/// Ends of the liftoff mass (§16.6 fallback): booster dry mass at the two ends
/// of its prior (calibration_priors), the Ship at the two ends of its prior, and
/// the sourced propellant loads of the same SpaceX page (3,400 t and 1,500 t).
fn liftoff_mass_ends(doc: &Value) -> [f64; 2] {
    let prior = |k: &str| val(doc, &format!("calibration_priors.{k}"));
    let propellant = val(doc, "super_heavy.propellant_mass_block2") + val(doc, "ship.propellant_mass");
    ["min", "max"].map(|end| prior(&format!("booster_dry_mass_block2_{end}")) + prior(&format!("ship_dry_mass_block2_{end}")) + propellant)
}

#[test]
fn c28_flight7_ascent_calibration_report_only() {
    let doc = yaml("data/vehicle.yaml");
    let problem = problem(&doc);
    let cd_u = yaml("data/reference/aero/c28_cd_uncertainty.yaml")["relative_uncertainty"].as_f64().unwrap();
    let full = [1.0, 1.0 - cd_u, 1.0 + cd_u].map(|s| problem.entry(s, None));
    for (lab, f) in ["nominal Cd", "Cd x (1 - u)", "Cd x (1 + u)"].iter().zip(&full) {
        println!("C28: all 4 parameters, {lab}: {f}");
    }
    let [lo_m0, hi_m0] = liftoff_mass_ends(&doc);
    let (fb_lo, fb_hi) = (problem.entry(1.0, Some(lo_m0)), problem.entry(1.0, Some(hi_m0)));
    println!("C28: fallback, liftoff mass {:.0} t: {fb_lo}", lo_m0 / 1e3);
    println!("C28: fallback, liftoff mass {:.0} t: {fb_hi}", hi_m0 / 1e3);
    let [tmin, tend] = problem.model.breaks;
    println!("C28: breaks T+{tmin} / T+{tend} from the webcast acceleration (Flight 7 max-q event T+{}, Wikipedia, report only); 8 windows T+{T_START}..T+{}", problem.max_q, problem.windows[8]);
    // How well the data fix the mass: the best fit at liftoff masses between the ends.
    let profile: Vec<serde_json::Value> = fixed_mass_profile(&problem, [lo_m0, hi_m0]).iter().map(|(m, r)| serde_json::json!([(m / 1e3).round(), (r * 1e3).round() / 1e3])).collect();
    let nominal = &full[0];
    assert!(nominal["fixed_at_bound"].as_array().is_some_and(|b| !b.is_empty()), "the reason below no longer holds: {nominal}");
    let report = serde_json::json!({
        "identifiable": false,
        "identifiable_reason": "supervisor ruling 2026-12-22-d: throttle 1 sits at its upper bound, so the correlations hold only if that throttle is known, which it is not (3 of 4 parameters can move); the residual against a fixed liftoff mass (rms_by_fixed_liftoff_mass_t_mps) is nearly flat down to the lowest mass, so the data set no lower limit",
        "status": "report only (supervisor rulings 15 and review 2026-12-22-c section 8.2): the Flight 11 validation is pending, whatever the identifiability below says",
        "model": "segments: fixed throttle to the first break, fixed throttle in the max-q bucket, acceleration hold to MECO (webcast shows (F - D)/m about 18.3 m/s2 constant from T+90)",
        "method": "least squares with bounds (tests/support/bounded_fit.rs): converged means that the last undamped step is below 1e-4 of the parameter scales and the gradient holds every parameter listed in fixed_at_bound at its bound; rank and correlation are computed with those parameters fixed",
        "breaks_s": [tmin, tend], "windows_s": problem.windows, "observed_speed_mps": problem.obs, "cd_relative_uncertainty": cd_u,
        "full_fit": {"nominal": full[0], "cd_minus": full[1], "cd_plus": full[2]},
        "rms_by_fixed_liftoff_mass_t_mps": profile,
        "fallback": {"liftoff_mass_low_kg": lo_m0, "low": fb_lo, "liftoff_mass_high_kg": hi_m0, "high": fb_hi},
    });
    let path = root("data/reports/c28_calibration.json");
    let text = serde_json::to_string_pretty(&report).unwrap() + "\n";
    if std::env::var("UPDATE_C28").is_ok() {
        std::fs::write(&path, &text).unwrap();
    }
    for f in full.iter().chain([&fb_lo, &fb_hi]) {
        assert!(f["converged"] == true && f["found_from_three_or_more_starts"] == true, "{f}");
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap_or_default(), text, "data/reports/c28_calibration.json is out of date (UPDATE_C28=1)");
}

/// The gravity used here is the slope of the core's geopotential height, 9.7903
/// m/s² on the ground at the pad (review 2026-12-22-e). The former standard
/// value at 45 deg with a 6,371 km sphere must be caught at every height flown.
#[test]
fn c28_gravity_is_that_of_the_launch_site() {
    const G0: f64 = 9.80665;
    let lat = val(&yaml("data/vehicle.yaml"), "launch_site.starbase_latitude").to_radians();
    assert!((gravity(lat, 0.0) - 9.7903).abs() < 5e-5);
    for h in [1.0e3, 1.0e4, 3.0e4, 6.0e4] {
        let slope = |lat: f64| G0 * (geopotential_height(h + 10.0, lat) - geopotential_height(h - 10.0, lat)) / 20.0;
        let former = G0 * (6.371e6 / (6.371e6 + h)).powi(2);
        println!("C28 gravity at {h:.0} m: {:.5}, former {former:.5}", gravity(lat, h));
        assert!((gravity(lat, h) - slope(lat)).abs() < 1e-6);
        assert!((former - slope(lat)).abs() > 1e-2, "the former gravity was not caught");
    }
}

/// The method before review 2026-12-22-c section 8.2: solve without the bounds,
/// clip each parameter afterwards, accept every step. Same differences, damping
/// and step limit as then. The counterexample below.
fn clipped_fit(problem: &Problem) -> Fit {
    let b = Problem::bounds(None);
    let f = |x: &[f64]| problem.residual(&[x[0], x[1], x[2], x[3]], 1.0);
    let mut x = STARTS[0].to_vec();
    for _ in 0..40 {
        let r0 = f(&x).unwrap();
        let columns: Vec<Vec<f64>> = (0..4)
            .map(|j| {
                let sign = if (j == 1 || j == 2) && x[j] + SCALE[j] > 1.0 { -1.0 } else { 1.0 };
                let mut q = x.clone();
                q[j] += sign * SCALE[j];
                f(&q).unwrap().iter().zip(&r0).map(|(p, m)| sign * (p - m)).collect()
            })
            .collect();
        let mut a = normal_matrix(&columns, &[0, 1, 2, 3]);
        for (i, row) in a.iter_mut().enumerate() {
            row[i] *= 1.0 + 1e-3;
        }
        let dx = solve(a, columns.iter().map(|c| -c.iter().zip(&r0).map(|(p, m)| p * m).sum::<f64>()).collect());
        let largest = dx.iter().map(|d| d.abs()).fold(0.0, f64::max);
        let damp = if largest > 20.0 { 20.0 / largest } else { 1.0 };
        x = (0..4).map(|i| (x[i] + damp * dx[i] * SCALE[i]).clamp(LOW[i], HIGH[i])).collect();
    }
    let r = f(&x).unwrap();
    bounded_fit::examine(&f, x, r, &b).unwrap()
}

/// Review 2026-12-22-c section 8.2 item 3. Fixed-mass fits are special cases of
/// the four-parameter fit, so none may fit better; every starting point must
/// lead to one minimum. The former clipping method must fail both tests.
#[test]
fn c28_fit_is_the_minimum_within_the_bounds() {
    let doc = yaml("data/vehicle.yaml");
    let problem = problem(&doc);
    let [lo, hi] = liftoff_mass_ends(&doc);
    let rms = |f: &Fit| root_mean_square(&f.residual);
    let fits: Vec<Fit> = STARTS.iter().map(|s| problem.fit(1.0, None, s).unwrap()).collect();
    for (s, f) in STARTS.iter().zip(&fits) {
        println!("C28 start {s:?}: {:.4} m/s at {:?}, step {:.1e}, at bound {:?}", rms(f), f.x, f.last_step, f.at_bound);
        assert!(f.converged && same_minimum(f, &fits[0]));
        for (i, (x, y)) in f.x.iter().zip(&fits[0].x).enumerate() {
            assert!((x - y).abs() < 0.01 * SCALE[i], "{}: {x} and {y}", NAMES[i]);
        }
    }
    for start in &UNREACHABLE_HOLDS {
        let flat = problem.fit(1.0, None, start).unwrap();
        println!("C28 start {start:?}, hold out of reach: {:.1} m/s, step {}, converged {}", rms(&flat), flat.last_step, flat.converged);
        assert!(!flat.converged || same_minimum(&flat, &fits[0]), "a flat region was called a minimum");
    }
    let fixed: Vec<f64> = fixed_mass_profile(&problem, [lo, hi]).iter().map(|x| x.1).collect();
    let best_fixed = fixed.iter().cloned().fold(f64::MAX, f64::min);
    println!("C28 fixed liftoff masses {:.0} to {:.0} t: {fixed:.3?} m/s", lo / 1e3, hi / 1e3);
    assert!(rms(&fits[0]) <= best_fixed + 1e-6);
    let old = clipped_fit(&problem);
    println!("C28 counterexample, clipping: {:.3} m/s at {:?}, step {:.1e}", rms(&old), old.x, old.last_step);
    assert!(!old.converged && rms(&old) > best_fixed, "the clipping method was not caught");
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
    let model = Model { l0, n, lat: 0.0, a_ref: 1.0, caf: zero.clone(), base: zero, wc, breaks: [1e9, 1e9], meco: T_START + 41.0 };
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
