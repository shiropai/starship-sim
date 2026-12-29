//! C76 part 7 — turbulent heating of the windward line of a swept cylinder
//! (NASA TR R-104 eq. (2)/(A16)) and its transition parameter R̄* (supervisor
//! ruling 42; method in docs/findings/C50_turbulent_windward_line.md).
//!
//! Pass, separately for the wall and the edge reference state:
//!  (1) every measured point of TR R-104 fig. 4 at 40° and 60° (Mach 4.15)
//!      within ±25 % (decision 0009), at every corner of the published range
//!      of stagnation and wall temperature;
//!  (2) every measured point of TN D-3094 fig. 12(b) (60°, Mach 8) with
//!      l/D > 2 within ±25 %, at every corner of its published conditions;
//!  (3) without the factor 49/376, or with sin Λ and cos Λ exchanged, (1) or
//!      (2) fails;
//!  (4) the code equals eq. (2) as printed (≤ 1e−12), and lies within 10 % of
//!      the turbulent lines both reports drew with their own reference state;
//!  (5) the equilibrium-air table and perfect air agree at the wind-tunnel
//!      temperatures (heat transfer and R̄* ≤ 5 %); in perfect air h* and T*
//!      give the same R̄* (≤ 1e−12);
//!  (6) q(T_w) = εσT_w⁴ is solved to 1e−9 and has one solution;
//!  (7) states outside the table and illegal arguments are errors;
//!  (8) a wall colder than the coldest temperature searched is marked and its
//!      flux is not below the one solved without that floor; a warm wall is
//!      neither marked nor changed.
//! Report only: 10° and 20° of TR R-104; 45° of TN D-3094, which its p. 10
//! calls "transitional"; the points with l/D ≤ 2 of fig. 12(b): "undisturbed
//! infinite-cylinder data were obtained, except in the region near the end
//! plates" (p. 5), the bow shock becomes parallel to the cylinder "about 2 to
//! 3 diameters from the tip" (p. 6), and the low values there "could be caused
//! either by end effects or by a tendency to retain laminar flow in this
//! region" (p. 10). So of the 34 points at 40° and 60°, 28 are judged; 6 end
//! points are left out on the source's own ground, 4 of them outside ±25 %
//! (accepted in ruling 43).
//! The gates were written before the first run and not changed after it, but
//! the commit meant to show this failed unnoticed, so git holds only the
//! version after the run. They are not blind either: both figures, with the
//! authors' own lines, had been seen.
//!
//! The per-point temperatures are not published. TR R-104: stagnation 150–300 °F
//! (p. 3); (T₀ − T_wall)/T₀ = 0.12–0.28 in its typical runs at T₀ ≈ 250 °F
//! (fig. 2). TN D-3094: Mach 7.80–7.96, stagnation 840–1000 °F (p. 4), model
//! "at approximately room temperature" before each test (pp. 5–6); upper corner
//! 340 K 【推導】: about 1 s at the measured flux into the 0.76 mm steel skin.
//! Wind-tunnel air is perfect (γ = 1.4, both reports) with Sutherland's
//! viscosity, because the edge temperature of TR R-104 at 60° (165 K) is below
//! the 200 K where the CEA table starts.

#[path = "../support/unwrapped.rs"]
mod unwrapped;
use serde_json::{json, Value};
use unwrapped::us1976::viscosity;
use starship_core::gnc::InputError;
use starship_core::thermo::attachment_line::*;

const BAND: f64 = 0.25;
const GAMMA: f64 = 1.4;
const GAS_CONSTANT: f64 = 287.053; // US1976, J/(kg K)
const CP: f64 = GAMMA * GAS_CONSTANT / (GAMMA - 1.0);
const H_REF: f64 = 2.042e4; // W/(m² K), TN D-3094 p. 3
const TN_REYNOLDS: f64 = 2.55e5;
const END_REGION: f64 = 2.0; // diameters
const REPORT: &str = "data/reports/c76_turbulent_cylinder.json";
const REFERENCES: [Reference; 2] = [Reference::Wall, Reference::Edge];

fn root(p: &str) -> String {
    format!("{}/../{p}", env!("CARGO_MANIFEST_DIR"))
}

