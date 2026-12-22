// Range of the Ship's nose curvature that the photo profile allows (rulings 44
// and 45, docs/findings/C50_nose_stagnation_heat.md section 2).
//
// Coordinates: x from the tip along the axis, r(x) the radius, θ the angle
// between the surface normal and the axis (0 at the tip, 90° on the barrel), so
// dr/dx = cot θ. At angle of attack α the stagnation point lies at θ = α.

use std::f64::consts::{FRAC_PI_2, PI};

const DEG: f64 = PI / 180.0;
/// Newtonian pressure falls to the sonic one, cos²δ = 0.528 (ruling 45).
pub const SUBSONIC_ANGLE: f64 = 43.4 * DEG;
/// Both sides of a junction count when the stagnation point is this near to it.
const JUNCTION: f64 = 1.0 * DEG;
const SAMPLES: usize = 300;

#[derive(Clone, Copy, Debug)]
struct Sample {
    theta: f64,
    x: f64,
    r: f64,
    /// Meridian curvature [1/m] behind the point.
    kappa: f64,
    /// Arc length from the tip.
    s: f64,
}

/// A nose: a sphere of radius `sphere` up to the first sample (none when 0),
/// then the sampled curve up to the barrel.
#[derive(Clone, Debug)]
pub struct Shape {
    pub family: usize,
    pub parameters: [f64; 2],
    sphere: f64,
    curve: Vec<Sample>,
}

pub const FAMILIES: [&str; 4] = ["sphere_and_arc", "ellipse", "sphere_and_haack_c0", "sphere_and_haack_c1_3"];

fn mix(a: &Sample, b: &Sample, f: f64) -> Sample {
    let m = |p: f64, q: f64| p + f * (q - p);
    Sample { theta: m(a.theta, b.theta), x: m(a.x, b.x), r: m(a.r, b.r), kappa: m(a.kappa, b.kappa), s: m(a.s, b.s) }
}

impl Shape {
    /// `points` are (θ, x, r, κ) from the junction (or the tip) to the barrel.
    fn new(family: usize, parameters: [f64; 2], sphere: f64, points: Vec<(f64, f64, f64, f64)>) -> Option<Self> {
        let mut s = sphere * points[0].0;
        let mut curve: Vec<Sample> = Vec::with_capacity(points.len());
        for (theta, x, r, kappa) in points {
            if let Some(q) = curve.last() {
                s += (x - q.x).hypot(r - q.r);
            }
            curve.push(Sample { theta, x, r, kappa, s });
        }
        let convex = curve.iter().all(|p| p.kappa > 0.0 && p.r.is_finite()) && curve.windows(2).all(|w| w[0].theta < w[1].theta && w[0].x < w[1].x);
        convex.then_some(Self { family, parameters, sphere, curve })
    }

    pub fn radius_at(&self, x: f64) -> f64 {
        let (first, last) = (self.curve[0], self.curve[self.curve.len() - 1]);
        if x <= 0.0 {
            return 0.0;
        }
        if x < first.x {
            return (x * (2.0 * self.sphere - x)).max(0.0).sqrt();
        }
        if x >= last.x {
            return last.r;
        }
        let k = self.curve.partition_point(|p| p.x <= x);
        let (a, b) = (&self.curve[k - 1], &self.curve[k]);
        a.r + (b.r - a.r) * (x - a.x) / (b.x - a.x)
    }

    /// The point whose normal makes the angle `theta` (≥ 0) with the axis.
    fn at(&self, theta: f64) -> Sample {
        let first = self.curve[0];
        if theta < first.theta {
            let r = self.sphere;
            return Sample { theta, x: r * (1.0 - theta.cos()), r: r * theta.sin(), kappa: 1.0 / r, s: r * theta };
        }
        let k = self.curve.partition_point(|p| p.theta <= theta).clamp(1, self.curve.len() - 1);
        let (a, b) = (&self.curve[k - 1], &self.curve[k]);
        mix(a, b, (theta - a.theta) / (b.theta - a.theta))
    }

