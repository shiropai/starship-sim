//! Classical fourth-order Runge–Kutta step (spec §3.2).

use super::rigid_body::{BodyDeriv, BodyState};

/// Advance `s` from `t` by `h` using RK4. `f(t, state)` returns the derivative.
/// The quaternion is re-normalised after the step.
pub fn rk4_step<F>(t: f64, s: &BodyState, h: f64, mut f: F) -> BodyState
where
    F: FnMut(f64, &BodyState) -> BodyDeriv,
{
    let k1 = f(t, s);
    let k2 = f(t + 0.5 * h, &s.add_scaled(&k1, 0.5 * h));
    let k3 = f(t + 0.5 * h, &s.add_scaled(&k2, 0.5 * h));
    let k4 = f(t + h, &s.add_scaled(&k3, h));
    let mut out = BodyState {
        r: s.r + (k1.dr + 2.0 * k2.dr + 2.0 * k3.dr + k4.dr) * (h / 6.0),
        v: s.v + (k1.dv + 2.0 * k2.dv + 2.0 * k3.dv + k4.dv) * (h / 6.0),
        q: s.q + (k1.dq + k2.dq * 2.0 + k3.dq * 2.0 + k4.dq) * (h / 6.0),
        w: s.w + (k1.dw + 2.0 * k2.dw + 2.0 * k3.dw + k4.dw) * (h / 6.0),
        m: s.m + (k1.dm + 2.0 * k2.dm + 2.0 * k3.dm + k4.dm) * (h / 6.0),
    };
    out.normalize();
    out
}
