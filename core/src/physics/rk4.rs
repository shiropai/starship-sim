//! Classical fourth-order Runge–Kutta step (spec §3.2).

use super::rigid_body::{BodyDeriv, BodyState};

/// Advance `s` from `t` by `h` using RK4. `f(t, state)` returns the derivative.
/// The quaternion is re-normalised after the step.
pub fn rk4_step<F>(t: f64, s: &BodyState, h: f64, mut f: F) -> BodyState
where
    F: FnMut(f64, &BodyState) -> BodyDeriv,
{
    match try_rk4_step(t, s, h, |t, s| Ok::<_, core::convert::Infallible>(f(t, s))) {
        Ok(out) => out,
        Err(never) => match never {},
    }
}

/// [`rk4_step`] for a derivative that can fail: the first error ends the step.
pub fn try_rk4_step<E, F>(t: f64, s: &BodyState, h: f64, mut f: F) -> Result<BodyState, E>
where
    F: FnMut(f64, &BodyState) -> Result<BodyDeriv, E>,
{
    let k1 = f(t, s)?;
    let k2 = f(t + 0.5 * h, &s.add_scaled(&k1, 0.5 * h))?;
    let k3 = f(t + 0.5 * h, &s.add_scaled(&k2, 0.5 * h))?;
    let k4 = f(t + h, &s.add_scaled(&k3, h))?;
    let mut out = BodyState {
        r: s.r + (k1.dr + 2.0 * k2.dr + 2.0 * k3.dr + k4.dr) * (h / 6.0),
        v: s.v + (k1.dv + 2.0 * k2.dv + 2.0 * k3.dv + k4.dv) * (h / 6.0),
        q: s.q + (k1.dq + k2.dq * 2.0 + k3.dq * 2.0 + k4.dq) * (h / 6.0),
        w: s.w + (k1.dw + 2.0 * k2.dw + 2.0 * k3.dw + k4.dw) * (h / 6.0),
        m: s.m + (k1.dm + 2.0 * k2.dm + 2.0 * k3.dm + k4.dm) * (h / 6.0),
    };
    out.normalize();
    Ok(out)
}

/// Advance by `h` using `n` equal RK4 sub-steps (spec §3.2: contact sub-steps
/// at 0.1 ms inside the 1 ms physics step).
pub fn rk4_substeps<F>(t: f64, s: &BodyState, h: f64, n: u32, mut f: F) -> BodyState
where
    F: FnMut(f64, &BodyState) -> BodyDeriv,
{
    let hs = h / n as f64;
    let mut x = *s;
    for i in 0..n {
        x = rk4_step(t + i as f64 * hs, &x, hs, &mut f);
    }
    x
}

/// Like [`rk4_substeps`], but whenever `signature(state)` changes inside a
/// sub-step (e.g. a contact point touches down or lifts off) the change time is
/// found by bisection and a step boundary is placed there, so no RK4 step ever
/// straddles a force discontinuity. Returns the state and the number of events.
pub fn rk4_substeps_events<F, G>(t: f64, s: &BodyState, h: f64, n: u32, mut f: F, signature: G) -> (BodyState, u32)
where
    F: FnMut(f64, &BodyState) -> BodyDeriv,
    G: Fn(&BodyState) -> u64,
{
    const BISECTIONS: u32 = 60;
    const MAX_EVENTS_PER_SUBSTEP: u32 = 64;
    let hs = h / n as f64;
    let mut x = *s;
    let mut events = 0;
    for i in 0..n {
        let mut tc = t + i as f64 * hs;
        let t_end = t + (i + 1) as f64 * hs;
        let mut guard = 0;
        while t_end - tc > 0.0 {
            let rem = t_end - tc;
            let sig0 = signature(&x);
            let full = rk4_step(tc, &x, rem, &mut f);
            if signature(&full) == sig0 || guard >= MAX_EVENTS_PER_SUBSTEP {
                x = full;
                break;
            }
            // Bisect for the last time with the old signature.
            let (mut lo, mut hi) = (0.0f64, rem);
            for _ in 0..BISECTIONS {
                let mid = 0.5 * (lo + hi);
                if mid <= lo || mid >= hi {
                    break;
                }
                if signature(&rk4_step(tc, &x, mid, &mut f)) == sig0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            // Step to just past the event, so the next step starts with the
            // new signature and the discontinuity sits on a step boundary.
            x = rk4_step(tc, &x, hi, &mut f);
            tc += hi;
            events += 1;
            guard += 1;
        }
    }
    (x, events)
}
