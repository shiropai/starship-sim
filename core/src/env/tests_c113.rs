// C113 part 6 (Duet D-66): crate-internal tests for env (U.S. Standard
// Atmosphere 1976 and NRLMSISE-00).
//
// The first item carries #[cfg(test)] on purpose: the C73 literal audit
// (tests/checkpoints/C73_first_principle.test.ts) reads only the text before
// the first "#[cfg(test)]" of a file, and this file is only compiled for
// tests (it is included from mod.rs with `#[cfg(test)] mod tests_c113;`).
//
// U.S. Standard Atmosphere 1976 (NOAA-S/T 76-1562, NASA-TM-X-74335, NTRS
// 19770009539; constants as cited in us1976.rs, Tables 2–4, report pp. 2–3):
// * hydrostatic balance in geometric altitude, dP/dZ = −ρ g(Z) with
//   g(Z) = g₀′ (r₀/(r₀+Z))², the report's own defining equation (the model is
//   built from dP = −ρ g₀′ dH and H = r₀Z/(r₀+Z)); the central difference is
//   compared with −ρg under a bound derived below from the step size;
// * continuity of T and P at every layer base of Table 4, and the
//   temperature gradient on each side equal to that layer's L_M,b.
#[cfg(test)]
use super::us1976::*;
use crate::math::exp;

const EPS: f64 = f64::EPSILON;

/// Local gravity of the report's geopotential definition [m/s²].
fn g_of_z(z: f64) -> f64 {
    let s = R0 / (R0 + z);
    G0_PRIME * s * s
}

/// k = g₀′ M₀ / R* [K/m′].
fn k() -> f64 {
    G0_PRIME * m0() / R_STAR
}

/// Gradient L_M,b of the layer that holds geopotential height h.
fn lapse(h: f64) -> f64 {
    let mut l = LAYERS[0].1;
    for w in LAYERS.windows(2) {
        if h >= w[0].0 && h < w[1].0 {
            l = w[0].1;
        }
    }
    l
}

/// Relative bound on |central difference − dP/dZ| / |dP/dZ|, fixed before
/// running. In a layer with gradient L (P ∝ T^{−k/L}, or isothermal L = 0):
///   P_H = −kP/T,  P_HH/P_H = −(k+L)/T,  P_HHH/P_H = (k+L)(k+2L)/T².
/// With H′ = dH/dZ = r₀²/(r₀+Z)², H″/H′ = −2/(r₀+Z), H‴/H′ = 6/(r₀+Z)²:
///   P_ZZZ/P_Z = (P_HHH/P_H) H′² + 3 (P_HH/P_H) H″ + H‴/H′.
/// The central difference with step h errs by h²/6 · |P_ZZZ| (Taylor), so
/// relative h²/6 · |P_ZZZ/P_Z|. Rounding: P(z±h) share the layer walk, so
/// only the last layer step differs; allow 16 ε P for each value, giving
/// 16 ε P / h over |P_Z| = kP H′/T, i.e. 16 ε T/(k H′ h); plus 8 ε for ρ and g.
fn hydrostatic_bound(z: f64, h: f64) -> f64 {
    let a = at_geometric(z).unwrap();
    let t = a.temperature;
    let hz = geopotential(z);
    let l = lapse(hz);
    let kk = k();
    let rz = R0 + z;
    let h1 = (R0 / rz) * (R0 / rz);
    let third = ((kk + l) * (kk + 2.0 * l) / (t * t)) * h1 * h1 + 3.0 * ((kk + l) / t) * (2.0 / rz) + 6.0 / (rz * rz);
    h * h / 6.0 * third.abs() + 16.0 * EPS * t / (kk * h1 * h) + 8.0 * EPS
}

/// Test heights [m]: one inside each layer, away from the bases by far more
/// than the step (bases at H = 0, 11, 20, 32, 47, 51, 71, 84.852 km′).
const Z_POINTS: [f64; 9] = [1_000.0, 5_000.0, 15_000.0, 25_000.0, 40_000.0, 49_000.0, 60_000.0, 75_000.0, 85_000.0];