fn csv(p: &str) -> Vec<Vec<String>> {
    let text = std::fs::read_to_string(root(p)).unwrap();
    text.lines().filter(|l| !l.starts_with('#')).skip(1).map(|l| l.split(',').map(str::to_string).collect()).collect()
}

fn table() -> EquilibriumAir {
    let rows: Vec<AirRow> = csv("data/reference/c76/equilibrium_air.csv")
        .iter()
        .map(|r| r.iter().map(|x| x.parse::<f64>().unwrap()).collect::<Vec<_>>())
        .map(|v| AirRow { temperature: v[0], log10_pressure: v[1], enthalpy: v[2], log10_density_over_pressure: v[3], log10_viscosity: v[4] })
        .collect();
    EquilibriumAir::try_new(&rows).unwrap()
}

struct PerfectAir;
impl AirProperties for PerfectAir {
    fn temperature(&self, h: f64, _: f64) -> Result<f64, InputError> {
        Ok(h / CP)
    }
    fn enthalpy(&self, t: f64, _: f64) -> Result<f64, InputError> {
        Ok(CP * t)
    }
    fn density(&self, t: f64, p: f64) -> Result<f64, InputError> {
        Ok(p / (GAS_CONSTANT * t))
    }
    fn viscosity(&self, t: f64, _: f64) -> Result<f64, InputError> {
        Ok(viscosity(t))
    }
}

/// A wind-tunnel run: Mach, stagnation and wall temperature [K].
#[derive(Clone, Copy)]
struct Tunnel {
    mach: f64,
    t0: f64,
    t_w: f64,
}

struct Case {
    stream: Stream,
    edge: Edge,
    t_inf: f64,
    diameter: f64,
}

/// Stagnation pressure behind a normal shock over static pressure (Rayleigh).
fn pitot(m: f64) -> f64 {
    let g = GAMMA;
    ((g + 1.0) / 2.0 * m * m).powf(g / (g - 1.0)) * ((g + 1.0) / (2.0 * g * m * m - (g - 1.0))).powf(1.0 / (g - 1.0))
}

fn case(air: &dyn AirProperties, w: Tunnel, sweep_deg: f64, reynolds: f64, diameter: f64) -> Case {
    let sweep = sweep_deg.to_radians();
    let t_inf = w.t0 / (1.0 + 0.5 * (GAMMA - 1.0) * w.mach * w.mach);
    let speed = w.mach * (GAMMA * GAS_CONSTANT * t_inf).sqrt();
    let p_inf = reynolds * viscosity(t_inf) / (speed * diameter) * GAS_CONSTANT * t_inf;
    let stream = Stream { speed, sweep, h_inf: CP * t_inf, p_inf, p_s: p_inf * pitot(w.mach * sweep.cos()), radius: 0.5 * diameter };
    Case { stream, edge: try_edge(air, &stream).unwrap(), t_inf, diameter }
}

fn corners(machs: &[f64], t0: &[f64], wall: impl Fn(f64) -> Vec<f64>) -> Vec<Tunnel> {
    machs.iter().flat_map(|m| t0.iter().map(move |t| (*m, *t))).flat_map(|(mach, t0)| wall(t0).into_iter().map(move |t_w| Tunnel { mach, t0, t_w })).collect()
}

/// First entry: the typical run. The rest: the corners of the published range.
fn r104_runs() -> Vec<Tunnel> {
    let typical = Tunnel { mach: 4.15, t0: 394.3, t_w: 0.8 * 394.3 };
    [vec![typical], corners(&[4.15], &[338.7, 422.0], |t0| vec![0.72 * t0, 0.88 * t0])].concat()
}

fn d3094_runs() -> Vec<Tunnel> {
    let typical = Tunnel { mach: 7.88, t0: 766.5, t_w: 294.0 };
    [vec![typical], corners(&[7.80, 7.96], &[722.0, 811.0], |_| vec![294.0, 340.0])].concat()
}

type Model<'a> = &'a dyn Fn(&Case, f64, Reference) -> f64;

fn code(c: &Case, t_w: f64, r: Reference) -> f64 {
    try_turbulent_conductance(&PerfectAir, &c.edge, t_w, r).unwrap()
}