    /// Angle over arc length from the stagnation point to the sonic point, the
    /// mean of the two sides; a side that only becomes sonic on the straight
    /// barrel counts as flat (ruling 45).
    pub fn subsonic_curvature(&self, alpha: f64) -> f64 {
        let s = self.at(alpha).s;
        let ahead = alpha - SUBSONIC_ANGLE;
        let s_ahead = if ahead >= 0.0 { s - self.at(ahead).s } else { s + self.at(-ahead).s };
        let behind = alpha + SUBSONIC_ANGLE;
        let k_behind = if behind < FRAC_PI_2 { SUBSONIC_ANGLE / (self.at(behind).s - s) } else { 0.0 };
        0.5 * (SUBSONIC_ANGLE / s_ahead + k_behind)
    }

    /// (smallest, largest) local meridian curvature at the stagnation point.
    pub fn local_curvature(&self, alpha: f64) -> (f64, f64) {
        let k = self.at(alpha).kappa;
        let first = self.curve[0];
        if self.sphere > 0.0 && (first.theta - alpha).abs() <= JUNCTION {
            let (a, b) = (1.0 / self.sphere, first.kappa);
            return (k.min(a).min(b), k.max(a).max(b));
        }
        (k, k)
    }

    /// Mean of the two principal curvatures, 1/R_eq (TM-84580 eq. (7)).
    pub fn at_stagnation(&self, alpha: f64) -> Stagnation {
        let around = alpha.sin() / self.at(alpha).r;
        let (low, high) = self.local_curvature(alpha);
        let averaged = low.min(self.subsonic_curvature(alpha));
        Stagnation { lower: 0.5 * (averaged + around), local_lower: 0.5 * (low + around), local_upper: 0.5 * (high + around) }
    }

    /// Largest 1/R_eq anywhere on the nose.
    pub fn sharpest(&self) -> f64 {
        let tip = if self.sphere > 0.0 { 1.0 / self.sphere } else { 0.0 };
        self.curve.iter().filter(|p| p.r > 0.0).map(|p| 0.5 * (p.kappa + p.theta.sin() / p.r)).fold(tip, f64::max)
    }
}

/// 1/R_eq [1/m] at the stagnation point.
#[derive(Clone, Copy, Debug)]
pub struct Stagnation {
    /// With the smaller of the local and the subsonic-region curvature.
    pub lower: f64,
    pub local_lower: f64,
    pub local_upper: f64,
}

/// (a) Sphere of radius `rn` and a circular arc tangent to it and to the barrel.
pub fn sphere_and_arc(rb: f64, l: f64, rn: f64) -> Option<Shape> {
    if !(rn < rb && rn < l) {
        return None;
    }
    let rho = (l * l - 2.0 * l * rn + rb * rb) / (2.0 * (rb - rn));
    let join = (rho - rb).atan2(l - rn);
    if !(rho > rn && join >= 0.0 && join < FRAC_PI_2) {
        return None;
    }
    let points = (0..=SAMPLES)
        .map(|k| join + (FRAC_PI_2 - join) * k as f64 / SAMPLES as f64)
        .map(|t| (t, l - rho * t.cos(), rb - rho + rho * t.sin(), 1.0 / rho))
        .collect();
    Shape::new(0, [l, rn], rn, points)
}

/// (b) Conic r² = 2R₀x − Bx², tangent to the barrel at x = l: an ellipse.
pub fn ellipse(rb: f64, l: f64) -> Option<Shape> {
    let points = (0..=SAMPLES)
        .map(|k| FRAC_PI_2 * k as f64 / SAMPLES as f64)
        .map(|u| {
            let (s, c) = u.sin_cos();
            let speed = (l * s).hypot(rb * c);
            // Normal of the ellipse: (−cos u / l, sin u / r_b).
            ((s / rb).atan2(c / l), l * (1.0 - c), rb * s, l * rb / speed.powi(3))
        })
        .collect();
    Shape::new(1, [l, 0.0], 0.0, points)
}

