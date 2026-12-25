//! C111 part 1 (Duet D-116): linear stability margins of a loop transfer
//! function L(s) = K · Π(s − zᵢ) / Π(s − pⱼ) · e^(−sT).
//!
//! What it gives, and nothing more: gain crossovers (|L(jω)| = 1) with the
//! phase margin and delay margin at each, phase crossovers (∠L(jω) = −180°
//! mod 360°) with the gain factor 1/|L| at each, the upper and lower gain
//! margins, and the Nyquist count Z = N + P of closed-loop right-half-plane
//! poles. It designs no controller and picks no gain, and it states no
//! margin requirement (Duet.md D-116; supervisor review 2026-12-24-a item 4):
//! C111 does not pass because of this module.
//!
//! Definitions (textbook frequency-response definitions; the delay margin is
//! 【推導】 from them): phase margin PM = 180° + ∠L(jω_gc) wrapped to
//! (−180°, 180°]; delay margin = PM / ω_gc (the extra delay that turns the
//! phase by PM at ω_gc); at a phase crossover the loop gain can be scaled by
//! g = 1/|L(jω_pc)| before a closed-loop pole reaches the imaginary axis at
//! jω_pc (g > 1: increase, g < 1: decrease). Nyquist: N = clockwise
//! encirclements of −1 by L along the D contour (up the imaginary axis,
//! indented to the right around imaginary-axis poles, closed through the
//! right half plane), Z = N + P with P the open-loop right-half-plane poles.
//!
//! Exactness:
//! - The delay is the exact e^(−jωT): magnitude 1, phase −ωT. No rational
//!   (Padé) approximation is used anywhere.
//! - The phase is unwrapped exactly as a sum of continuous factor angles
//!   (one atan2 per zero and pole), so it does not depend on the grid.
//! - Crossings are bracketed on a frequency grid and then refined by bisection
//!   to the last bit; the grid (range and spacing) is an input with defaults,
//!   and adds points around lightly damped roots. C111_margins shows the
//!   results do not change when the grid is made finer or wider.
//! - No crossing found → `Margin::NoCrossing`, never infinity.

use nalgebra::{Complex, DMatrix};

use crate::check::InputError;
use crate::math;

type C = Complex<f64>;

fn finite(name: &'static str, xs: &[f64]) -> Result<(), InputError> {
    if xs.iter().fold(true, |a, x| a & x.is_finite()) { Ok(()) } else { Err(InputError::NotFinite(name)) }
}

/// A margin that may not exist.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Margin {
    /// No crossing of the kind asked for in the searched range.
    NoCrossing,
    /// The value (degrees for phase margins, a gain factor for gain margins).
    Value(f64),
}

/// A gain crossover: |L(jω)| = 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GainCrossover {
    /// Frequency [rad/s].
    pub omega: f64,
    /// Phase margin [deg] in (−180, 180].
    pub phase_margin_deg: f64,
    /// Delay margin PM/ω [s]; `None` when PM ≤ 0 (no extra delay is tolerated).
    pub delay_margin: Option<f64>,
}

/// A phase crossover: ∠L(jω) = −180° (mod 360°).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseCrossover {
    /// Frequency [rad/s] (0 for a negative real DC gain).
    pub omega: f64,
    /// Gain factor 1/|L(jω)| that puts the closed-loop pole on the axis.
    pub gain_factor: f64,
}

/// Every crossing found and the frequency grid used.
#[derive(Clone, Debug, PartialEq)]
pub struct Margins {
    pub gain_crossovers: Vec<GainCrossover>,
    pub phase_crossovers: Vec<PhaseCrossover>,
    /// Lowest and highest grid frequency searched [rad/s].
    pub range: (f64, f64),
    /// Number of grid points.
    pub grid_points: usize,
}

impl Margins {
    /// Smallest gain factor above 1 (how far the gain can rise), or `NoCrossing`.
    pub fn upper_gain_margin(&self) -> Margin {
        let g = self.phase_crossovers.iter().map(|p| p.gain_factor).filter(|&g| g > 1.0).fold(f64::NAN, f64::min);
        if g.is_nan() { Margin::NoCrossing } else { Margin::Value(g) }
    }