struct Point {
    source: &'static str,
    sweep: f64,
    /// Reynolds number (TR R-104) or l/D (TN D-3094).
    at: f64,
    measured: f64,
    /// Computed/measured − 1 for the typical run and each corner.
    deviations: Vec<f64>,
    judged: bool,
}

fn points(kind: &str, reference: Reference, model: Model) -> Vec<Point> {
    let nusselt = |w: Tunnel, sweep: f64, re: f64| {
        let c = case(&PerfectAir, w, sweep, re, 1.0); // the diameter cancels
        model(&c, w.t_w, reference) * c.diameter * PRANDTL / viscosity(c.t_inf)
    };
    let h_bar = |w: Tunnel, sweep: f64| model(&case(&PerfectAir, w, sweep, TN_REYNOLDS, 0.0254), w.t_w, reference) * CP / H_REF;
    let f = |s: &String| s.parse::<f64>().unwrap_or(f64::NAN);
    let r104 = csv("data/reference/c76/tr_r104_fig4.csv").into_iter().filter(|r| r[0] == kind).map(|r| {
        let (sweep, at, measured) = (f(&r[1]), f(&r[4]), f(&r[5]));
        let deviations = r104_runs().iter().map(|w| nusselt(*w, sweep, at) / measured - 1.0).collect();
        Point { source: "TR R-104 fig. 4", sweep, at, measured, deviations, judged: sweep >= 40.0 }
    });
    let d3094 = csv("data/reference/c76/tn_d3094_fig12.csv").into_iter().filter(|r| r[0] == kind).map(|r| {
        let (sweep, at, measured) = (f(&r[1]), f(&r[4]), f(&r[5]));
        let deviations = d3094_runs().iter().map(|w| h_bar(*w, sweep) / measured - 1.0).collect();
        Point { source: "TN D-3094 fig. 12", sweep, at, measured, deviations, judged: sweep == 60.0 && at > END_REGION }
    });
    r104.chain(d3094).collect()
}

fn largest(p: &Point) -> f64 {
    p.deviations.iter().fold(0.0, |a: f64, d| if d.abs() > a.abs() { *d } else { a })
}

fn failures(points: &[Point]) -> usize {
    points.iter().filter(|p| p.judged && largest(p).abs() > BAND).count()
}

fn round(x: f64) -> f64 {
    (x * 1e4).round() / 1e4
}

fn table_of(points: &[Point]) -> Vec<Value> {
    points
        .iter()
        .map(|p| json!({ "source": p.source, "sweep_deg": p.sweep, "reynolds_or_l_over_d": p.at, "measured": p.measured, "judged": p.judged, "typical_run": round(p.deviations[0]), "largest": round(largest(p)) }))
        .collect()
}

/// R̄* of the typical runs beside what each report says of its boundary layer
/// (ruling 43 §5; supports the disturbed onset of 250, not a gate).
fn r_star_of_the_tests() -> Value {
    let r = |w: Tunnel, sweep: f64, re: f64| try_r_star(&PerfectAir, &case(&PerfectAir, w, sweep, re, 1.0).edge, w.t_w).unwrap().round();
    let (d3094, r104) = (d3094_runs()[0], r104_runs()[0]);
    let range = |sweeps: [f64; 2]| {
        let all = csv("data/reference/c76/tr_r104_fig4.csv").into_iter().filter(|x| x[0] == "measured").map(|x| (x[1].parse::<f64>().unwrap(), x[4].parse::<f64>().unwrap()));
        let v: Vec<f64> = all.filter(|(s, _)| sweeps.contains(s)).map(|(s, re)| r(r104, s, re)).collect();
        [v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(0.0, f64::max)]
    };
    json!([
        { "source": "TN D-3094 60 deg, Re 1.4e5", "r_star": r(d3094, 60.0, 1.4e5), "state": "transition Reynolds number, p. 13" },
        { "source": "TN D-3094 45 deg, Re 2.55e5", "r_star": r(d3094, 45.0, TN_REYNOLDS), "state": "transitional, p. 10" },
        { "source": "TN D-3094 60 deg, Re 2.55e5", "r_star": r(d3094, 60.0, TN_REYNOLDS), "state": "turbulent, p. 10" },
        { "source": "TR R-104 40 and 60 deg", "r_star_range": range([40.0, 60.0]), "state": "turbulent level, p. 7" },
        { "source": "TR R-104 10 and 20 deg", "r_star_range": range([10.0, 20.0]), "state": "between the laminar and turbulent theory" },
    ])
}

