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
//! Definitions (textbook frequency-response definitions; the lag, lead and
//! delay margins are 【推導】 from them): phase margin PM = 180° + ∠L(jω_gc)
//! wrapped to (−180°, 180°]. Each gain crossover has two sides (review
//! D-116-1 item 4): the phase lag that can still be added before ∠L reaches
//! −180° (mod 360°), PM if PM ≥ 0 and 360° + PM otherwise, and the phase lead
//! that can still be added, 360° minus that (0 when PM = 0). The delay
//! margin is that lag over ω_gc, (360° + PM)/ω_gc when PM < 0: an extra
//! delay ΔT adds the lag ω_gc ΔT. It is a margin only when the loop is
//! stable as it is (Z = 0); otherwise it is only the delay at which this
//! crossover reaches −180°. At a phase crossover the loop gain can be scaled
//! by g = 1/|L(jω_pc)| before a closed-loop pole reaches the imaginary axis
//! at jω_pc (g > 1: increase, g < 1: decrease); a factor of exactly 1 (−1 on
//! the plot) is listed in neither the upper nor the lower gain margin. Nyquist: N = clockwise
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
    /// Phase margin [deg] in (−180, 180] (signed; see the two sides below).
    pub phase_margin_deg: f64,
    /// Phase lag that can still be added before −180° [deg], in [0, 360).
    pub phase_lag_margin_deg: f64,
    /// Phase lead that can still be added before −180° [deg], in [0, 360).
    pub phase_lead_margin_deg: f64,
    /// Extra delay [s] that brings this crossover to −180°: lag / ω.
    pub delay_margin: f64,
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

    /// Smallest phase lag that can still be added, over the gain crossovers
    /// [deg], or `NoCrossing`.
    pub fn phase_lag_margin(&self) -> Margin {
        min_or_none(self.gain_crossovers.iter().map(|c| c.phase_lag_margin_deg))
    }

    /// Smallest phase lead that can still be added, over the gain crossovers
    /// [deg], or `NoCrossing`.
    pub fn phase_lead_margin(&self) -> Margin {
        min_or_none(self.gain_crossovers.iter().map(|c| c.phase_lead_margin_deg))
    }

    /// Smallest delay margin over the gain crossovers [s], or `NoCrossing`.
    /// A margin only when the loop as it is has Z = 0 (`try_nyquist`).
    pub fn delay_margin(&self) -> Margin {
        min_or_none(self.gain_crossovers.iter().map(|c| c.delay_margin))
    }
}