    /// Largest gain factor below 1 (how far the gain can fall), or `NoCrossing`.
    pub fn lower_gain_margin(&self) -> Margin {
        let g = self.phase_crossovers.iter().map(|p| p.gain_factor).filter(|&g| g < 1.0).fold(f64::NAN, f64::max);
        if g.is_nan() { Margin::NoCrossing } else { Margin::Value(g) }
    }

    /// Smallest phase margin over the gain crossovers [deg], or `NoCrossing`.
    pub fn phase_margin(&self) -> Margin {
        let p = self.gain_crossovers.iter().map(|c| c.phase_margin_deg).fold(f64::NAN, f64::min);
        if p.is_nan() { Margin::NoCrossing } else { Margin::Value(p) }
    }
}

/// Grid options. `None` fields take the defaults described on each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridOptions {
    /// Lowest frequency [rad/s]; default 1e-3 × the smallest of the non-zero
    /// root magnitudes, 1/T and 1.
    pub omega_min: Option<f64>,
    /// Highest frequency [rad/s]; default 1e3 × the largest of the root
    /// magnitudes, 1/T and 1.
    pub omega_max: Option<f64>,
    /// Log-spaced points per decade (default 200).
    pub points_per_decade: Option<usize>,
    /// Add points around lightly damped roots (default true).
    pub refine_resonances: bool,
}

impl Default for GridOptions {
    fn default() -> Self {
        Self { omega_min: None, omega_max: None, points_per_decade: None, refine_resonances: true }
    }
}

const DEFAULT_PPD: usize = 200;
/// Default range factor below the smallest and above the largest root magnitude.
const RANGE_FACTOR: f64 = 1.0e3;
/// A root counts as lightly damped when |Re r| < this × |r|.
const LIGHT_DAMPING: f64 = 0.1;
/// Half-width of the refined band around a lightly damped root, in |Re r|.
const BAND_HALF_WIDTH: f64 = 20.0;
/// Refined spacing, in |Re r|.
const BAND_STEP: f64 = 0.25;
/// Bisection steps (2^-200 of any bracket is below one ulp).
const BISECTIONS: usize = 200;
/// Indentation radius around imaginary-axis poles, relative to 1 + |ω_k|.
const INDENT: f64 = 1.0e-6;
/// Beyond this |L| bound the large arc and the far axis cannot encircle −1.
const FAR_BOUND: f64 = 0.5;

/// Loop transfer function in zero-pole-gain form with a pure delay.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopTf {
    pub gain: f64,
    pub zeros: Vec<C>,
    pub poles: Vec<C>,
    /// Pure delay T [s] (≥ 0).
    pub delay: f64,
}

impl LoopTf {
    /// Checked zero-pole-gain form. Complex roots must come in conjugate pairs
    /// (real coefficients); gain ≠ 0; delay ≥ 0.
    pub fn try_new(gain: f64, zeros: Vec<C>, poles: Vec<C>, delay: f64) -> Result<Self, InputError> {
        finite("gain, delay", &[gain, delay])?;
        for r in zeros.iter().chain(poles.iter()) {
            finite("root", &[r.re, r.im])?;
        }
        if gain == 0.0 {
            return Err(InputError::OutOfDomain("gain = 0"));
        }
        if !(delay >= 0.0) {
            return Err(InputError::OutOfDomain("delay < 0"));
        }
        for set in [&zeros, &poles] {
            let mut im: Vec<f64> = set.iter().map(|r| r.im).collect();
            let mut neg: Vec<f64> = set.iter().map(|r| -r.im).collect();
            im.sort_by(f64::total_cmp);
            neg.sort_by(f64::total_cmp);
            if im != neg {
                return Err(InputError::OutOfDomain("roots not in conjugate pairs"));
            }
        }
        Ok(Self { gain, zeros, poles, delay })
    }