#[test]
fn c76_turbulent_formula_against_measurements() {
    let no_profile = |c: &Case, t_w: f64, r: Reference| code(c, t_w, r) / PROFILE.powf(0.2);
    let exchanged = |c: &Case, t_w: f64, r: Reference| {
        let stream = Stream { sweep: std::f64::consts::FRAC_PI_2 - c.stream.sweep, ..c.stream };
        try_turbulent_conductance(&PerfectAir, &try_edge(&PerfectAir, &stream).unwrap(), t_w, r).unwrap()
    };
    let mut report = json!({
        "note": "C76 part 7 (ruling 42): turbulent swept-cylinder formula, computed/measured - 1. Of the 34 points at 40 and 60 deg, 28 are judged: 25 % on each at the typical run and at every corner of the published conditions. The 6 end points of TN D-3094 fig. 12(b) (l/D <= 2) are left out on the source's own ground (p. 10); 4 of them are outside 25 %. All other points are reported only. r_star: supports the transition onset, not a gate.",
        "band": BAND,
    });
    report["r_star"] = r_star_of_the_tests();
    let mut failed = Vec::new();
    for reference in REFERENCES {
        let p = points("measured", reference, &code);
        assert_eq!(p.iter().filter(|x| x.judged).count(), 15 + 13);
        for x in &p {
            println!("{reference:?} {} {}° at {:.4}: typical {:+.3}, largest {:+.3}{}", x.source, x.sweep, x.at, x.deviations[0], largest(x), if x.judged { "" } else { " (report only)" });
        }
        let broken = [failures(&points("measured", reference, &no_profile)), failures(&points("measured", reference, &exchanged))];
        println!("{reference:?}: {} judged points outside; counterexamples {broken:?}", failures(&p));
        report[format!("{reference:?}").to_lowercase()] = json!({
            "judged_points_outside": failures(&p), "points": table_of(&p),
            "authors_lines": table_of(&points("theory", reference, &code)),
            "counterexamples_points_outside": { "without_49_376": broken[0], "sweep_exchanged": broken[1] },
        });
        failed.push((failures(&p), broken));
    }
    if std::env::var("UPDATE_C76_TURBULENT").is_ok() {
        std::fs::write(root(REPORT), serde_json::to_string_pretty(&report).unwrap() + "\n").unwrap();
    }
    for (outside, broken) in failed {
        assert_eq!(outside, 0);
        assert!(broken.iter().all(|n| *n > 0));
    }
    let committed: Value = serde_json::from_str(&std::fs::read_to_string(root(REPORT)).unwrap()).unwrap();
    assert_eq!(committed, report);
}

#[test]
fn c76_turbulent_formula_is_equation_2_and_the_authors_lines() {
    for (w, sweep, re) in [(r104_runs()[1], 40.0, 1.3e6), (r104_runs()[4], 20.0, 3e6), (d3094_runs()[2], 60.0, 2.55e5)] {
        let c = case(&PerfectAir, w, sweep, re, 0.3);
        let (l, s) = (sweep.to_radians(), c.stream);
        let (mu_w, mu_0, mu_inf) = (viscosity(w.t_w), viscosity(w.t0), viscosity(c.t_inf));
        let u_normal = s.speed * l.cos();
        let printed = re.powf(0.8)
            * PRANDTL.powf(1.0 / 3.0)
            * (FRICTION_A * mu_w / mu_0 * c.t_inf / w.t_w * s.p_s / s.p_inf).powf(0.8)
            * l.sin().powf(0.6)
            * (49.0 / 376.0 * mu_0 / mu_inf * l.cos() * c.diameter / u_normal * c.edge.gradient).powf(0.2);
        let nusselt = code(&c, w.t_w, Reference::Wall) * c.diameter * PRANDTL / mu_inf;
        assert!((nusselt / printed - 1.0).abs() < 1e-12, "{nusselt} {printed}");
    }
    for (reference, source, count) in [(Reference::Wall, "TR R-104 fig. 4", 6), (Reference::Edge, "TN D-3094 fig. 12", 2)] {
        let lines: Vec<Point> = points("theory", reference, &code).into_iter().filter(|p| p.source == source).collect();
        assert_eq!(lines.len(), count);
        for p in lines {
            println!("authors' line {source} {}°: {:+.3}", p.sweep, p.deviations[0]);
            assert!(p.deviations[0].abs() < 0.10);
        }
    }
}