fn min_or_none(xs: impl Iterator<Item = f64>) -> Margin {
    let v = xs.fold(f64::NAN, f64::min);
    if v.is_nan() { Margin::NoCrossing } else { Margin::Value(v) }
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
        let l = Self { gain, zeros, poles, delay };
        l.check()?;
        Ok(l)
    }

    /// The rules of [`Self::try_new`]; the fields are public, so what uses them
    /// checks again (a root that is not a number would look like no crossing).
    fn check(&self) -> Result<(), InputError> {
        let Self { gain, zeros, poles, delay } = self;
        finite("gain, delay", &[*gain, *delay])?;
        for r in zeros.iter().chain(poles.iter()) {
            finite("root", &[r.re, r.im])?;
        }
        if *gain == 0.0 {
            return Err(InputError::OutOfDomain("gain = 0"));
        }
        if !(*delay >= 0.0) {
            return Err(InputError::OutOfDomain("delay < 0"));
        }
        for set in [zeros, poles] {
            let mut im: Vec<f64> = set.iter().map(|r| r.im).collect();
            let mut neg: Vec<f64> = set.iter().map(|r| -r.im).collect();
            im.sort_by(f64::total_cmp);
            neg.sort_by(f64::total_cmp);
            if im != neg {
                return Err(InputError::OutOfDomain("roots not in conjugate pairs"));
            }
        }
        Ok(())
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
        // Trailing zero coefficients are exact roots at s = 0 (review D-116-1
        // item 3): take them out before the eigen solver, which would return
        // them as small non-zero values.
        let at_zero = |p: &[f64]| p.iter().rev().take_while(|&&c| c == 0.0).count();
        let (kn, kd) = (at_zero(&n), at_zero(&d));
        let (n, d) = (n[..n.len() - kn].to_vec(), d[..d.len() - kd].to_vec());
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
        let mut zs = roots(&n)?;
        let mut ps = roots(&d)?;
        zs.extend(core::iter::repeat(C::new(0.0, 0.0)).take(kn));
        ps.extend(core::iter::repeat(C::new(0.0, 0.0)).take(kd));
        Self::try_new(n[0] / d[0], zs, ps, delay)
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
    fn phase(&self, omega: f64) -> f64 {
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

    /// Grid points plus, next to each imaginary-axis root inside the range,
    /// points that halve the distance to it from each side until the next
    /// one would be the root itself (review D-116-1 item 2: a crossing next
    /// to an axis pole is searched for, not skipped).
    fn samples(&self, opt: &GridOptions) -> Result<(Vec<f64>, (f64, f64)), InputError> {
        let w = self.grid(opt)?;
        let (lo, hi) = (w[0], w[w.len() - 1]);
        let mut axis = self.roots_on_axis();
        axis.retain(|&x| x > lo && x < hi);
        axis.sort_by(f64::total_cmp);
        axis.dedup();
        let mut pts = w.clone();
        for (k, &wr) in axis.iter().enumerate() {
            // Nearest grid point or midpoint to the next axis root, each side.
            let mut left = w.iter().copied().filter(|&x| x < wr).fold(lo, f64::max);
            let mut right = w.iter().copied().filter(|&x| x > wr).fold(hi, f64::min);
            if k > 0 {
                left = left.max(0.5 * (axis[k - 1] + wr));
            }
            if k + 1 < axis.len() {
                right = right.min(0.5 * (wr + axis[k + 1]));
            }
            pts.push(left);
            pts.push(right);
            let (mut dl, mut dr) = (wr - left, right - wr);
            loop {
                dl *= 0.5;
                let x = wr - dl;
                if !(x < wr) {
                    break;
                }
                pts.push(x);
            }
            loop {
                dr *= 0.5;
                let x = wr + dr;
                if !(x > wr) {
                    break;
                }
                pts.push(x);
            }
        }
        pts.retain(|x| !axis.contains(x));
        pts.sort_by(f64::total_cmp);
        pts.dedup();
        Ok((pts, (lo, hi)))
    }

    /// True when an imaginary-axis root lies strictly between a and b (the
    /// phase jumps there, so no crossing is bracketed across it).
    fn axis_root_between(&self, a: f64, b: f64) -> bool {
        self.roots_on_axis().iter().any(|&w| w > a && w < b)
    }

    /// All gain and phase crossovers on the grid (refined by bisection).
    /// A crossing that falls exactly on a grid point is listed once.
    pub fn try_margins(&self, opt: &GridOptions) -> Result<Margins, InputError> {
        self.check()?;
        let (w, range) = self.samples(opt)?;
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
        let mut push_gain = |wc: f64| {
            let pm = wrap_deg(180.0 + self.phase(wc).to_degrees());
            let lag = if pm >= 0.0 { pm } else { pm + 360.0 };
            let lead = if lag == 0.0 { 0.0 } else { 360.0 - lag };
            gains.push(GainCrossover { omega: wc, phase_margin_deg: pm, phase_lag_margin_deg: lag, phase_lead_margin_deg: lead, delay_margin: lag.to_radians() / wc });
        };
        if self.ln_mag(w[0]) == 0.0 {
            push_gain(w[0]);
        }
        for pair in w.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if self.axis_root_between(a, b) {
                // Only the last gap next to an axis root, below one ulp of it:
                // the side samples must already show the limit there.
                let pole = self.poles.iter().any(|p| p.re == 0.0 && p.im > a && p.im < b);
                let zero = self.zeros.iter().any(|z| z.re == 0.0 && z.im > a && z.im < b);
                for x in [a, b] {
                    let lm = self.ln_mag(x);
                    if (pole && !zero && !(lm > 0.0)) || (zero && !pole && !(lm < 0.0)) {
                        return Err(InputError::NonFiniteResult("gain crossover closer to an imaginary-axis root than one ulp"));
                    }
                }
                continue;
            }
            let (ga, gb) = (self.ln_mag(a), self.ln_mag(b));
            if gb == 0.0 || (ga != 0.0 && (ga > 0.0) != (gb > 0.0)) {
                let wc = bisect(a, b, |x| self.ln_mag(x));
                push_gain(wc);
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
            finite("gain crossover", &[g.omega, g.phase_margin_deg, g.delay_margin]).map_err(|_| InputError::NonFiniteResult("gain crossover"))?;
        }
        for p in &phases {
            finite("phase crossover", &[p.omega, p.gain_factor]).map_err(|_| InputError::NonFiniteResult("phase crossover"))?;
        }
        Ok(Margins { gain_crossovers: gains, phase_crossovers: phases, range, grid_points: w.len() })
    }

    /// Open-loop right-half-plane poles P.
    pub fn rhp_poles(&self) -> usize {
        self.poles.iter().filter(|p| p.re > 0.0).count()
    }

    /// Nyquist count along the D contour (see the module comment). Needs a
    /// strictly proper rational part (more poles than zeros) so that |L| → 0
    /// on the large arc. Errors when −1 lies on or too close to the contour (a
    /// closed-loop pole on the imaginary axis), so marginal cases are not
    /// counted, and when the count comes out negative.
    ///
    /// How the angle is counted (review D-116-1 item 1): the contour is cut
    /// into pieces (axis segments and the half circles around axis poles),
    /// and a piece is accepted only when bounds that hold on the whole piece,
    /// not only at its ends, show that L stays in a set that cannot wind
    /// around −1. Factor by factor, |s − r| is bounded from below and above
    /// and the angle of (s − r) is bounded by the angle the piece subtends
    /// from r (exactly θ₁ − θ₀ for a pole at the centre of a half circle, so a
    /// double pole there counts twice); the delay adds T·Δω on the axis and
    /// at most T·ε·Δθ on a half circle. Then L lies in an annular sector A
    /// around arg L(start) of half-width Δ (the sum of those angles). The
    /// piece is accepted when |L| < 1 on all of it, or when Δ < π/4 and −1 is
    /// outside the convex hull of A; in both cases 1 + L stays in a convex set
    /// without 0, so its angle change is the principal difference of the
    /// ends. Otherwise the piece is halved.
    ///
    /// Until C111's reviewer accepts this version, C111 must not use the
    /// result or pick gains with it (review D-116-1).
    pub fn try_nyquist(&self) -> Result<Nyquist, InputError> {
        self.check()?;
        if self.poles.len() <= self.zeros.len() {
            return Err(InputError::OutOfDomain("Nyquist: rational part must be strictly proper"));
        }
        // Far frequency: |L| ≤ |K| Π(|s| + |z|) / Π(|s| − |p|) < FAR_BOUND for
        // every s with |s| = wf (the delay has |e^(−sT)| ≤ 1 for Re s ≥ 0).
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
        let mut axis_poles: Vec<f64> = self.poles.iter().filter(|p| p.re == 0.0).map(|p| p.im).collect();
        axis_poles.sort_by(f64::total_cmp);
        axis_poles.dedup();
        // Pieces from −j·wf up to +j·wf, indented to the right of each axis
        // pole by ε: 1e-6 (1 + |ω|), and at most half the distance to any
        // other root (so only the roots at the centre are inside the circle).
        let mut pieces = vec![];
        let mut from = -wf;
        for &wp in &axis_poles {
            let centre = C::new(0.0, wp);
            let near = self.zeros.iter().chain(self.poles.iter()).filter(|r| **r != centre).map(|r| cabs(*r - centre)).fold(f64::INFINITY, f64::min);
            let eps = (INDENT * (1.0 + wp.abs())).min(0.5 * near);
            if !(eps > 0.0) || !(wp - eps > from) {
                return Err(InputError::NonFiniteResult("Nyquist: imaginary-axis roots too close together"));
            }
            pieces.push(Piece::Axis(from, wp - eps));
            pieces.push(Piece::Arc { c: wp, eps, t0: -core::f64::consts::FRAC_PI_2, t1: core::f64::consts::FRAC_PI_2 });
            from = wp + eps;
        }
        pieces.push(Piece::Axis(from, wf));
        let mut total = 0.0;
        let mut steps = 0usize;
        for piece in pieces {
            let mut stack = vec![piece];
            while let Some(q) = stack.pop() {
                steps += 1;
                if steps > MAX_STEPS {
                    return Err(InputError::NonFiniteResult("Nyquist: −1 on or too close to the contour"));
                }
                let (s0, s1) = (q.point(0.0), q.point(1.0));
                let (l0, l1) = (self.at(s0), self.at(s1));
                if !(l0.re.is_finite() && l0.im.is_finite() && l1.re.is_finite() && l1.im.is_finite()) {
                    return Err(InputError::NonFiniteResult("Nyquist: L not finite on the contour"));
                }
                if self.piece_is_safe(&q, l0)? {
                    let (w0, w1) = (C::new(1.0, 0.0) + l0, C::new(1.0, 0.0) + l1);
                    total += carg(w1 / w0);
                } else {
                    let (h0, h1) = q.halves().ok_or(InputError::NonFiniteResult("Nyquist: −1 on or too close to the contour"))?;
                    stack.push(h1);
                    stack.push(h0);
                }
            }
        }
        // Large arc from +j·wf to −j·wf through the right half plane: |L| <
        // FAR_BOUND there, so 1 + L stays in the disc |w − 1| < 1/2.
        let (a, b) = (C::new(1.0, 0.0) + self.at(C::new(0.0, wf)), C::new(1.0, 0.0) + self.at(C::new(0.0, -wf)));
        total += carg(b / a);
        let n = -total / (2.0 * core::f64::consts::PI);
        let nr = math_round(n);
        if (n - nr).abs() > 0.25 {
            return Err(InputError::NonFiniteResult("Nyquist: winding not an integer"));
        }
        let cw = nr as i64;
        let p = self.rhp_poles() as i64;
        if cw + p < 0 {
            return Err(InputError::NonFiniteResult("Nyquist: negative count of closed-loop right-half-plane poles"));
        }
        Ok(Nyquist { open_loop_rhp_poles: p, clockwise_encirclements: cw, closed_loop_rhp_poles: cw + p })
    }

    /// L(s) for any s (the delay as e^(−T·Re s)(cos − j sin)(T·Im s), libm).
    fn at(&self, s: C) -> C {
        let mut v = C::new(self.gain, 0.0);
        for z in &self.zeros {
            v *= s - z;
        }
        for p in &self.poles {
            v /= s - p;
        }
        let (m, th) = (math::exp(-self.delay * s.re), self.delay * s.im);
        v * C::new(m * math::cos(th), -m * math::sin(th))
    }

    /// True when the bounds on the whole piece show L cannot wind around −1
    /// there (see `try_nyquist`).
    fn piece_is_safe(&self, q: &Piece, l0: C) -> Result<bool, InputError> {
        let (mut ln_lo, mut ln_hi) = (math::ln(self.gain.abs()), math::ln(self.gain.abs()));
        let mut half = 0.0;
        for (r, is_zero) in self.zeros.iter().map(|r| (r, true)).chain(self.poles.iter().map(|r| (r, false))) {
            let (dmin, dmax, ang) = q.factor_bounds(r)?;
            let (lo, hi) = (math::ln(dmin), math::ln(dmax));
            if is_zero {
                ln_lo += lo;
                ln_hi += hi;
            } else {
                ln_lo -= hi;
                ln_hi -= lo;
            }
            half += ang;
        }
        let (dl, da) = q.delay_bounds(self.delay);
        ln_lo -= dl;
        half += da;
        if ln_hi.is_nan() || ln_lo.is_nan() {
            return Err(InputError::NonFiniteResult("Nyquist: bounds not finite"));
        }
        let r_out = math::exp(ln_hi);
        if r_out < 1.0 {
            return Ok(true);
        }
        if !(half < core::f64::consts::FRAC_PI_4) {
            return Ok(false);
        }
        // −1 inside the hull of the annular sector: in the wedge, within the
        // outer radius, and beyond the chord of the inner arc.
        let dev = wrap_pi(core::f64::consts::PI - carg(l0)).abs();
        let r_in = math::exp(ln_lo);
        let inside = dev <= half && 1.0 <= r_out && r_in * math::cos(half) <= math::cos(dev);
        Ok(!inside)
    }
}

/// A piece of the D contour: up the imaginary axis from jω₀ to jω₁, or a half
/// circle jc + ε e^(jθ) from θ₀ to θ₁.
#[derive(Clone, Copy, Debug)]
enum Piece {
    Axis(f64, f64),
    Arc { c: f64, eps: f64, t0: f64, t1: f64 },
}

impl Piece {
    fn point(&self, u: f64) -> C {
        match *self {
            Piece::Axis(w0, w1) => C::new(0.0, w0 + (w1 - w0) * u),
            Piece::Arc { c, eps, t0, t1 } => {
                let th = t0 + (t1 - t0) * u;
                C::new(eps * math::cos(th), c + eps * math::sin(th))
            }
        }
    }

    /// The two halves, or `None` when the piece cannot be halved any more.
    fn halves(&self) -> Option<(Piece, Piece)> {
        match *self {
            Piece::Axis(w0, w1) => {
                let m = 0.5 * (w0 + w1);
                if m > w0 && m < w1 { Some((Piece::Axis(w0, m), Piece::Axis(m, w1))) } else { None }
            }
            Piece::Arc { c, eps, t0, t1 } => {
                let m = 0.5 * (t0 + t1);
                if m > t0 && m < t1 { Some((Piece::Arc { c, eps, t0, t1: m }, Piece::Arc { c, eps, t0: m, t1 })) } else { None }
            }
        }
    }

    /// Smallest and largest |s − r| on the piece, and the largest change of
    /// the angle of (s − r) along it.
    fn factor_bounds(&self, r: &C) -> Result<(f64, f64, f64), InputError> {
        match *self {
            Piece::Axis(w0, w1) => {
                let (e0, e1) = (C::new(0.0, w0) - r, C::new(0.0, w1) - r);
                let dmax = cabs(e0).max(cabs(e1));
                let dmin = if r.im >= w0 && r.im <= w1 { r.re.abs() } else { cabs(e0).min(cabs(e1)) };
                // The segment seen from r: |arg(e1/e0)| < π unless r is on it;
                // a root on the segment (an axis zero) gives the jump π.
                let ang = if dmin > 0.0 { carg(e1 / e0).abs() } else { core::f64::consts::PI };
                Ok((dmin, dmax, ang))
            }
            Piece::Arc { c, eps, t0, t1 } => {
                let centre = C::new(0.0, c);
                if *r == centre {
                    return Ok((eps, eps, (t1 - t0).abs()));
                }
                let d = cabs(*r - centre);
                if !(d > eps) {
                    return Err(InputError::NonFiniteResult("Nyquist: a root inside an indentation"));
                }
                // The whole circle subtends 2 asin(ε/d) from r.
                Ok((d - eps, d + eps, 2.0 * math::asin(eps / d)))
            }
        }
    }

    /// Bounds of the delay factor e^(−sT): how far ln|·| can fall below 0,
    /// and the largest change of its angle −T·Im s.
    fn delay_bounds(&self, t: f64) -> (f64, f64) {
        match *self {
            Piece::Axis(w0, w1) => (0.0, t * (w1 - w0).abs()),
            Piece::Arc { eps, t0, t1, .. } => (t * eps, t * eps * (t1 - t0).abs()),
        }
    }
}

/// Nyquist count: Z = N + P.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Nyquist {
    pub open_loop_rhp_poles: i64,
    pub clockwise_encirclements: i64,
    pub closed_loop_rhp_poles: i64,
}

/// Contour pieces allowed before giving up.
const MAX_STEPS: usize = 50_000_000;

/// x wrapped to (−π, π].
fn wrap_pi(x: f64) -> f64 {
    let two_pi = 2.0 * core::f64::consts::PI;
    let mut y = x - two_pi * math_floor((x + core::f64::consts::PI) / two_pi);
    if y <= -core::f64::consts::PI {
        y += two_pi;
    }
    y
}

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