    /// From polynomial coefficients in descending powers; roots from the
    /// eigenvalues of the companion matrix (nalgebra Schur).
    pub fn try_from_polynomials(num: &[f64], den: &[f64], delay: f64) -> Result<Self, InputError> {
        finite("num", num)?;
        finite("den", den)?;
        let trim = |p: &[f64]| -> Vec<f64> { p.iter().copied().skip_while(|&c| c == 0.0).collect() };
        let (n, d) = (trim(num), trim(den));
        if n.is_empty() || d.is_empty() {
            return Err(InputError::OutOfDomain("zero polynomial"));
        }
        let roots = |p: &[f64]| -> Result<Vec<C>, InputError> {
            let k = p.len() - 1;
            if k == 0 {
                return Ok(vec![]);
            }
            let mut m = DMatrix::<f64>::zeros(k, k);
            for j in 0..k {
                m[(0, j)] = -p[j + 1] / p[0];
            }
            for i in 1..k {
                m[(i, i - 1)] = 1.0;
            }
            let ev: Vec<C> = m.complex_eigenvalues().iter().copied().collect();
            for r in &ev {
                finite("polynomial roots", &[r.re, r.im]).map_err(|_| InputError::NonFiniteResult("polynomial roots"))?;
            }
            Ok(pair_conjugates(ev))
        };
        Self::try_new(n[0] / d[0], roots(&n)?, roots(&d)?, delay)
    }

    /// L(jω).
    pub fn eval(&self, omega: f64) -> C {
        let s = C::new(0.0, omega);
        let mut v = C::new(self.gain, 0.0);
        for z in &self.zeros {
            v *= s - z;
        }
        for p in &self.poles {
            v /= s - p;
        }
        v * C::new(math::cos(omega * self.delay), -math::sin(omega * self.delay))
    }

    /// ln|L(jω)|, summed factor by factor (no overflow).
    fn ln_mag(&self, omega: f64) -> f64 {
        let s = C::new(0.0, omega);
        let mut v = math::ln(self.gain.abs());
        for z in &self.zeros {
            v += math::ln(cabs(s - z));
        }
        for p in &self.poles {
            v -= math::ln(cabs(s - p));
        }
        v
    }

    /// Unwrapped phase [rad] for ω > 0: continuous factor angles plus −ωT.
    pub fn phase(&self, omega: f64) -> f64 {
        let mut v = if self.gain < 0.0 { core::f64::consts::PI } else { 0.0 };
        for z in &self.zeros {
            v += factor_angle(omega, z);
        }
        for p in &self.poles {
            v -= factor_angle(omega, p);
        }
        v - omega * self.delay
    }

    fn roots_on_axis(&self) -> Vec<f64> {
        self.poles.iter().chain(self.zeros.iter()).filter(|r| r.re == 0.0 && r.im >= 0.0).map(|r| r.im).collect()
    }

    /// Default or given grid.
    fn grid(&self, opt: &GridOptions) -> Result<Vec<f64>, InputError> {
        let mags: Vec<f64> = self.zeros.iter().chain(self.poles.iter()).map(cabs_ref).filter(|&m| m > 0.0).collect();
        let mut lo_ref = mags.iter().copied().fold(1.0, f64::min);
        let mut hi_ref = mags.iter().copied().fold(1.0, f64::max);
        if self.delay > 0.0 {
            lo_ref = lo_ref.min(1.0 / self.delay);
            hi_ref = hi_ref.max(1.0 / self.delay);
        }
        let lo = opt.omega_min.unwrap_or(lo_ref / RANGE_FACTOR);
        let hi = opt.omega_max.unwrap_or(hi_ref * RANGE_FACTOR);
        let ppd = opt.points_per_decade.unwrap_or(DEFAULT_PPD);
        finite("grid", &[lo, hi])?;
        if !(lo > 0.0) || !(hi > lo) || ppd == 0 {
            return Err(InputError::OutOfDomain("grid: need 0 < ω_min < ω_max and points per decade > 0"));
        }
        let decades = math::log10(hi / lo);
        let n = (decades * ppd as f64).ceil() as usize + 1;
        let mut w: Vec<f64> = (0..n).map(|i| lo * math::pow(hi / lo, i as f64 / (n - 1) as f64)).collect();
        if opt.refine_resonances {
            for r in self.zeros.iter().chain(self.poles.iter()) {
                let (a, m) = (r.re.abs(), r.im.abs());
                if a > 0.0 && m > 0.0 && a < LIGHT_DAMPING * cabs(*r) {
                    let k = (2.0 * BAND_HALF_WIDTH / BAND_STEP) as usize;
                    for i in 0..=k {
                        let x = m - BAND_HALF_WIDTH * a + i as f64 * BAND_STEP * a;
                        if x > lo && x < hi {
                            w.push(x);
                        }
                    }
                }
            }
        }
        // Grid points never sit on an imaginary-axis root.
        let axis = self.roots_on_axis();
        w.retain(|x| !axis.contains(x));
        w.sort_by(f64::total_cmp);
        w.dedup();
        Ok(w)
    }