/// R̄* with the reference temperature instead of the reference enthalpy.
fn r_star_from_temperature(c: &Case, w: Tunnel) -> f64 {
    let t_r = c.edge.temperature + PRANDTL.powf(1.0 / 3.0) * (w.t0 - c.edge.temperature);
    let t_star = c.edge.temperature + 0.1 * (w.t_w - c.edge.temperature) + 0.6 * (t_r - c.edge.temperature);
    let nu = viscosity(t_star) * GAS_CONSTANT * t_star / c.edge.pressure;
    c.edge.spanwise / (nu * c.edge.gradient).sqrt()
}

#[test]
fn c76_equilibrium_air_agrees_with_perfect_air_when_cold() {
    let air = table();
    for w in d3094_runs() {
        for sweep in [45.0, 60.0] {
            let (cold, hot) = (case(&PerfectAir, w, sweep, TN_REYNOLDS, 0.0254), case(&air, w, sweep, TN_REYNOLDS, 0.0254));
            let r = try_r_star(&PerfectAir, &cold.edge, w.t_w).unwrap();
            assert!((r / r_star_from_temperature(&cold, w) - 1.0).abs() < 1e-12);
            assert!((try_r_star(&air, &hot.edge, w.t_w).unwrap() / r - 1.0).abs() < 0.05);
            for reference in REFERENCES {
                let ratio = try_turbulent_flux(&air, &hot.edge, w.t_w, reference).unwrap() / try_turbulent_flux(&PerfectAir, &cold.edge, w.t_w, reference).unwrap();
                assert!((ratio - 1.0).abs() < 0.05, "{sweep} {reference:?} {ratio}");
            }
        }
    }
}

/// A state chosen for the test only, not one of C50's.
const STREAM: Stream = Stream { speed: 4000.0, sweep: 0.8, h_inf: 2.5e5, p_inf: 5.0, p_s: 1000.0, radius: 1.0 };
const EMISSIVITY: f64 = 0.873;
const WALLS: (f64, f64) = (200.0, 3000.0);