/// Step for the central difference [m]: the bound above is smallest near
/// h ≈ (48 ε T H_s / k)^{1/3}·…; 1 m keeps both terms below 1e-8.
const STEP: f64 = 1.0;

fn central_dp_dz(z: f64, h: f64) -> f64 {
    (at_geometric(z + h).unwrap().pressure - at_geometric(z - h).unwrap().pressure) / (2.0 * h)
}

#[test]
fn hydrostatic_balance_in_geometric_altitude() {
    for &z in &Z_POINTS {
        let a = at_geometric(z).unwrap();
        let want = -a.density * g_of_z(z);
        let got = central_dp_dz(z, STEP);
        let rel = ((got - want) / want).abs();
        let bound = hydrostatic_bound(z, STEP);
        assert!(rel <= bound, "z = {z}: dP/dZ {got:e} vs −ρg {want:e}, rel {rel:e} > {bound:e}");
        assert!(bound < 1e-8, "bound {bound:e} too loose to mean anything at z = {z}");
    }
}

#[test]
fn counterexamples_hydrostatic_check_catches_wrong_physics() {
    // The same comparison, with three wrong right-hand sides; each must fail.
    let mut caught = [false; 3];
    for &z in &Z_POINTS[2..] {
        let a = at_geometric(z).unwrap();
        let got = central_dp_dz(z, STEP);
        let bound = hydrostatic_bound(z, STEP);
        // (1) constant g₀′ (no inverse-square fall-off).
        let w1 = -a.density * G0_PRIME;
        // (2) density with the N₂ molecular weight instead of M₀.
        let w2 = -(a.pressure * 28.0134 / (R_STAR * a.temperature)) * g_of_z(z);
        // (3) geopotential slope dP/dH used as dP/dZ (missing H′).
        let w3 = -a.density * G0_PRIME * (R0 / (R0 + z));
        for (i, w) in [w1, w2, w3].into_iter().enumerate() {
            if ((got - w) / w).abs() > bound {
                caught[i] = true;
            }
        }
    }
    assert_eq!(caught, [true; 3]);
}

/// Geometric altitude of geopotential height H: Z = r₀H/(r₀ − H).
fn z_of_h(h: f64) -> f64 {
    R0 * h / (R0 - h)
}

/// Largest |L_M,b| of Table 4 [K/m′] and the lowest temperature of the
/// profile (at its top, 86 km) [K]: over a gap δ, T can change by at most
/// max|L|·δ and ln P by at most k·δ/T_min.
fn max_lapse() -> f64 {
    LAYERS.iter().filter(|l| !l.1.is_nan()).fold(0.0f64, |a, l| a.max(l.1.abs()))
}
fn t_min() -> f64 {
    at_geometric(86_000.0).unwrap().temperature
}
fn jump_bounds(gap: f64, t: f64) -> (f64, f64) {
    (max_lapse() * gap + 64.0 * EPS * t, k() / t_min() * gap + 64.0 * EPS)
}