    /// True when an imaginary-axis root lies strictly between a and b (the
    /// phase jumps there, so no crossing is bracketed across it).
    fn axis_root_between(&self, a: f64, b: f64) -> bool {
        self.roots_on_axis().iter().any(|&w| w > a && w < b)
    }

    /// All gain and phase crossovers on the grid (refined by bisection).
    pub fn try_margins(&self, opt: &GridOptions) -> Result<Margins, InputError> {
        let w = self.grid(opt)?;
        let mut gains = vec![];
        let mut phases = vec![];
        let pi = core::f64::consts::PI;
        let two_pi = 2.0 * pi;
        // Index of the −180° − 360°k band a phase value is in.
        let band = |ph: f64| math_floor((ph + pi) / two_pi);
        // DC: negative real finite gain is a phase crossover at ω = 0.
        if !self.poles.iter().any(|p| p.re == 0.0 && p.im == 0.0) {
            let l0 = self.eval(0.0);
            if l0.re < 0.0 && l0.im == 0.0 {
                phases.push(PhaseCrossover { omega: 0.0, gain_factor: 1.0 / l0.re.abs() });
            }
        }
        for pair in w.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if self.axis_root_between(a, b) {
                continue;
            }
            let (ga, gb) = (self.ln_mag(a), self.ln_mag(b));
            if (ga > 0.0) != (gb > 0.0) || gb == 0.0 {
                let wc = bisect(a, b, |x| self.ln_mag(x));
                let ph = self.phase(wc);
                let pm = wrap_deg(180.0 + ph.to_degrees());
                let delay_margin = if pm > 0.0 { Some(pm.to_radians() / wc) } else { None };
                gains.push(GainCrossover { omega: wc, phase_margin_deg: pm, delay_margin });
            }
            let (pa, pb) = (self.phase(a), self.phase(b));
            let (ka, kb) = (band(pa), band(pb));
            if ka != kb {
                // One or more −180° − 360°k levels between a and b.
                let (k0, k1) = if ka < kb { (ka + 1.0, kb) } else { (kb + 1.0, ka) };
                let mut k = k0;
                while k <= k1 {
                    let level = -pi + two_pi * k;
                    let wc = bisect(a, b, |x| self.phase(x) - level);
                    phases.push(PhaseCrossover { omega: wc, gain_factor: math::exp(-self.ln_mag(wc)) });
                    k += 1.0;
                }
            }
        }
        gains.sort_by(|x, y| x.omega.total_cmp(&y.omega));
        phases.sort_by(|x, y| x.omega.total_cmp(&y.omega));
        for g in &gains {
            finite("gain crossover", &[g.omega, g.phase_margin_deg]).map_err(|_| InputError::NonFiniteResult("gain crossover"))?;
        }
        for p in &phases {
            finite("phase crossover", &[p.omega, p.gain_factor]).map_err(|_| InputError::NonFiniteResult("phase crossover"))?;
        }
        Ok(Margins { gain_crossovers: gains, phase_crossovers: phases, range: (w[0], w[w.len() - 1]), grid_points: w.len() })
    }

    /// Open-loop right-half-plane poles P.
    pub fn rhp_poles(&self) -> usize {
        self.poles.iter().filter(|p| p.re > 0.0).count()
    }

    /// Nyquist count along the D contour (see the module comment). Needs a
    /// strictly proper rational part (more poles than zeros) so that |L| → 0
    /// on the large arc. Errors when −1 lies on the contour (a closed-loop
    /// pole on the imaginary axis), so marginal cases are not counted.
    pub fn try_nyquist(&self) -> Result<Nyquist, InputError> {
        if self.poles.len() <= self.zeros.len() {
            return Err(InputError::OutOfDomain("Nyquist: rational part must be strictly proper"));
        }
        // Far frequency: |L| ≤ |K| Π(ω + |z|) / Π(ω − |p|) < FAR_BOUND for all larger ω.
        let rmax = self.zeros.iter().chain(self.poles.iter()).map(cabs_ref).fold(0.0, f64::max);
        let bound = |w: f64| {
            let mut v = self.gain.abs();
            for z in &self.zeros {
                v *= w + cabs(*z);
            }
            for _ in &self.poles {
                v /= w - rmax;
            }
            v
        };
        let mut wf = 2.0 * rmax + 1.0;
        while !(bound(wf) < FAR_BOUND) {
            wf *= 2.0;
            if !wf.is_finite() {
                return Err(InputError::NonFiniteResult("Nyquist: far frequency"));
            }
        }
        // The axis path, from −j·wf up to +j·wf: the margin grid mirrored to
        // negative frequencies (it already holds points around lightly damped
        // roots), with right indentations around imaginary-axis poles; each
        // piece is then subdivided adaptively.
        let mut axis_poles: Vec<f64> = self.poles.iter().filter(|p| p.re == 0.0).map(|p| p.im).collect();
        axis_poles.sort_by(f64::total_cmp);
        axis_poles.dedup();
        let f = |s: C| -> C {
            let mut v = C::new(self.gain, 0.0);
            for z in &self.zeros {
                v *= s - z;
            }
            for p in &self.poles {
                v /= s - p;
            }
            // e^(−sT) written out with crate::math (libm): e^(−T·Re s)(cos − j sin)(T·Im s).
            let (m, th) = (math::exp(-self.delay * s.re), self.delay * s.im);
            C::new(1.0, 0.0) + v * C::new(m * math::cos(th), -m * math::sin(th))
        };
        let grid = self.grid(&GridOptions { omega_max: Some(wf.max(2.0)), ..GridOptions::default() })?;
        let mut w: Vec<f64> = grid.iter().filter(|&&x| x < wf).flat_map(|&x| [x, -x]).collect();
        w.push(wf);
        w.push(-wf);
        w.push(0.0);
        w.retain(|x| !axis_poles.contains(x));
        w.sort_by(f64::total_cmp);
        w.dedup();
        let mut total = 0.0;
        for pair in w.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let inside: Vec<f64> = axis_poles.iter().copied().filter(|&p| p > a && p < b).collect();
            let mut from = a;
            for wp in inside {
                let eps = (INDENT * (1.0 + wp.abs())).min(0.5 * (wp - from)).min(0.5 * (b - wp));
                let (x0, x1) = (from, wp - eps);
                total += arg_change(&f, &|u: f64| C::new(0.0, x0 + (x1 - x0) * u))?;
                total += arg_change(&f, &|u: f64| {
                    let th = -core::f64::consts::FRAC_PI_2 + core::f64::consts::PI * u;
                    C::new(eps * math::cos(th), wp + eps * math::sin(th))
                })?;
                from = wp + eps;
            }
            let x0 = from;
            total += arg_change(&f, &|u: f64| C::new(0.0, x0 + (b - x0) * u))?;
        }
        // Large arc: |L| < FAR_BOUND there, so 1 + L stays in the disc
        // |w − 1| < 1/2 and the angle change is the principal difference.
        let (a, b) = (f(C::new(0.0, wf)), f(C::new(0.0, -wf)));
        total += carg(b / a);
        let n = -total / (2.0 * core::f64::consts::PI);
        let nr = math_round(n);
        if (n - nr).abs() > 0.25 {
            return Err(InputError::NonFiniteResult("Nyquist: winding not an integer"));
        }
        let cw = nr as i64;
        let p = self.rhp_poles() as i64;
        Ok(Nyquist { open_loop_rhp_poles: p, clockwise_encirclements: cw, closed_loop_rhp_poles: cw + p })
    }
}