#[test]
fn c76_equilibrium_wall_radiates_what_it_receives() {
    let air = table();
    let edge = try_edge(&air, &STREAM).unwrap();
    let sigma = starship_core::env::constants::STEFAN_BOLTZMANN;
    for reference in REFERENCES {
        let q = |t: f64| try_turbulent_flux(&air, &edge, t, reference).unwrap();
        let wall = try_equilibrium_wall(EMISSIVITY, WALLS, &|t| Ok(q(t))).unwrap();
        assert!((q(wall.temperature) / wall.flux - 1.0).abs() < 1e-9);
        assert!((wall.flux / (EMISSIVITY * sigma * wall.temperature.powi(4)) - 1.0).abs() < 1e-14);
        let signs: Vec<bool> = (0..=2800).map(|k| 200.0 + f64::from(k)).map(|t| q(t) > EMISSIVITY * sigma * t.powi(4)).collect();
        assert_eq!(signs.windows(2).filter(|w| w[0] != w[1]).count(), 1);
    }
    let line = try_windward_line(&air, &STREAM, 1e-4, EMISSIVITY, WALLS).unwrap();
    for reference in REFERENCES {
        let q = [f64::INFINITY, ONSET_SMOOTH, ONSET_DISTURBED, 0.0].map(|onset| line.try_flux(onset, reference).unwrap());
        assert_eq!(q[0], line.laminar.flux);
        assert!(q.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!(line.try_flux(line.r_star, reference).unwrap(), q[3], "onset is included");
    }
}

/// Perfect air, so the wall below 200 K can be solved for as well.
#[test]
fn c76_wall_below_the_table_gets_an_upper_bound() {
    let (eps, floor, hot) = (0.873, 200.0, 4000.0);
    let line = |speed: f64, rho: f64, t_inf: f64, cold: f64| {
        let p_inf = rho * GAS_CONSTANT * t_inf;
        let sweep = 26.0f64.to_radians();
        let s = Stream { speed, sweep, h_inf: CP * t_inf, p_inf, p_s: p_inf + rho * (speed * sweep.cos()).powi(2), radius: 4.5 };
        try_windward_line(&PerfectAir, &s, rho, eps, (cold, hot)).unwrap()
    };
    let walls = |l: &WindwardLine| [l.laminar, l.turbulent_wall, l.turbulent_edge];
    // 30 km and 320 m/s, near the end of the entry of C50; thin air at 1,000 m/s.
    for (speed, rho, t_inf) in [(320.0, 0.018, 226.5), (1000.0, 1e-8, 187.0)] {
        let (bound, solved) = (line(speed, rho, t_inf, floor), line(speed, rho, t_inf, 1.0));
        assert!(bound.bounded && !solved.bounded, "{speed} m/s: {:?} K, {:?} K", walls(&bound).map(|w| w.temperature), walls(&solved).map(|w| w.temperature));
        assert!(walls(&solved).iter().any(|w| w.temperature < floor), "{:?} K", walls(&solved).map(|w| w.temperature));
        for (b, s) in walls(&bound).iter().zip(&walls(&solved)) {
            assert!(b.flux >= s.flux * (1.0 - 1e-9), "bound {} W/m² below the solution {}", b.flux, s.flux);
            assert!(s.temperature < floor || (b.flux / s.flux - 1.0).abs() < 1e-9, "a wall above the floor was changed");
        }
    }
    let (warm, solved) = (line(3000.0, 1e-3, 250.0, floor), line(3000.0, 1e-3, 250.0, 1.0));
    assert!(!warm.bounded && !solved.bounded);
    for (b, s) in walls(&warm).iter().zip(&walls(&solved)) {
        assert!((b.flux / s.flux - 1.0).abs() < 1e-9);
    }
}

#[test]
fn c76_turbulent_states_outside_the_data_are_errors() {
    let air = table();
    assert_eq!(air.density(199.9, 1e3), Err(InputError::OutOfDomain("air temperature")));
    assert_eq!(air.viscosity(10_000.1, 1e3), Err(InputError::OutOfDomain("air temperature")));
    assert_eq!(air.temperature(1e4, 1e3), Err(InputError::OutOfDomain("air enthalpy")));
    assert_eq!(air.enthalpy(300.0, 0.09), Err(InputError::OutOfDomain("air pressure")));
    assert_eq!(air.enthalpy(300.0, 1.1e7), Err(InputError::OutOfDomain("air pressure")));
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(air.enthalpy(bad, 1e3).is_err() && air.enthalpy(300.0, bad).is_err() && air.temperature(bad, 1e3).is_err());
        for s in [
            Stream { speed: bad, ..STREAM },
            Stream { sweep: bad, ..STREAM },
            Stream { h_inf: bad, ..STREAM },
            Stream { p_inf: bad, ..STREAM },
            Stream { p_s: bad, ..STREAM },
            Stream { radius: bad, ..STREAM },
        ] {
            assert!(try_edge(&air, &s).is_err(), "{s:?}");
        }
        assert!(try_windward_line(&air, &STREAM, bad, EMISSIVITY, WALLS).is_err());
        assert!(try_windward_line(&air, &STREAM, 1e-4, bad, WALLS).is_err());
        assert!(try_r_star(&air, &try_edge(&air, &STREAM).unwrap(), bad).is_err());
    }
    // No solution in the range, and an incomplete table.
    assert!(try_equilibrium_wall(EMISSIVITY, WALLS, &|_| Ok(1e9)).is_err());
    let row = |t: f64, p: f64| AirRow { temperature: t, log10_pressure: p, enthalpy: t, log10_density_over_pressure: 0.0, log10_viscosity: 0.0 };
    assert!(EquilibriumAir::try_new(&[]).is_err());
    assert!(EquilibriumAir::try_new(&[row(1.0, 0.0), row(1.0, 1.0), row(2.0, 0.0)]).is_err());
    assert!(EquilibriumAir::try_new(&[row(1.0, 0.0), row(1.0, 1.0), row(2.0, 0.0), row(2.0, 1.0)]).is_ok());
}
