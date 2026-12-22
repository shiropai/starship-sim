//! C108 part 1 (Duet D-13): boundary-layer transition and catalytic-wall
//! relations, checked on their own (not wired into the entry simulation;
//! that is C76, so ticking C108 waits for C76).
//!
//! Pass (fixed before running; the bands are the sources' own statements):
//!  1. Fig. 9 digitization reproducible: every row of
//!     data/reference/c108/berry_horvath_fig9_flight.csv follows from its
//!     pixel position and the axis calibration of capture.md (relative
//!     5e-4, the rounding of the file).
//!  2. Berry & Horvath protuberance constant against the 7 Orbiter flight
//!     onsets of Fig. 9: with C = 27 every flight onset is predicted as
//!     tripped, (Reθ/Me)(k/δ) ≥ 27, within the digitization budget (a factor
//!     1.033, capture.md). Basis: the paper chose 27 to capture "with over
//!     95 % confidence" the tunnel and the 7 flight onsets (p. 15).
//!  3. The geometric mean of the flight values of (Reθ/Me)(k/δ) is within
//!     ±20 % of 33: "an actual best fit to the flight data provides a curve
//!     coefficient of approximately 33" (p. 15), ±20 % being the paper's
//!     repeatability spread (p. 8).
//!  4. The critical Reθ returned by the module trips at, not below, the
//!     constant; cavity constants follow the paper's own conclusion that a
//!     cavity must be about four times deeper than a protuberance is high
//!     (p. 9: 100 / 27 = 3.7).
//!  5. Catalytic relations, analytic checks: γ = 1 gives k_w equal to the
//!     one-sided wall flux speed of kinetic theory, v̄/4 with
//!     v̄ = √(8ℜT/(πM)) (an independent route to eq. 2's √(ℜT/2πM)); γ and
//!     k_w round-trip; the Goulard factor runs from 0 (k_w = 0) to 1
//!     (k_w → ∞), rises monotonically with k_w and equals 1/2 where
//!     ρ_w k_w equals the diffusion term.
//!  6. Invalid inputs return errors, never NaN.
//! A comparison of the catalytic factor with flight or arc-jet data and the
//! radiation correlation are not in this part (PR question).
use starship_core::thermo::catalytic::*;
use starship_core::thermo::transition::*;

const FIG9: &str = include_str!("../../data/reference/c108/berry_horvath_fig9_flight.csv");

struct Point { px: f64, py: f64, k: f64, r: f64 }