/// Nyquist count: Z = N + P.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Nyquist {
    pub open_loop_rhp_poles: i64,
    pub clockwise_encirclements: i64,
    pub closed_loop_rhp_poles: i64,
}

/// Change of arg f(s(u)) for u from 0 to 1, by adaptive subdivision: a step
/// is accepted only when the chord |Δf| is under half the smaller |f| of its
/// ends, so the angle cannot wrap between samples (|Δarg| < π/6 per step).
fn arg_change(f: &dyn Fn(C) -> C, s: &dyn Fn(f64) -> C) -> Result<f64, InputError> {
    let mut total = 0.0;
    let mut stack = vec![(0.0_f64, 1.0_f64, f(s(0.0)), f(s(1.0)))];
    let mut steps = 0usize;
    while let Some((u0, u1, f0, f1)) = stack.pop() {
        steps += 1;
        if steps > MAX_STEPS {
            return Err(InputError::NonFiniteResult("Nyquist: −1 on or too close to the contour"));
        }
        let m = cabs(f0).min(cabs(f1));
        if !(m > 0.0) || !f0.re.is_finite() || !f1.re.is_finite() {
            return Err(InputError::NonFiniteResult("Nyquist: −1 on the contour"));
        }
        if cabs(f1 - f0) < 0.5 * m {
            total += carg(f1 / f0);
        } else {
            let um = 0.5 * (u0 + u1);
            if !(um > u0 && um < u1) {
                return Err(InputError::NonFiniteResult("Nyquist: −1 on the contour"));
            }
            let fm = f(s(um));
            // Push the second half first so the first half is taken next.
            stack.push((um, u1, fm, f1));
            stack.push((u0, um, f0, fm));
        }
    }
    Ok(total)
}

