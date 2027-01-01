//! What the guidance orders for one cycle, and the steps it is flown in.

use super::GUIDANCE_PERIOD;

/// Largest ratio K of the plan of reversals (example of the paper) 【本專案自訂】.
pub const MOST_RATIO: f64 = 4.0;

/// Which lateral logic flies: the last two are broken on purpose (check 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lateral {
    Smith,
    NeverReverse,
    WrongWay,
}

/// Bank of the coming 2 s: `before` until `turn` [s], if there is one, then the
/// same to the other side.
#[derive(Clone, Copy)]
pub struct Order {
    pub before: f64,
    pub turn: Option<f64>,
}

/// Where in a piece the reversal falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    No,
    AtStart,
    /// Exactly at the end of the 2 s: the next cycle flies the other bank.
    AtEnd,
}

/// Piece of the coming 2 s with one bank: length [s], end [s from the start].
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub length: f64,
    pub end: f64,
    pub sigma: f64,
    pub turn: Turn,
}

/// The coming 2 s in `steps` steps, one of them cut where the bank reverses.
pub fn pieces(steps: u32, t0: f64, order: Order) -> impl Iterator<Item = Piece> {
    let dt = GUIDANCE_PERIOD / f64::from(steps);
    let turn = order.turn.unwrap_or(f64::INFINITY);
    (0..steps).flat_map(move |k| {
        let (from, to) = (f64::from(k) * dt, f64::from(k + 1) * dt);
        let whole = |sigma: f64, turn: Turn| [Some(Piece { length: dt, end: t0 + to, sigma, turn }), None];
        if turn <= from {
            whole(-order.before, if turn == from { Turn::AtStart } else { Turn::No })
        } else if turn >= to {
            whole(order.before, if k + 1 == steps && order.turn.is_some() { Turn::AtEnd } else { Turn::No })
        } else {
            [Some(Piece { length: turn - from, end: t0 + turn, sigma: order.before, turn: Turn::No }), Some(Piece { length: to - turn, end: t0 + to, sigma: -order.before, turn: Turn::AtStart })]
        }
    }).flatten()
}