#[test]
fn layers_are_continuous_and_have_table_4_gradients() {
    for b in 1..LAYERS.len() - 1 {
        let hb = LAYERS[b].0;
        let zb = z_of_h(hb);
        let d = 0.01; // m
        let lo = at_geometric(zb - d).unwrap();
        let hi = at_geometric(zb + d).unwrap();
        let mid = at_geometric(zb).unwrap();
        // Continuity: over 2 cm the jump allowed is the steepest slope times
        // the gap, plus rounding.
        let (bt, bp) = jump_bounds(2.0 * d, mid.temperature);
        let dt = (hi.temperature - lo.temperature).abs();
        assert!(dt <= bt, "T jump {dt:e} > {bt:e} at H = {hb}");
        let dp = ((hi.pressure - lo.pressure) / mid.pressure).abs();
        assert!(dp <= bp, "P jump {dp:e} > {bp:e} at H = {hb}");
        // Gradients on each side, from 100 m′ either side of the base, equal
        // Table 4's L_M,b of the layer below and above (exact for a linear T).
        let s = 100.0;
        let below = (at_geometric(zb).unwrap().temperature - at_geometric(z_of_h(hb - s)).unwrap().temperature) / s;
        let above = (at_geometric(z_of_h(hb + s)).unwrap().temperature - at_geometric(zb).unwrap().temperature) / s;
        let (lb, la) = (LAYERS[b - 1].1, LAYERS[b].1);
        let tl = 64.0 * EPS * mid.temperature / s;
        assert!((below - lb).abs() <= tl, "H = {hb}: slope below {below} vs {lb}");
        // Above the last defined base the profile ends; skip it.
        if !la.is_nan() {
            assert!((above - la).abs() <= tl, "H = {hb}: slope above {above} vs {la}");
        }
    }
}

#[test]
fn counterexample_layer_without_carried_base_is_discontinuous() {
    // A profile that restarts every layer from the sea-level T₀, P₀ (the base
    // values not carried up) is discontinuous at H = 11 km′; the continuity
    // bound of the previous test must reject it.
    let kk = k();
    let bad = |h: f64| -> (f64, f64) {
        let (hb, l) = if h < 11_000.0 { LAYERS[0] } else { LAYERS[1] };
        if l == 0.0 {
            (T0, P0 * exp(-kk * (h - hb) / T0))
        } else {
            let t = T0 + l * (h - hb);
            (t, P0 * crate::math::pow(T0 / t, kk / l))
        }
    };
    let (t1, p1) = bad(11_000.0 - 0.01);
    let (t2, p2) = bad(11_000.0 + 0.01);
    let (bt, bp) = jump_bounds(0.02, t1);
    assert!((t2 - t1).abs() > bt);
    assert!(((p2 - p1) / p1).abs() > bp);
}

// ---- NRLMSISE-00 -------------------------------------------------------------
// Source: the official Fortran as served by NRL, Geospace Science &
// Technology Branch, "Publicly Accessible Data Downloads",
// https://map.nrl.navy.mil/map/pub/nrl/NRLMSIS/NRLMSISE-00/NRLMSISE-00.FOR
// (last modified 05-Aug-2013, 2 552 lines, SHA-256
// cce0420e90781c256bc6705c4cc8056b054812d6308adccb7081bf09af0d44cb, read
// 2026-12-15). Line numbers below are lines of that file. The file ships a
// test driver (lines 2438–2549) with the 17 cases listed in
// data/reference/nrlmsise00/README.md, and no printed output of its own; the C version's test
// output (D. Brodowski, SPDF nrlmsis00_c_version) could not be read from
// this environment (connection reset on every try, 2026-12-15) 【找不到】.
// What the source itself states about the outputs, checked here:
// * GTD7 header, "NOTES ON OUTPUT VARIABLES" (lines 102–108): D(6) is the
//   sum of the mass densities of He, O, N2, O2, Ar, H and N, NOT anomalous
//   oxygen; the formula is D(6) = 1.66E-24·(4D1+16D2+28D3+32D4+40D5+D7+14D8)
//   g/cm³ (lines 268–269, 352–353, 921–922);
// * "O, H, and N are set to zero below 72.5 km" (line 96; ZN2(1) = 72.5,
//   line 153; the code also zeroes anomalous O there, lines 245–246);
// * "T(1), Exospheric temperature, is set to global average for altitudes
//   below 120 km" (lines 98–99).
use super::nrlmsise00::{gtd7, Input, Switches};

/// Driver case 1 (lines 2444–2452): day 172, UT 29000 s, 400 km, 60°N 70°W,
/// LST 16 h, F10.7A = F10.7 = 150, Ap = 4.
fn case1(alt: f64) -> Input {
    Input { iyd: 172, sec: 29000.0, alt, glat: 60.0, glong: -70.0, stl: 16.0, f107a: 150.0, f107: 150.0, ap: [4.0; 7] }
}

