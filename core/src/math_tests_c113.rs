// C113 part 5 (Duet D-65): crate-internal unit tests for core/src/math.rs.
//
// The `#[cfg(test)]` on the first item below is deliberate: this file is only
// compiled through `#[cfg(test)] mod math_tests_c113;` in lib.rs, and the C73
// literal audit reads each core/src file up to its first `#[cfg(test)]`. With
// the marker on the first item, the reference-table literals below are treated
// as test data, which they are.
#[cfg(test)]
use crate::math::*;
use crate::gnc::InputError;

// ---------------------------------------------------------------------------
// Reference values
//
// Source: M. Abramowitz and I. A. Stegun (eds.), Handbook of Mathematical
// Functions with Formulas, Graphs, and Mathematical Tables, National Bureau of
// Standards Applied Mathematics Series 55, U.S. Government Printing Office,
// Washington D.C., June 1964 (first printing). Read from the public-domain
// scan held by HathiTrust, item osu.32435057252231 (Ohio State University
// copy, "no.55 1964"), text view, page = printed page, read 2026-12-15:
// https://hdl.handle.net/2027/osu.32435057252231
//
// Every value is copied with all the decimals the table prints; the OCR text
// was cross-checked digit by digit against an independent libm evaluation
// (see the PR), and every row agreed to within half a unit of the last
// printed decimal. Values are written without the table's digit grouping.
//
// The table's precision differs per table, so each row carries the number of
// printed decimals `d`; the tolerance is fixed before comparison as
//     half a unit in the last printed decimal + 4 ulp of the value,
// the first term being the table's own rounding (A&S Introduction: tabulated
// values are correctly rounded), the second the IEEE-754 double rounding of
// the result and of the decimal literal.

