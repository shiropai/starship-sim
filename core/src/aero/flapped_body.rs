//! Newtonian loads of a body of revolution with hinged flat flaps (C107
//! part 2a, supervisor rulings 49 and 50; method in
//! docs/findings/C107_coefficient_tables_method.md).
//!
//! All loads are for Cp_max = 1 and a dynamic pressure of 1, so they depend
//! only on shape and flow direction; the caller multiplies by Cp_max of the
//! flight state. Leeward and shaded panels get Cp = 0. Left out: friction,
//! base suction, shock interaction, separation ahead of a hinge, gaps, and the
//! edges of the flaps (they are plates without thickness).

use super::newtonian::{check_panels, panel_cp, Panel};
use crate::check::{finite_all, finite_result, InputError};
use crate::math::{cos, sin};
use nalgebra::Vector3;

type V3 = Vector3<f64>;

/// Points (x, radius) along the +x axis, x strictly increasing; the ends are
/// closed by flat discs where the radius is not zero. Must be convex.
#[derive(Clone, Debug, PartialEq)]
pub struct Revolution(Vec<(f64, f64)>);

/// A flat quadrilateral flap at zero deflection. The hinge runs from
/// `hinge[0]` to `hinge[1]`; `tip[0]` is opposite `hinge[0]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flap {
    pub hinge: [V3; 2],
    pub tip: [V3; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loads {
    /// Force / (q Cp_max) [m²].
    pub force: V3,
    /// Moment about the reference point / (q Cp_max) [m³].
    pub moment: V3,
}

/// Something that can stand upstream of a panel.
pub enum Blocker<'a> {
    Body(&'a Revolution),
    Plate(&'a Flap),
}

impl Revolution {
    /// None unless there are two or more finite points with increasing x, no
    /// negative radius, and slopes that never increase (convex).
    pub fn try_new(points: &[(f64, f64)]) -> Option<Self> {
        let finite = points.iter().all(|p| p.0.is_finite() && p.1.is_finite() && p.1 >= 0.0);
        let slopes: Vec<f64> = points.windows(2).map(|w| (w[1].1 - w[0].1) / (w[1].0 - w[0].0)).collect();
        let increasing = points.windows(2).all(|w| w[1].0 > w[0].0);
        let convex = slopes.windows(2).all(|s| s[1] <= s[0]);
        (points.len() >= 2 && finite && increasing && convex).then(|| Self(points.to_vec()))
    }

    /// Surface panels: each segment of the profile in `n_len` rings of
    /// `n_circ`, and the end discs.
    pub fn panels(&self, n_len: usize, n_circ: usize) -> Vec<Panel> {
        let side = self.0.windows(2).flat_map(|w| frustum(w[0], w[1], n_len, n_circ));
        let disc = |p: (f64, f64), sign: f64| Panel { centroid: V3::new(p.0, 0.0, 0.0), normal: V3::new(sign, 0.0, 0.0), area: core::f64::consts::PI * p.1 * p.1 };
        side.chain([disc(self.0[0], -1.0), disc(self.0[self.0.len() - 1], 1.0)]).filter(|p| p.area > 0.0).collect()
    }

    /// Does the ray p + t d, t > `t_min`, meet the body?
    fn hit(&self, p: &V3, d: &V3, t_min: f64) -> bool {
        let ends = [self.0[0], self.0[self.0.len() - 1]];
        let disc = ends.iter().any(|e| {
            let t = (e.0 - p.x) / d.x;
            let (y, z) = (p.y + t * d.y, p.z + t * d.z);
            t.is_finite() && t > t_min && y * y + z * z < e.1 * e.1
        });
        disc || self.0.windows(2).any(|w| frustum_hit(w[0], w[1], p, d, t_min))
    }
}

fn frustum(a: (f64, f64), b: (f64, f64), n_len: usize, n_circ: usize) -> Vec<Panel> {
    let (dx, dr) = (b.0 - a.0, b.1 - a.1);
    let slant = (dx * dx + dr * dr).sqrt();
    let dphi = 2.0 * core::f64::consts::PI / n_circ as f64;
    let ring = |i: usize| {
        let r_at = |s: f64| a.1 + dr * s;
        let (s0, s1) = (i as f64 / n_len as f64, (i + 1) as f64 / n_len as f64);
        let (r0, r1) = (r_at(s0), r_at(s1));
        let area = 0.5 * (r0 + r1) * dphi * slant * (s1 - s0);
        // area centroid of the ring along the slant (2/3 for a tip ring)
        let s = s0 + (s1 - s0) * (r0 + 2.0 * r1) / (3.0 * (r0 + r1));
        (0..n_circ).map(move |j| {
            let phi = (j as f64 + 0.5) * dphi;
            let (c, sn) = (cos(phi), sin(phi));
            Panel { centroid: V3::new(a.0 + dx * s, r_at(s) * c, r_at(s) * sn), normal: V3::new(-dr, dx * c, dx * sn) / slant, area }
        })
    };
    (0..n_len).flat_map(ring).collect()
}

fn frustum_hit(a: (f64, f64), b: (f64, f64), p: &V3, d: &V3, t_min: f64) -> bool {
    let k = (b.1 - a.1) / (b.0 - a.0);
    // |yz(t)|² = (r + k dx t)², a quadratic A t² + 2 B t + C = 0
    let (r, kd) = (a.1 + k * (p.x - a.0), k * d.x);
    let qa = d.y * d.y + d.z * d.z - kd * kd;
    let qb = p.y * d.y + p.z * d.z - r * kd;
    let qc = p.y * p.y + p.z * p.z - r * r;
    let disc = qb * qb - qa * qc;
    if disc < 0.0 {
        return false;
    }
    let s = disc.sqrt();
    // the second form also covers A = 0
    let roots = [(-qb - s) / qa, (-qb + s) / qa, -qc / (2.0 * qb)];
    roots.iter().take(if qa == 0.0 { 3 } else { 2 }).any(|&t| {
        let x = p.x + t * d.x;
        t.is_finite() && t > t_min && x >= a.0 && x <= b.0 && r + kd * t >= 0.0
    })
}

impl Flap {
    /// The flap turned by `angle` [rad] about its hinge, right-handed about
    /// the direction from `hinge[0]` to `hinge[1]`.
    pub fn deflected(&self, angle: f64) -> Self {
        let k = (self.hinge[1] - self.hinge[0]).normalize();
        let (s, c) = (sin(angle), cos(angle));
        // Rodrigues' formula
        let turn = |w: V3| w * c + k.cross(&w) * s + k * (k.dot(&w) * (1.0 - c));
        Self { hinge: self.hinge, tip: self.tip.map(|t| self.hinge[0] + turn(t - self.hinge[0])) }
    }

    fn at(&self, u: f64, v: f64) -> V3 {
        let root = self.hinge[0] + u * (self.hinge[1] - self.hinge[0]);
        let tip = self.tip[0] + u * (self.tip[1] - self.tip[0]);
        root + v * (tip - root)
    }

    /// `n` × `n` panels on each of the two faces.
    pub fn panels(&self, n: usize) -> Vec<Panel> {
        let g = |i: usize| i as f64 / n as f64;
        let cell = |i: usize, j: usize| {
            let c = [self.at(g(i), g(j)), self.at(g(i + 1), g(j)), self.at(g(i + 1), g(j + 1)), self.at(g(i), g(j + 1))];
            let (t0, t1) = ((c[1] - c[0]).cross(&(c[2] - c[0])), (c[2] - c[0]).cross(&(c[3] - c[0])));
            let (a0, a1) = (0.5 * t0.norm(), 0.5 * t1.norm());
            let centroid = ((c[0] + c[1] + c[2]) * a0 + (c[0] + c[2] + c[3]) * a1) / (3.0 * (a0 + a1));
            let normal = (t0 + t1).normalize();
            [normal, -normal].map(|normal| Panel { centroid, normal, area: a0 + a1 })
        };
        (0..n).flat_map(|i| (0..n).flat_map(move |j| cell(i, j))).collect()
    }

    fn hit(&self, p: &V3, d: &V3, t_min: f64) -> bool {
        let c = [self.hinge[0], self.hinge[1], self.tip[1], self.tip[0]];
        let n = (c[1] - c[0]).cross(&(c[3] - c[0]));
        let t = (c[0] - p).dot(&n) / d.dot(&n);
        let x = p + t * d;
        let inside = |s: f64| (0..4).all(|i| s * (c[(i + 1) % 4] - c[i]).cross(&(x - c[i])).dot(&n) >= 0.0);
        t.is_finite() && t > t_min && (inside(1.0) || inside(-1.0))
    }

    /// Moment about the hinge line of loads taken about `reference`.
    pub fn hinge_moment(&self, loads: &Loads, reference: &V3) -> f64 {
        let axis = (self.hinge[1] - self.hinge[0]).normalize();
        (loads.moment + (reference - self.hinge[0]).cross(&loads.force)).dot(&axis)
    }
}

/// Rays start this fraction of the panel's size away from the panel.
const CLEAR_OF_PANEL: f64 = 1e-6;

/// Loads of `panels` for flow direction `v_hat` (unit), with moments about
/// `reference`. A panel with a blocker upstream of its centroid carries none.
pub fn try_loads(panels: &[Panel], blockers: &[Blocker], v_hat: &V3, reference: &V3) -> Result<Loads, InputError> {
    try_loads_turning(panels, blockers, v_hat, &V3::zeros(), reference)
}

/// The same for a body that turns about `centre` with angular velocity
/// `turn` = ω / V [1/m]; moments are about `centre`. Each panel meets the flow
/// v − ω × (r − centre). Impact theory answers at once, so there is no α̇ term
/// (NACA TN 3788). Shading is that of the body at rest.
pub fn try_loads_turning(panels: &[Panel], blockers: &[Blocker], v_hat: &V3, turn: &V3, centre: &V3) -> Result<Loads, InputError> {
    check_panels(panels, v_hat)?;
    finite_all("turn, centre", turn.iter().chain(centre.iter()))?;
    for b in blockers {
        if let Blocker::Plate(f) = b {
            finite_all("blocker", f.hinge.iter().chain(&f.tip).flat_map(|c| c.iter()))?;
        }
    }
    let up = -v_hat;
    let shaded = |p: &Panel| {
        let t_min = CLEAR_OF_PANEL * p.area.sqrt();
        blockers.iter().any(|b| match b {
            Blocker::Body(r) => r.hit(&p.centroid, &up, t_min),
            Blocker::Plate(f) => f.hit(&p.centroid, &up, t_min),
        })
    };
    let met = |p: &Panel| v_hat - turn.cross(&(p.centroid - centre));
    let sum = panels.iter().map(|p| (p, panel_cp(p, &met(p), 1.0))).filter(|(p, cp)| *cp > 0.0 && !shaded(p)).fold(
        Loads { force: V3::zeros(), moment: V3::zeros() },
        |sum, (p, cp)| {
            let f = -cp * p.area * p.normal;
            Loads { force: sum.force + f, moment: sum.moment + (p.centroid - centre).cross(&f) }
        },
    );
    finite_result("loads", sum.force.iter().chain(sum.moment.iter()))?;
    Ok(sum)
}
