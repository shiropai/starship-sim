// The turn away from the vertical of the flights of C111 (method, section 4): when and
// by how much, for each throttle law and each end of the dry mass of the Ship.
// Needs the modules `ascent_cases`, `ascent_screen`, `ascent_wind` and `booster_stage` in the test
// that uses it.
#![allow(dead_code)]

use super::ascent_cases::{Case, Inputs};
use super::ascent_screen::step_of;
use super::ascent_wind::still_environment;
use super::booster_stage::{azimuth, flight7, hold, masses, pad2, ship_dry_range};
use nalgebra::Vector2;
use starship_core::mission::attitude_flight::{Law, Reference, Setup};
use starship_core::mission::gravity_turn::{try_solve_tip, try_to_cutoff};
use starship_core::mission::programme::ThrottleLaw;

pub const DAY: u32 = 7;
/// Largest tip looked at [rad] and step of its search [s].
const MOST_TIP: f64 = 0.35;
pub const TIP_STEP: f64 = 0.1;

/// The turn is solved with an ideal attitude, so the gains do not matter.
pub const ANY_LAW: Law = Law { omega: 0.8, zeta: 0.9, load_relief: 0.0, gain_factor: Vector2::new(1.0, 1.0), period: 0.02, substeps: 1 };

/// Without wind, for (full thrust, heavy Ship); the rest of the case from `any`. The
/// moment is that at which the nominal pitch programme of C112 (`LowSpeed::Linear`)
/// leaves the vertical: the first step with the tower cleared. The tip is the one
/// that meets the flight-path angle of flight 7 at the cutoff speed.
pub fn try_turns(inputs: &Inputs, any: &Case) -> Result<[[Reference; 2]; 2], &'static str> {
    let (f7, propellant) = (flight7(), masses(None).booster_propellant);
    let wanted = f7.pitch.eval(&[f7.cutoff_speed]).ok_or("no flight-path angle at the cutoff speed")?;
    let upright = Reference::GravityTurn { time: 1e9, angle: 0.0 };
    let still = |full: bool, ship_dry: f64| -> Setup {
        let case = Case { throttle: if full { ThrottleLaw::Full } else { hold() }, ship_dry, ..*any };
        inputs.setup(&case, still_environment(DAY), azimuth(&pad2()), Vec::new(), upright, ANY_LAW)
    };
    let straight = try_to_cutoff(&still(false, ship_dry_range()[0]), propellant, TIP_STEP).map_err(|_| "no path straight up")?;
    let time = straight.ok_or("straight up the cutoff speed is not reached")?.clear_time;
    let mut turns = [[upright; 2]; 2];
    for (i, full) in [false, true].into_iter().enumerate() {
        for (j, ship_dry) in ship_dry_range().into_iter().enumerate() {
            let setup = still(full, ship_dry);
            let angle = try_solve_tip(&setup, propellant, time, wanted, MOST_TIP, step_of(&setup, TIP_STEP)).map_err(|_| "the tip search failed")?.ok_or("no tip gives the wanted path")?;
            turns[i][j] = Reference::GravityTurn { time, angle };
        }
    }
    Ok(turns)
}