/// (c) Haack series of length `l` and constant `c`, cut at the parameter `cut`
/// where a tangent sphere takes over.
pub fn sphere_and_haack(rb: f64, l: f64, cut: f64, c: f64) -> Option<Shape> {
    let a = rb / PI.sqrt();
    let point = |phi: f64| {
        let (s, k) = phi.sin_cos();
        let g = phi - s * k + c * s.powi(3);
        let m = 2.0 + 3.0 * c * k;
        let r1 = a * s * m / (l * g.sqrt());
        let g1 = s * s * m;
        let r2 = a / l * ((k * m - 3.0 * c * s * s) / g.sqrt() - 0.5 * s * m * g1 / g.powf(1.5)) / (0.5 * l * s);
        (1f64.atan2(r1), 0.5 * l * (1.0 - k), a * g.sqrt(), -r2 / (1.0 + r1 * r1).powf(1.5))
    };
    // The end φ = π is a limit (0/0 in the curvature); stop just before it.
    let points: Vec<_> = (0..=SAMPLES).map(|k| point(cut + (PI - 1e-4 - cut) * k as f64 / SAMPLES as f64)).collect();
    let (theta, x, r, _) = points[0];
    let sphere = r / theta.sin();
    let tip = x - sphere * (1.0 - theta.cos());
    let moved = points.into_iter().map(|(t, x, r, k)| (t, x - tip, r, k)).collect();
    Shape::new(if c == 0.0 { 2 } else { 3 }, [l, cut], sphere, moved)
}

/// The measured silhouette. `pixel` [m] is both the scale and the error.
pub struct Profile {
    pub rows_from_tip: Vec<f64>,
    pub radius: Vec<f64>,
    pub pixel: f64,
    pub barrel: f64,
}

/// Errors common to all points: tip row [px] and foreshortening of x.
#[derive(Clone, Copy, Debug)]
pub struct Shift {
    pub tip: f64,
    pub foreshortening: f64,
}

pub fn shifts() -> Vec<Shift> {
    let tips = [-1.0, -0.5, 0.0, 0.5, 1.0];
    (0..=5).flat_map(|f| tips.map(|tip| Shift { tip, foreshortening: 0.01 * f as f64 })).collect()
}

impl Profile {
    pub fn x(&self, i: usize, s: &Shift) -> f64 {
        (self.rows_from_tip[i] - s.tip) * self.pixel / (1.0 - s.foreshortening)
    }

    /// Every point within one pixel of the shape, for some axis shift of at
    /// most one pixel that is common to all points.
    pub fn allows(&self, shape: &Shape, s: &Shift) -> bool {
        let (mut low, mut high) = (-self.pixel, self.pixel);
        for (i, r) in self.radius.iter().enumerate() {
            let d = shape.radius_at(self.x(i, s)) - r;
            (low, high) = (low.max(d - self.pixel), high.min(d + self.pixel));
            if low > high {
                return false;
            }
        }
        true
    }

    /// Largest radius at which a rising convex outline inside the error band
    /// can have the slope cot α (ruling 45, 3(b)2). Only necessary conditions
    /// are used, so it is an upper bound.
    pub fn largest_radius(&self, alpha: f64) -> f64 {
        const STEPS: usize = 200;
        let slope = 1.0 / alpha.tan();
        let mut best = 0.0f64;
        for s in shifts() {
            for axis in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                let x: Vec<f64> = (0..self.radius.len()).map(|i| self.x(i, &s)).collect();
                let end = x[x.len() - 1];
                for k in 0..=STEPS {
                    let at = end * k as f64 / STEPS as f64;
                    // Rising outline: not above the next point's upper bound.
                    let next = x.partition_point(|q| *q < at).min(x.len() - 1);
                    let upper = (self.radius[next] + (axis + 1.0) * self.pixel).min(self.barrel);
                    // Convex outline: the tangent lies above every point.
                    let needed = x.iter().zip(&self.radius).map(|(q, r)| r + (axis - 1.0) * self.pixel + slope * (at - q)).fold(0.0, f64::max);
                    if needed <= upper {
                        best = best.max(upper);
                    }
                }
            }
        }
        best
    }
}

