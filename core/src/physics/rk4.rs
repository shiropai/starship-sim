//! Classical fourth-order Runge–Kutta step (spec §3.2).
//!
//! C92 (Duet D-15): every entry point returns `Result`; there is no infallible
//! twin (D-10 review 1 ruling (b)). The state and the step are checked on
//! entry, the derivative's errors are passed up, and the result must be finite
//! with mass > 0. The attitude quaternion is re-normalised after every step.

use super::rigid_body::{BodyDeriv, BodyState, InputError};

/// `t` and `h` finite, `h` > 0, `s` a valid state (finite, mass > 0, q ≠ 0).
fn check_step(t: f64, s: &BodyState, h: f64) -> Result<(), InputError> {
    if !t.is_finite() {
        return Err(InputError::NotFinite("t"));
    }
    if !h.is_finite() {
        return Err(InputError::NotFinite("h"));
    }
    if !(h > 0.0) {
        return Err(InputError::OutOfDomain("h"));
    }
    s.check()
}

/// Advance `s` from `t` by `h` using RK4. `f(t, state)` returns the
/// derivative; its first error ends the step. The quaternion is re-normalised
/// after the step.
pub fn try_rk4_step<E, F>(t: f64, s: &BodyState, h: f64, mut f: F) -> Result<BodyState, E>
where
    E: From<InputError>,
    F: FnMut(f64, &BodyState) -> Result<BodyDeriv, E>,
{
    check_step(t, s, h)?;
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
    let finite = super::rigid_body::all_finite(&super::rigid_body::state_values(&out));
    if !finite {
        return Err(InputError::NonFiniteResult("rk4_step").into());
    }
    if !(out.m > 0.0) || !(out.q.norm() > 0.0) {
        return Err(InputError::OutOfDomain("rk4_step: mass ≤ 0 or zero quaternion after the step").into());
    }
    Ok(out)
}

/// Advance by `h` using `n` equal RK4 sub-steps (spec §3.2: contact sub-steps
/// at 0.1 ms inside the 1 ms physics step).
pub fn try_rk4_substeps<E, F>(t: f64, s: &BodyState, h: f64, n: u32, mut f: F) -> Result<BodyState, E>
where
    E: From<InputError>,
    F: FnMut(f64, &BodyState) -> Result<BodyDeriv, E>,
{
    if n == 0 {
        return Err(InputError::OutOfDomain("n").into());
    }
    let hs = h / n as f64;
    let mut x = *s;
    for i in 0..n {
        x = try_rk4_step(t + i as f64 * hs, &x, hs, &mut f)?;
    }
    Ok(x)
}

/// Time of the deepest interior dip of a gap g(τ) on [0, h], modelled by the
/// cubic Hermite interpolant through the end values g0, g1 and rates d0, d1,
/// when that dip reaches g ≤ 0 while both ends have g > 0 (a graze that starts
/// and ends inside the step); otherwise None.
pub fn hermite_dip(g0: f64, d0: f64, g1: f64, d1: f64, h: f64) -> Option<f64> {
    if !(g0 > 0.0 && g1 > 0.0 && h > 0.0) || !(d0.is_finite() && d1.is_finite()) {
        return None;
    }
    // g(s) = a s³ + b s² + c s + g0 with s = τ/h in [0, 1].
    let (m0, m1) = (d0 * h, d1 * h);
    let a = 2.0 * g0 - 2.0 * g1 + m0 + m1;
    let b = -3.0 * g0 + 3.0 * g1 - 2.0 * m0 - m1;
    let c = m0;
    let g = |s: f64| ((a * s + b) * s + c) * s + g0;
    // Stationary points: 3a s² + 2b s + c = 0, roots in the cancellation-free
    // form qq/(3a) and c/qq with qq = −(b + sign(b)√disc), so that a nearly
    // quadratic gap (a ≈ 0, e.g. constant acceleration) still gives −c/(2b).
    // At most two candidates, kept on the stack (no allocation on the hot path).
    let mut cands = [f64::NAN; 2];
    let disc = b * b - 3.0 * a * c;
    if disc >= 0.0 {
        let qq = -(b + b.signum() * disc.sqrt());
        if a != 0.0 {
            cands[0] = qq / (3.0 * a);
        }
        if qq != 0.0 {
            cands[1] = c / qq;
        }
    }
    cands
        .into_iter()
        .filter(|s| *s > 0.0 && *s < 1.0)
        .map(|s| (g(s), s))
        .filter(|(v, _)| *v <= 0.0)
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .map(|(_, s)| s * h)
}