/// (x, tabulated f(x), printed decimals, table, printed page)
type Row = (f64, f64, i32, &'static str, u32);

/// Table 4.4 (Exponential function, p.116), e^x and e^-x, 18D.
const EXP: &[Row] = &[
    (0.010, 1.010050167084168058, 18, "4.4", 116),
    (0.050, 1.051271096376024040, 18, "4.4", 116),
    (-0.010, 0.990049833749168054, 18, "4.4", 116),
    (-0.050, 0.951229424500714009, 18, "4.4", 116),
];
/// Table 4.2 (Natural logarithms, p.100), 16D.
const LN: &[Row] = &[
    (0.010, -4.6051701859880914, 16, "4.2", 100),
    (0.050, -2.9957322735539910, 16, "4.2", 100),
    (0.100, -2.3025850929940457, 16, "4.2", 100),
    (0.125, -2.0794415416798359, 16, "4.2", 100),
    (0.150, -1.8971199848858813, 16, "4.2", 100),
];
/// Table 4.1 (Common logarithms, p.95), mantissa of log10 x for x = 100..350,
/// 10D; here written as log10(x/100).
const LOG10: &[Row] = &[
    (1.25, 0.0969100130, 10, "4.1", 95),
    (1.50, 0.1760912591, 10, "4.1", 95),
    (2.00, 0.3010299957, 10, "4.1", 95),
    (3.00, 0.4771212547, 10, "4.1", 95),
    (3.50, 0.5440680444, 10, "4.1", 95),
];
/// Table 4.6 (Circular sines and cosines for radian arguments, p.142), 23D.
const SIN: &[Row] = &[
    (0.010, 0.00999983333416666468254, 23, "4.6", 142),
    (0.050, 0.04997916927067832879487, 23, "4.6", 142),
];
const COS: &[Row] = &[
    (0.010, 0.99995000041666527778026, 23, "4.6", 142),
    (0.050, 0.99875026039496624656287, 23, "4.6", 142),
];
/// Table 4.9 (Circular tangents ... for radian arguments, p.186): 9D for
/// x < 0.10, 8D from 0.10 on, as printed.
const TAN: &[Row] = &[
    (0.05, 0.050041708, 9, "4.9", 186),
    (0.10, 0.10033467, 8, "4.9", 186),
    (0.25, 0.25534192, 8, "4.9", 186),
    (0.50, 0.54630249, 8, "4.9", 186),
];
/// Table 4.14 (Inverse circular sines and tangents, p.203), 12D.
const ASIN: &[Row] = &[
    (0.050, 0.050020856806, 12, "4.14", 203),
    (0.100, 0.100167421162, 12, "4.14", 203),
];
const ATAN: &[Row] = &[
    (0.050, 0.049958395722, 12, "4.14", 203),
    (0.100, 0.099668652491, 12, "4.14", 203),
];
/// π/2 as printed at the foot of Table 4.14 (p.203), 12D.
const HALF_PI_4_14: f64 = 1.570796326795;
/// Table 4.15 (Hyperbolic functions, p.213): sinh, cosh 9D; tanh 8D.
const SINH: &[Row] = &[
    (0.10, 0.100166750, 9, "4.15", 213),
    (0.25, 0.252612317, 9, "4.15", 213),
    (0.50, 0.521095305, 9, "4.15", 213),
];
const COSH: &[Row] = &[
    (0.10, 1.005004168, 9, "4.15", 213),
    (0.25, 1.031413100, 9, "4.15", 213),
    (0.50, 1.127625965, 9, "4.15", 213),
];
const TANH: &[Row] = &[
    (0.25, 0.24491866, 8, "4.15", 213),
    (0.50, 0.46211716, 8, "4.15", 213),
];
/// Table 7.1 (Error function and its derivative, p.310), erf x, 10D.
const ERF: &[Row] = &[
    (0.10, 0.1124629160, 10, "7.1", 310),
    (0.25, 0.2763263902, 10, "7.1", 310),
    (0.50, 0.5204998778, 10, "7.1", 310),
    (1.00, 0.8427007929, 10, "7.1", 310),
];

fn pow10i(d: i32) -> f64 {
    // 10^-d by repeated division: exact enough for a tolerance and keeps the
    // function under test (pow) out of its own reference.
    let mut t = 1.0;
    for _ in 0..d {
        t /= 10.0;
    }
    t
}

fn tol(d: i32, v: f64) -> f64 {
    0.5 * pow10i(d) + 4.0 * f64::EPSILON * v.abs().max(1.0)
}

/// Compares `f` with every row; returns the first row that fails.
fn check(name: &str, f: impl Fn(f64) -> f64, rows: &[Row]) -> Result<(), String> {
    for &(x, want, d, table, page) in rows {
        let got = f(x);
        let t = tol(d, want);
        if !((got - want).abs() <= t) {
            return Err(format!(
                "{name}({x}) = {got:.25} but A&S Table {table} (p.{page}) gives {want:.25}; |diff| {:.3e} > tol {t:.3e}",
                (got - want).abs()
            ));
        }
    }
    Ok(())
}

fn ok(r: Result<(), String>) {
    if let Err(e) = r {
        panic!("{e}");
    }
}

// ---------------------------------------------------------------------------
// 1. Table comparisons, one per function (pow, acos and atan2 through the
//    identities stated with each test, since A&S tabulates them that way).

#[test]
fn exp_matches_as_table_4_4() {
    ok(check("exp", exp, EXP));
}

#[test]
fn ln_matches_as_table_4_2() {
    ok(check("ln", ln, LN));
}

#[test]
fn log10_matches_as_table_4_1() {
    ok(check("log10", log10, LOG10));
}

#[test]
fn sin_cos_match_as_table_4_6() {
    ok(check("sin", sin, SIN));
    ok(check("cos", cos, COS));
}

#[test]
fn tan_matches_as_table_4_9() {
    ok(check("tan", tan, TAN));
}

#[test]
fn asin_matches_as_table_4_14() {
    ok(check("asin", asin, ASIN));
}

/// acos x = π/2 − arcsin x (A&S 4.4.3, p.80); π/2 and arcsin both from
/// Table 4.14 (p.203), 12D each, so the tolerance is two 12D half-units.
#[test]
fn acos_matches_as_table_4_14_via_4_4_3() {
    for &(x, a, d, table, page) in ASIN {
        let want = HALF_PI_4_14 - a;
        let got = acos(x);
        let t = 2.0 * tol(d, want);
        assert!((got - want).abs() <= t, "acos({x}) = {got}, want {want} from A&S Table {table} (p.{page}), tol {t:e}");
    }
}

/// atan2(y, x) for x > 0 is arctan(y/x); for x < 0, y ≥ 0 it is
/// π − arctan(y/|x|) (A&S 4.4.8 principal branch with quadrant). arctan
/// from Table 4.14 (p.203), π = 2·(π/2) from the same page.
#[test]
fn atan2_matches_as_table_4_14_in_two_quadrants() {
    for &(t, a, d, table, page) in ATAN {
        ok(check("atan2(t, 1)", |y| atan2(y, 1.0), &[(t, a, d, table, page)]));
        // Second quadrant: both printed values contribute rounding, so the
        // tolerance is the sum of their half-units (×3 of one 12D half-unit
        // since π = 2·(π/2) doubles that one).
        let want = 2.0 * HALF_PI_4_14 - a;
        let got = atan2(t, -1.0);
        assert!((got - want).abs() <= 3.0 * tol(12, want), "atan2({t}, -1) = {got}, want {want}");
    }
}

/// pow(10, log10 x) = x, with log10 x taken from Table 4.1 (p.95): the
/// printed 10D mantissa m has |error| ≤ 5e-11, so 10^m is within
/// x·ln10·5e-11 of x (first-order; [推導]). This compares pow with the table
/// without using the crate's own log10.
#[test]
fn pow_inverts_as_table_4_1() {
    for &(x, m, d, table, page) in LOG10 {
        let got = pow(10.0, m);
        let t = x * 2.302585093 * 0.5 * pow10i(d) * 1.0001 + 4.0 * f64::EPSILON * x;
        assert!((got - x).abs() <= t, "pow(10, {m}) = {got}, want {x} (A&S Table {table}, p.{page}), tol {t:e}");
    }
}

#[test]
fn hyperbolics_match_as_table_4_15() {
    ok(check("sinh", sinh, SINH));
    ok(check("cosh", cosh, COSH));
    ok(check("tanh", tanh, TANH));
}

/// Disclosed after the first run: the tanh column of Table 4.15 (p.213)
/// prints 0.09966 800 at x = 0.10, checked against the page image (not
/// only the OCR text). Correct rounding to 8D is 0.09966 799, since
/// tanh 0.10 = 0.0996679946… . The same table's own sinh and cosh columns
/// (9D) give 0.100166750 / 1.005004168 = 0.0996679945…, which also rounds
/// to 0.09966 799. So that one printed entry is one unit high in the last
/// decimal. It is kept out of `TANH` and checked here as a documented
/// discrepancy: the printed value must sit more than half a unit but at
/// most one unit above libm (bound chosen after seeing the result, and
/// stated as such), and the sinh/cosh ratio from the same page must agree
/// with libm within its own 9D rounding.
#[test]
fn tanh_0_10_in_table_4_15_is_one_unit_high() {
    let x = 0.10;
    let got = tanh(x);
    let printed = 0.09966800;
    let d = printed - got;
    assert!(
        d > 0.5 * pow10i(8) && d <= pow10i(8),
        "tanh(0.10) = {got}, printed {printed}, diff {d:e}"
    );
    let (s, c) = (0.100166750, 1.005004168);
    let ratio = s / c;
    // |Δ(s/c)| ≤ (|Δs| + (s/c)|Δc|)/c with |Δs|, |Δc| ≤ 0.5e-9.
    let bound = (0.5e-9 + ratio * 0.5e-9) / c;
    assert!((ratio - got).abs() <= bound, "sinh/cosh from p.213 = {ratio}, libm {got}");
}

#[test]
fn erf_matches_as_table_7_1() {
    ok(check("erf", erf, ERF));
}

// ---------------------------------------------------------------------------
// 2. Property tests (exact identities; tolerances in ulp, fixed beforehand).

fn grid(a: f64, b: f64, n: usize) -> impl Iterator<Item = f64> {
    (0..=n).map(move |i| a + (b - a) * i as f64 / n as f64)
}

fn close(a: f64, b: f64, ulps: f64) -> bool {
    (a - b).abs() <= ulps * f64::EPSILON * a.abs().max(b.abs()).max(1.0)
}

#[test]
fn exp_ln_round_trip() {
    for x in grid(-20.0, 20.0, 400) {
        assert!(close(ln(exp(x)), x, 4.0), "ln(exp({x}))");
    }
    for x in grid(0.001, 1000.0, 400) {
        // Relative error of exp(ln x) is about |ln x| ulp (≤ 7 here).
        assert!(close(exp(ln(x)), x, 16.0), "exp(ln({x}))");
    }
}

#[test]
fn log10_pow_round_trip_and_ln_relation() {
    for x in grid(-10.0, 10.0, 200) {
        assert!(close(log10(pow(10.0, x)), x, 8.0), "log10(10^{x})");
    }
    for x in grid(0.01, 100.0, 200) {
        // log10 x = ln x / ln 10 (A&S 4.1.23).
        assert!(close(log10(x), ln(x) / ln(10.0), 8.0), "log10 vs ln at {x}");
    }
}

#[test]
fn pow_matches_exp_of_ln_and_integer_powers() {
    for x in grid(0.1, 10.0, 50) {
        for y in grid(-3.0, 3.0, 12) {
            // a^z = e^{z ln a} (A&S 4.2.27); error grows with |y ln x|.
            let r = exp(y * ln(x));
            assert!(close(pow(x, y), r, 64.0), "pow({x},{y})");
        }
    }
    // Negative base with integer exponent is real: (−2)^3 = −8 exactly.
    assert_eq!(pow(-2.0, 3.0), -8.0);
    assert_eq!(pow(-2.0, 2.0), 4.0);
}

#[test]
fn trig_pythagoras_parity_and_inverses() {
    for x in grid(-10.0, 10.0, 500) {
        let (s, c) = (sin(x), cos(x));
        assert!(close(s * s + c * c, 1.0, 4.0), "sin²+cos² at {x}");
        assert_eq!(sin(-x), -s, "sin odd at {x}");
        assert_eq!(cos(-x), c, "cos even at {x}");
        assert_eq!(tan(-x), -tan(x), "tan odd at {x}");
        if c.abs() > 1e-3 {
            assert!(close(tan(x), s / c, 8.0 / c.abs()), "tan = sin/cos at {x}");
        }
        // atan2 recovers the angle modulo 2π.
        let th = atan2(s, c);
        let two_pi = 2.0 * core::f64::consts::PI;
        let k = ((x - th) / two_pi).round();
        assert!((th + k * two_pi - x).abs() <= 1e-14 * x.abs().max(1.0), "atan2(sin,cos) at {x}");
    }
    for x in grid(-1.0, 1.0, 400) {
        assert!(close(sin(asin(x)), x, 4.0), "sin(asin({x}))");
        assert!(close(cos(acos(x)), x, 4.0), "cos(acos({x}))");
        assert_eq!(asin(-x), -asin(x), "asin odd at {x}");
        // asin + acos = π/2 (A&S 4.4.3).
        assert!(close(asin(x) + acos(x), core::f64::consts::FRAC_PI_2, 4.0), "asin+acos at {x}");
    }
}

#[test]
fn hyperbolic_identities_and_parity() {
    for x in grid(-5.0, 5.0, 400) {
        let (s, c, t) = (sinh(x), cosh(x), tanh(x));
        // cosh² − sinh² = 1 (A&S 4.5.16); cancellation grows like cosh².
        assert!((c * c - s * s - 1.0).abs() <= 8.0 * f64::EPSILON * c * c, "cosh²−sinh² at {x}");
        assert!(close(t, s / c, 4.0), "tanh = sinh/cosh at {x}");
        assert_eq!(sinh(-x), -s, "sinh odd at {x}");
        assert_eq!(cosh(-x), c, "cosh even at {x}");
        assert_eq!(tanh(-x), -t, "tanh odd at {x}");
        // Definitions in exponentials (A&S 4.5.1, 4.5.2).
        assert!(close(s, (exp(x) - exp(-x)) / 2.0, 8.0), "sinh def at {x}");
        assert!(close(c, (exp(x) + exp(-x)) / 2.0, 4.0), "cosh def at {x}");
    }
    assert!(tanh(40.0) == 1.0 && tanh(-40.0) == -1.0, "tanh saturates");
}

#[test]
fn erf_parity_bounds_and_monotone() {
    let mut prev = -1.0;
    for x in grid(-6.0, 6.0, 1200) {
        let e = erf(x);
        assert_eq!(erf(-x), -e, "erf odd at {x}");
        assert!((-1.0..=1.0).contains(&e), "erf bounded at {x}");
        assert!(e >= prev, "erf non-decreasing at {x}");
        prev = e;
    }
    assert_eq!(erf(0.0), 0.0);
    // erf ∞ = 1 (A&S 7.1.16 asymptotics: 1 − erf 6 < 3e-17, below 1 ulp).
    assert_eq!(erf(6.0), 1.0);
    // d/dx erf x = (2/√π) e^{−x²} (A&S 7.1.19); at x = 0 the table's second
    // column gives 2/√π = 1.1283791671 (Table 7.1, p.310, 10D). Central
    // difference with h = 1e-5 has truncation error ~ h²·|f'''|/6 < 1e-10.
    let h = 1e-5;
    let d = (erf(h) - erf(-h)) / (2.0 * h);
    assert!((d - 1.1283791671).abs() <= 0.5e-10 + 1e-10 + 1e-10, "erf'(0) = {d}");
}

// ---------------------------------------------------------------------------
// 3. Checked versions: same bits inside the domain, the right error outside.

#[test]
fn try_versions_return_same_bits_inside_domain() {
    for x in grid(-3.0, 3.0, 60) {
        assert_eq!(try_exp(x).unwrap().to_bits(), exp(x).to_bits());
        assert_eq!(try_sin(x).unwrap().to_bits(), sin(x).to_bits());
        assert_eq!(try_cos(x).unwrap().to_bits(), cos(x).to_bits());
        assert_eq!(try_tan(x).unwrap().to_bits(), tan(x).to_bits());
        assert_eq!(try_tanh(x).unwrap().to_bits(), tanh(x).to_bits());
        assert_eq!(try_sinh(x).unwrap().to_bits(), sinh(x).to_bits());
        assert_eq!(try_cosh(x).unwrap().to_bits(), cosh(x).to_bits());
        assert_eq!(try_erf(x).unwrap().to_bits(), erf(x).to_bits());
        assert_eq!(try_atan2(x, 1.5).unwrap().to_bits(), atan2(x, 1.5).to_bits());
        assert_eq!(try_pow(2.5, x).unwrap().to_bits(), pow(2.5, x).to_bits());
    }
    for x in grid(0.01, 50.0, 60) {
        assert_eq!(try_ln(x).unwrap().to_bits(), ln(x).to_bits());
        assert_eq!(try_log10(x).unwrap().to_bits(), log10(x).to_bits());
    }
    for x in grid(-1.0, 1.0, 40) {
        assert_eq!(try_asin(x).unwrap().to_bits(), asin(x).to_bits());
        assert_eq!(try_acos(x).unwrap().to_bits(), acos(x).to_bits());
    }
    assert_eq!(try_pow(-2.0, 3.0), Ok(-8.0));
    assert_eq!(try_pow(0.0, 0.0), Ok(1.0));
}

#[test]
fn try_versions_reject_out_of_domain_and_overflow() {
    use InputError::*;
    let nan = f64::NAN;
    let inf = f64::INFINITY;
    for r in [try_exp(nan), try_ln(inf), try_sin(nan), try_cos(-inf), try_tan(nan), try_tanh(nan),
              try_sinh(inf), try_cosh(nan), try_erf(nan), try_asin(nan), try_acos(inf), try_log10(nan)] {
        assert!(matches!(r, Err(NotFinite(_))), "{r:?}");
    }
    assert!(matches!(try_pow(nan, 1.0), Err(NotFinite(_))));
    assert!(matches!(try_pow(1.0, inf), Err(NotFinite(_))));
    assert!(matches!(try_atan2(nan, 1.0), Err(NotFinite(_))));

    for r in [try_ln(0.0), try_ln(-1.0), try_log10(0.0), try_log10(-1e-300),
              try_asin(1.0 + f64::EPSILON), try_acos(-1.0 - f64::EPSILON),
              try_atan2(0.0, 0.0), try_pow(-2.0, 0.5), try_pow(0.0, -1.0)] {
        assert!(matches!(r, Err(OutOfDomain(_))), "{r:?}");
    }
    // ln 0 is a pole, not just "small": the plain function gives −∞.
    assert_eq!(ln(0.0), f64::NEG_INFINITY);

    // Overflow: e^x overflows above ln(f64::MAX) = 709.78…
    for r in [try_exp(710.0), try_sinh(711.0), try_sinh(-711.0), try_cosh(711.0), try_pow(10.0, 309.0)] {
        assert!(matches!(r, Err(NonFiniteResult(_))), "{r:?}");
    }
    assert!(try_exp(709.0).is_ok());
}

// ---------------------------------------------------------------------------
// 4. Counterexamples: each check above must fail for a plausible wrong
//    implementation, otherwise it proves nothing.

#[test]
fn counterexamples_table_checks_catch_wrong_functions() {
    // Degrees taken for radians.
    let deg = |x: f64| sin(x * core::f64::consts::PI / 180.0);
    assert!(check("sin", deg, SIN).is_err());
    // cos swapped for sin.
    assert!(check("cos", sin, COS).is_err());
    // log10 mistaken for ln.
    assert!(check("ln", log10, LN).is_err());
    // A relative error of 10⁻⁹ is far above the 23D tolerance of Table 4.6.
    assert!(check("sin", |x| sin(x) * (1.0 + 1e-9), SIN).is_err());
    // Truncated Taylor series e^x ≈ 1 + x + x²/2 misses Table 4.4 at 18D.
    assert!(check("exp", |x| 1.0 + x + x * x / 2.0, EXP).is_err());
    // erf with the wrong normalisation (no 2/√π factor gives ∫₀ˣ e^{−t²}dt).
    assert!(check("erf", |x| erf(x) * 0.886226925452758, ERF).is_err());
    // tanh replaced by its small-argument form x fails at 8D.
    assert!(check("tanh", |x| x, TANH).is_err());
    // cosh replaced by e^x/2 (large-x asymptote) fails at small x.
    assert!(check("cosh", |x| exp(x) / 2.0, COSH).is_err());
    // asin replaced by atan (both odd, both ~x near 0) fails at 12D.
    assert!(check("asin", atan, ASIN).is_err());
}

#[test]
fn counterexamples_property_checks_catch_wrong_functions() {
    // An even "sin" fails parity.
    let bad_sin = |x: f64| sin(x.abs());
    assert!((bad_sin(-0.5) + bad_sin(0.5)).abs() > 0.1);
    // A "cosh" built as sinh x + 1 fails cosh² − sinh² = 1.
    let bad_cosh = |x: f64| sinh(x) + 1.0;
    let x = 1.0;
    assert!((bad_cosh(x) * bad_cosh(x) - sinh(x) * sinh(x) - 1.0).abs() > 0.1);
    // A ln with the wrong base fails exp(ln x) = x.
    let bad_ln = |x: f64| log10(x);
    assert!(!close(exp(bad_ln(5.0)), 5.0, 1e6));
    // atan(y/x) in place of atan2 loses the quadrant (θ = 2.5 rad lies in
    // the second quadrant).
    let th = 2.5;
    let bad = libm_free_atan(sin(th) / cos(th));
    assert!((bad - th).abs() > 1.0, "atan(y/x) cannot recover {th}");
    assert!((atan2(sin(th), cos(th)) - th).abs() < 1e-14);
    // An unchecked ln would accept 0 and return −∞; the checked one refuses.
    assert!(ln(0.0).is_infinite() && try_ln(0.0).is_err());
}

/// arctan through asin(x/√(1+x²)) (A&S 4.4.42 relation), so the
/// counterexample does not need a separate atan in crate::math.
fn libm_free_atan(x: f64) -> f64 {
    asin(x / (1.0 + x * x).sqrt())
}

/// arctan used by the table counterexample above.
fn atan(x: f64) -> f64 {
    libm_free_atan(x)
}

/// arctan through atan2 matches Table 4.14 directly too.
#[test]
fn arctan_table_4_14_via_atan2_and_via_asin_relation() {
    ok(check("atan via atan2", |x| atan2(x, 1.0), ATAN));
    ok(check("atan via asin", atan, ATAN));
}