/// The documented GTD7 total mass density from the species densities.
fn documented_rho(d: &[f64; 9]) -> f64 {
    1.66e-24 * (4.0 * d[0] + 16.0 * d[1] + 28.0 * d[2] + 32.0 * d[3] + 40.0 * d[4] + d[6] + 14.0 * d[7])
}

/// A spread of inputs: altitudes from the ground to 1000 km and the driver's
/// variations of day, time, place and activity.
fn spread() -> Vec<Input> {
    let mut v = Vec::new();
    for &alt in &[0.0, 10.0, 30.0, 50.0, 70.0, 72.0, 75.0, 90.0, 100.0, 119.0, 150.0, 250.0, 400.0, 600.0, 1000.0] {
        v.push(case1(alt));
        v.push(Input { iyd: 81, ..case1(alt) });
        v.push(Input { sec: 75000.0, ..case1(alt) });
        v.push(Input { glat: 0.0, ..case1(alt) });
        v.push(Input { glong: 0.0, ..case1(alt) });
        v.push(Input { stl: 4.0, ..case1(alt) });
        v.push(Input { f107a: 70.0, ..case1(alt) });
        v.push(Input { f107: 180.0, ..case1(alt) });
        v.push(Input { ap: [40.0; 7], ..case1(alt) });
    }
    v
}

#[test]
fn msis_total_mass_density_is_the_documented_species_sum() {
    let sw = Switches::default();
    for inp in spread() {
        let o = gtd7(&inp, &sw);
        let want = documented_rho(&o.d);
        // Seven non-negative terms: rounding ≤ 8 ε relative each way.
        assert!((o.d[5] - want).abs() <= 16.0 * EPS * want, "alt {}: D6 {:e} vs {:e}", inp.alt, o.d[5], want);
    }
}

#[test]
fn counterexample_mass_density_with_anomalous_oxygen_is_rejected() {
    // GTD7D's "effective" density adds 16·D(9) (lines 110–112); at 400 km
    // D(9) > 0, so the same check must reject it there.
    let o = gtd7(&case1(400.0), &Switches::default());
    assert!(o.d[8] > 0.0);
    let gtd7d_like = documented_rho(&o.d) + 1.66e-24 * 16.0 * o.d[8];
    assert!((o.d[5] - gtd7d_like).abs() > 16.0 * EPS * gtd7d_like);
}

#[test]
fn msis_o_h_n_and_anomalous_o_are_zero_below_72_5_km() {
    let sw = Switches::default();
    for inp in spread() {
        let o = gtd7(&inp, &sw);
        let (ox, h, n, anm) = (o.d[1], o.d[6], o.d[7], o.d[8]);
        if inp.alt < 72.5 {
            assert_eq!((ox, h, n, anm), (0.0, 0.0, 0.0, 0.0), "alt {}", inp.alt);
        } else {
            // Counterexample side: above the node they are present.
            assert!(ox > 0.0 && h > 0.0 && n > 0.0, "alt {}: {:?}", inp.alt, o.d);
        }
    }
}

#[test]
fn msis_exospheric_temperature_is_the_global_average_below_120_km() {
    let sw = Switches::default();
    let base = gtd7(&case1(100.0), &sw).t[0];
    let mut varies_above = false;
    for inp in spread() {
        let o = gtd7(&inp, &sw);
        if inp.alt < 120.0 {
            assert_eq!(o.t[0], base, "alt {} {:?}", inp.alt, inp);
        } else if o.t[0] != gtd7(&case1(inp.alt), &sw).t[0] {
            varies_above = true;
        }
    }
    // Counterexample side: above 120 km T(1) depends on day, place and
    // activity, so the check above is not vacuous.
    assert!(varies_above);
}