/// Subdivisions allowed per contour piece before giving up.
const MAX_STEPS: usize = 50_000_000;

/// Continuous angle of (jω − r) for ω > 0 (left-half-plane roots: atan2 on a
/// positive real part; right-half-plane roots: π − atan2(ω − b, a), which
/// has no 2π jump; axis roots: ±π/2 with a jump at ω = b).
fn factor_angle(omega: f64, r: &C) -> f64 {
    let (a, b) = (r.re, r.im);
    if a < 0.0 {
        math::atan2(omega - b, -a)
    } else if a > 0.0 {
        core::f64::consts::PI - math::atan2(omega - b, a)
    } else if omega > b {
        core::f64::consts::FRAC_PI_2
    } else if omega < b {
        -core::f64::consts::FRAC_PI_2
    } else {
        0.0
    }
}

/// |z| as √(re² + im²) (no std hypot; spec §11.4 determinism).
fn cabs(z: C) -> f64 {
    (z.re * z.re + z.im * z.im).sqrt()
}

fn cabs_ref(z: &C) -> f64 {
    cabs(*z)
}

/// arg z with crate::math::atan2 (libm).
fn carg(z: C) -> f64 {
    math::atan2(z.im, z.re)
}

/// Root of g in [a, b] (g(a), g(b) of opposite sign or one of them 0).
fn bisect<F: Fn(f64) -> f64>(mut a: f64, mut b: f64, g: F) -> f64 {
    let ga = g(a);
    if ga == 0.0 {
        return a;
    }
    if g(b) == 0.0 {
        return b;
    }
    for _ in 0..BISECTIONS {
        let m = 0.5 * (a + b);
        if !(m > a && m < b) {
            break;
        }
        let gm = g(m);
        if (gm > 0.0) == (ga > 0.0) {
            a = m;
        } else {
            b = m;
        }
    }
    0.5 * (a + b)
}

fn wrap_deg(x: f64) -> f64 {
    let mut y = x - 360.0 * math_floor((x + 180.0) / 360.0);
    if y <= -180.0 {
        y += 360.0;
    }
    y
}

fn math_floor(x: f64) -> f64 {
    libm::floor(x)
}

fn math_round(x: f64) -> f64 {
    libm::round(x)
}

/// Roots from the eigen solver: |Im| ≤ CONJ_TOL × |r| counts as real; each
/// root with Im > 0 is paired with the nearest root with Im < 0 and the pair
/// is made exactly conjugate (the solver returns the halves with rounding
/// differences).
fn pair_conjugates(v: Vec<C>) -> Vec<C> {
    let mut out = vec![];
    let mut neg: Vec<C> = vec![];
    let mut pos: Vec<C> = vec![];
    for r in v {
        if r.im.abs() <= CONJ_TOL * cabs(r) {
            out.push(C::new(r.re, 0.0));
        } else if r.im > 0.0 {
            pos.push(r);
        } else {
            neg.push(r);
        }
    }
    for p in pos {
        let (k, _) = neg.iter().enumerate().map(|(k, q)| (k, cabs(*q - p.conj()))).fold((usize::MAX, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a });
        if k == usize::MAX {
            out.push(C::new(p.re, 0.0));
            continue;
        }
        let q = neg.remove(k);
        let (re, im) = (0.5 * (p.re + q.re), 0.5 * (p.im - q.im));
        out.push(C::new(re, -im));
        out.push(C::new(re, im));
    }
    for q in neg {
        out.push(C::new(q.re, 0.0));
    }
    out
}

/// Relative imaginary part below which an eigenvalue is taken as real.
const CONJ_TOL: f64 = 1.0e-12;