fn flight_points() -> Vec<Point> {
    FIG9.lines()
        .filter(|l| l.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .map(|l| {
            let f: Vec<&str> = l.split(',').collect();
            Point { px: f[0].parse().unwrap(), py: f[1].parse().unwrap(), k: f[3].parse().unwrap(), r: f[4].parse().unwrap() }
        })
        .collect()
}

#[test]
fn c108_fig9_rows_follow_from_pixels() {
    let pts = flight_points();
    assert_eq!(pts.len(), 7, "Fig. 9 has 7 flight onsets");
    for p in &pts {
        let k = 10f64.powf(-1.0 + 2.0 * (p.px - 116.6) / (832.8 - 116.6));
        let r = 10f64.powf(3.0 - 2.0 * (p.py - 51.0) / (513.3 - 51.0));
        assert!((p.k / k - 1.0).abs() <= 5e-4, "k/δ {} vs {}", p.k, k);
        assert!((p.r / r - 1.0).abs() <= 5e-4, "Reθ/Me {} vs {}", p.r, r);
    }
}

#[test]
fn c108_protuberance_constant_against_flight_onsets() {
    let budget = 10f64.powf(2.0 * 2.0 / 716.2 + 2.0 * 2.0 / 462.3);
    assert!((budget - 1.033).abs() < 1e-3, "budget as stated in capture.md");
    let mut log_sum = 0.0;
    let mut rows = Vec::new();
    for p in flight_points() {
        // Reθ/Me is the plotted quantity; take Me = 1 so the module sees it as Reθ.
        let c = try_roughness_parameter(p.r, 1.0, p.k).unwrap();
        // The same point with a realistic edge Mach number gives the same value.
        let c8 = try_roughness_parameter(p.r * 8.0, 8.0, p.k).unwrap();
        assert!((c8 / c - 1.0).abs() < 1e-12);
        rows.push(format!("{c:.2}"));
        assert!(c * budget >= BH_PROTUBERANCE, "flight onset C = {c:.2} not tripped by C = 27");
        assert!(try_roughness_onset(p.r * budget, 1.0, p.k, Disturbance::Protuberance.constant()).unwrap());
        log_sum += c.ln();
    }
    let geomean = (log_sum / 7.0).exp();
    eprintln!("C108 Fig. 9 flight (Reθ/Me)(k/δ): {} ; geometric mean {geomean:.2}", rows.join(", "));
    assert!(geomean >= 33.0 / 1.2 && geomean <= 33.0 * 1.2, "flight best fit {geomean:.2} not within ±20 % of 33");
}

#[test]
fn c108_critical_re_theta_and_cavity_constants() {
    for (me, k) in [(2.0, 0.2), (5.0, 0.35), (8.0, 1.0)] {
        let rc = try_critical_re_theta(me, k, BH_PROTUBERANCE).unwrap();
        assert!(try_roughness_onset(rc * (1.0 + 1e-12), me, k, BH_PROTUBERANCE).unwrap(), "trips at the critical value (rounding allowance 1e-12)");
        assert!(!try_roughness_onset(rc * (1.0 - 1e-9), me, k, BH_PROTUBERANCE).unwrap());
        assert!((rc * k / me - 27.0).abs() < 1e-9);
    }
    assert_eq!(Disturbance::Protuberance.constant(), 27.0);
    assert_eq!(Disturbance::CavityLength.constant(), 900.0);
    assert_eq!(Disturbance::CavityDepth.constant(), 100.0);
    let ratio = BH_CAVITY_DEPTH / BH_PROTUBERANCE;
    assert!(ratio > 3.5 && ratio < 4.0, "p. 9: nearly four times deeper ({ratio:.2})");
    assert!(try_smooth_wall_onset(150.0 * 6.0, 6.0, NASP_SMOOTH_WALL).unwrap());
    assert!(!try_smooth_wall_onset(149.0 * 6.0, 6.0, NASP_SMOOTH_WALL).unwrap());
}

#[test]
fn c108_catalytic_relations() {
    let r_star = 8.31432e3;
    for (t, m) in [(300.0, 16.0), (1500.0, 16.0), (1500.0, 14.0067), (2000.0, 15.9994)] {
        let vbar = (8.0 * r_star * t / (std::f64::consts::PI * m)).sqrt();
        let kw = try_rate_constant(1.0, t, m).unwrap();
        assert!((kw / (vbar / 4.0) - 1.0).abs() < 1e-12, "γ = 1 is the kinetic wall flux speed");
        for g in [1e-4, 3e-3, 0.05, 0.4] {
            let back = try_recombination_coefficient(try_rate_constant(g, t, m).unwrap(), t, m).unwrap();
            assert!((back / g - 1.0).abs() < 1e-12);
        }
    }
    // Goulard factor: limits, monotonicity and the half point.
    let (sc, beta, rho_e, mu_e, rho_w): (f64, f64, f64, f64, f64) = (0.5, 2.0e4, 2.0e-4, 1.5e-4, 1.0e-4);
    let diffusion = 0.47 * sc.powf(-2.0 / 3.0) * (2.0 * beta * rho_e * mu_e).sqrt();
    assert_eq!(try_goulard_factor(sc, beta, rho_e, mu_e, rho_w, 0.0).unwrap(), 0.0);
    let half = try_goulard_factor(sc, beta, rho_e, mu_e, rho_w, diffusion / rho_w).unwrap();
    assert!((half - 0.5).abs() < 1e-12);
    let big = try_goulard_factor(sc, beta, rho_e, mu_e, rho_w, 1e12).unwrap();
    assert!(big > 1.0 - 1e-9 && big <= 1.0);
    let mut last = 0.0;
    for kw in [1e-3, 1e-2, 0.1, 1.0, 10.0, 100.0, 1e4] {
        let phi = try_goulard_factor(sc, beta, rho_e, mu_e, rho_w, kw).unwrap();
        assert!(phi > last && phi < 1.0);
        last = phi;
    }
}

#[test]
fn c108_invalid_inputs_are_errors() {
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        assert!(try_transition_parameter(bad, 5.0).is_err());
        assert!(try_roughness_parameter(100.0, 5.0, bad).is_err());
        assert!(try_roughness_onset(100.0, 5.0, 0.3, bad).is_err());
        assert!(try_smooth_wall_onset(100.0, 5.0, bad).is_err());
        assert!(try_recombination_coefficient(bad, 1500.0, 16.0).is_err());
        assert!(try_rate_constant(bad, 1500.0, 16.0).is_err());
        assert!(try_goulard_factor(0.5, 2e4, 2e-4, 1.5e-4, 1e-4, bad).is_err());
    }
    for bad in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
        assert!(try_transition_parameter(100.0, bad).is_err());
        assert!(try_critical_re_theta(bad, 0.3, 27.0).is_err());
        assert!(try_critical_re_theta(5.0, bad, 27.0).is_err());
        assert!(try_critical_re_theta(5.0, 0.3, bad).is_err());
        assert!(try_recombination_coefficient(0.1, bad, 16.0).is_err());
        assert!(try_rate_constant(0.1, 1500.0, bad).is_err());
        assert!(try_goulard_factor(bad, 2e4, 2e-4, 1.5e-4, 1e-4, 1.0).is_err());
        assert!(try_goulard_factor(0.5, bad, 2e-4, 1.5e-4, 1e-4, 1.0).is_err());
        assert!(try_goulard_factor(0.5, 2e4, bad, 1.5e-4, 1e-4, 1.0).is_err());
        assert!(try_goulard_factor(0.5, 2e4, 2e-4, bad, 1e-4, 1.0).is_err());
        assert!(try_goulard_factor(0.5, 2e4, 2e-4, 1.5e-4, bad, 1.0).is_err());
    }
    assert!(try_critical_re_theta(1e300, 1e-300, 27.0).is_err(), "overflow is an error, not ∞");
}