/// Like [`try_rk4_substeps`], but whenever `signature(state)` changes inside
/// a sub-step (e.g. a contact point touches down or lifts off) the change time
/// is found by bisection and a step boundary is placed there, so no RK4 step
/// ever straddles a force discontinuity. Returns the state and the number of
/// events.
///
/// C92 (D-15), grazing contact: a point can enter and leave contact inside one
/// sub-step, so the signatures at both ends agree and the contact would be
/// missed. `gaps(state)` returns, per contact point, the separation g (> 0
/// when apart) and its rate ġ. When the signature has not changed but the
/// cubic Hermite interpolant of some g through its end values and rates dips
/// to ≤ 0 inside the step ([`hermite_dip`]), the state at that time is
/// computed, earliest dip first; the first whose signature differs ends the
/// step there and the event search runs on that shorter step. Only the
/// detection changes; the contact force model does not.
pub fn try_rk4_substeps_events<E, F, G, P, A>(t: f64, s: &BodyState, h: f64, n: u32, mut f: F, signature: G, gaps: P) -> Result<(BodyState, u32), E>
where
    E: From<InputError>,
    F: FnMut(f64, &BodyState) -> Result<BodyDeriv, E>,
    G: Fn(&BodyState) -> u64,
    P: Fn(&BodyState) -> A,
    A: AsRef<[(f64, f64)]>,
{
    const BISECTIONS: u32 = 60;
    const MAX_EVENTS_PER_SUBSTEP: u32 = 64;
    if n == 0 {
        return Err(InputError::OutOfDomain("n").into());
    }
    let hs = h / n as f64;
    let mut x = *s;
    let mut events = 0;
    // Signature and gaps of the state `x`. The end of one step is the start of
    // the next, so they are carried over instead of computed twice (C48).
    let mut sig0 = signature(&x);
    let mut ga = gaps(&x);
    for i in 0..n {
        let mut tc = t + i as f64 * hs;
        let t_end = t + (i + 1) as f64 * hs;
        let mut guard = 0;
        while t_end - tc > 0.0 {
            let mut span = t_end - tc;
            let mut full = try_rk4_step(tc, &x, span, &mut f)?;
            let mut sig_full = signature(&full);
            let mut gb = None;
            if sig_full == sig0 && guard < MAX_EVENTS_PER_SUBSTEP {
                let g_full = gaps(&full);
                // Try the dips in time order and take the first whose state
                // really changes the signature: an earlier dip that the
                // interpolant only guessed must not hide a later real contact
                // (D-15 review 1). No allocation: the next dip after `after`
                // is found by a scan.
                let mut after = 0.0f64;
                loop {
                    let next = ga.as_ref().iter().zip(g_full.as_ref()).filter_map(|(a, b)| hermite_dip(a.0, a.1, b.0, b.1, span)).filter(|td| *td > after).reduce(f64::min);
                    let Some(td) = next else { break };
                    let at_dip = try_rk4_step(tc, &x, td, &mut f)?;
                    let sig_dip = signature(&at_dip);
                    if sig_dip != sig0 {
                        span = td;
                        full = at_dip;
                        sig_full = sig_dip;
                        break;
                    }
                    after = td;
                }
                gb = Some(g_full);
            }
            if sig_full == sig0 || guard >= MAX_EVENTS_PER_SUBSTEP {
                x = full;
                sig0 = sig_full;
                ga = gb.unwrap_or_else(|| gaps(&x));
                break;
            }
            // Bisect for the last time with the old signature.
            let (mut lo, mut hi) = (0.0f64, span);
            for _ in 0..BISECTIONS {
                let mid = 0.5 * (lo + hi);
                if mid <= lo || mid >= hi {
                    break;
                }
                if signature(&try_rk4_step(tc, &x, mid, &mut f)?) == sig0 {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            // Step to just past the event, so the next step starts with the
            // new signature and the discontinuity sits on a step boundary.
            x = try_rk4_step(tc, &x, hi, &mut f)?;
            sig0 = signature(&x);
            ga = gaps(&x);
            tc += hi;
            events += 1;
            guard += 1;
        }
    }
    Ok((x, events))
}