/// What the profile allows at one angle of attack, all 1/R_eq in 1/m.
#[derive(Clone, Copy, Debug)]
pub struct Range {
    pub lower: f64,
    pub local_lower: f64,
    pub local_upper: f64,
    pub family_free_lower: f64,
}

pub struct Fit {
    pub allowed: Vec<Shape>,
    pub sharpest: f64,
    /// Families that fit with the smallest tip sphere of the grid too: the
    /// photo then sets no lower bound on the tip radius, `sharpest` depends on
    /// the grid and no upper edge of the heat flux exists for the whole nose.
    pub unbounded_tip: [bool; 4],
}

#[derive(Clone, Copy, PartialEq)]
enum End {
    Inside,
    /// The smallest tip sphere, where the shape loses its blunt tip.
    SmallestTip,
    /// Any other end; an allowed shape there is an error.
    Grid,
}

fn candidates(rb: f64) -> Vec<(Shape, End)> {
    let grid = |from: f64, step: f64, n: usize| (0..n).map(move |k| (from + step * k as f64, k == 0, k == n - 1));
    let end = |end_l: bool, first: bool, last: bool| if end_l || last { End::Grid } else if first { End::SmallestTip } else { End::Inside };
    let mut all = Vec::new();
    for (l, first_l, last_l) in grid(6.0, 0.1, 121) {
        let end_l = first_l || last_l;
        all.extend(ellipse(rb, l).map(|s| (s, end(end_l, false, false))));
        for (rn, first, last) in grid(0.02, 0.02, 200) {
            all.extend(sphere_and_arc(rb, l, rn).map(|s| (s, end(end_l, first, last))));
        }
        for c in [0.0, 1.0 / 3.0] {
            for (cut, first, last) in grid(0.02, 0.02, 100) {
                all.extend(sphere_and_haack(rb, l, cut, c).map(|s| (s, end(end_l, first, last))));
            }
        }
    }
    all
}

pub fn fit(p: &Profile) -> Fit {
    let shifts = shifts();
    let mut unbounded_tip = [false; 4];
    let allowed: Vec<Shape> = candidates(p.barrel)
        .into_iter()
        .filter(|(s, _)| shifts.iter().any(|q| p.allows(s, q)))
        .map(|(s, end)| {
            unbounded_tip[s.family] |= end == End::SmallestTip;
            assert!(end != End::Grid, "an allowed shape lies at the end of the parameter grid: {} {:?}", FAMILIES[s.family], s.parameters);
            s
        })
        .collect();
    assert!(!allowed.is_empty(), "no family fits the profile: stop and ask the supervisor");
    let sharpest = allowed.iter().map(Shape::sharpest).fold(0.0, f64::max);
    Fit { allowed, sharpest, unbounded_tip }
}

pub fn range(p: &Profile, shapes: &[Shape], alpha: f64) -> Range {
    let all: Vec<Stagnation> = shapes.iter().map(|s| s.at_stagnation(alpha)).collect();
    let min = |f: fn(&Stagnation) -> f64| all.iter().map(f).fold(f64::INFINITY, f64::min);
    Range {
        lower: min(|s| s.lower),
        local_lower: min(|s| s.local_lower),
        local_upper: all.iter().map(|s| s.local_upper).fold(0.0, f64::max),
        family_free_lower: 0.5 * alpha.sin() / p.largest_radius(alpha),
    }
}
