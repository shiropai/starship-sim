//! C112: the V3 booster flight built from the generated inputs
//! (`v3_ascent_tables`, written from data/ by
//! tests/checkpoints/C112_sim_step.rs), so that the simulator needs no files.

use super::v3_ascent_tables as input;
use crate::aero::table::CoeffTable;
use crate::check::InputError;
use crate::env::dispersion::{AtmosphereConfig, TrueAtmosphere};
use crate::env::earth::{Geodetic, WGS84_A};
use crate::env::flight::FlightEnvironment;
use crate::env::nrlmsise00::SpaceWeather;
use crate::env::sounding::{FlightProfile, MoistProfile, ProfileLevel};
use crate::env::wind::{Era5Level, ERA5T_FLAG};
use crate::mission::ascent::{Ascent, Stage};
use crate::gnc::ascent::{Target, Vehicle};
use crate::mission::booster::{BoosterFlight, Masses, ShipStart};
use crate::mission::programme::{LowSpeed, Programme, ThrottleLaw};
use crate::raptor::l0::L0Table;

/// Text for README, page and reports, next to `booster::ATTITUDE_FLAG`.
pub const INPUT_FLAGS: &str = "【類比】俯仰、加速度平台、關機速度與熱分離間隔取自 Flight 7（V2），軸向力與底部壓力取自 Saturn V；【simulated】Raptor 3 推力、助推器乾重；【unofficial】Pad 2 座標、發射方位；假設推進劑加滿";

/// The two ends of the possible Ship dry mass [kg]: six engines (C49) and the
/// largest that still reaches orbit from this flight's hot staging. Not estimates.
pub const SHIP_DRY_MASS_RANGE: [f64; 2] = input::SHIP_DRY_MASS_RANGE;

/// Dry mass [kg] of DLR's model of the V2 Ship: an analog case between the two
/// ends, not an estimate of the V3 Ship.
pub const ANALOG_SHIP_DRY_MASS: f64 = input::ANALOG_SHIP_DRY_MASS;

/// Time between two solutions of the Ship's guidance [s] (C49 shows 0.5 to 2 s
/// converged).
pub const GUIDANCE_CYCLE: f64 = 1.0;

/// The range for one throttle scenario of `try_booster_flight`: its own upper
/// end, so that the flight at that end does reach orbit (ruling 29 section 3).
pub fn ship_dry_mass_range(hold: bool) -> [f64; 2] {
    [SHIP_DRY_MASS_RANGE[0], input::LARGEST_SHIP_DRY_MASS[usize::from(!hold)]]
}

fn line(x: &[f64], y: &[f64]) -> CoeffTable {
    CoeffTable::new(vec![x.to_vec()], y.to_vec())
}

fn try_environment() -> Result<FlightEnvironment, InputError> {
    let (f107a, f107, ap) = input::SPACE_WEATHER;
    let (iyd, sec) = input::LIFTOFF_DAY;
    let cfg = AtmosphereConfig { space_weather: SpaceWeather { iyd, sec, f107a, f107, ap: [ap; 7] }, glat_deg: input::SITE_DEG[0], glong_deg: input::SITE_DEG[1] };
    let levels = input::AIR.iter().map(|&[p_pa, zh_m, t_k, _]| ProfileLevel { p_pa, zh_m, t_k }).collect();
    let profile = MoistProfile {
        profile: FlightProfile { levels, band_m: input::FAIRING_M[0], below_lowest_m: input::FAIRING_M[1], flag: ERA5T_FLAG },
        mixing_ratio: input::AIR.iter().map(|l| l[3]).collect(),
    };
    let wind = input::WIND.iter().map(|&[zh_m, u, v]| Era5Level { zh_m, u, v }).collect();
    FlightEnvironment::try_new(TrueAtmosphere { cfg, density_sigmas: 0.0, rows: Vec::new() }, profile, wind, ERA5T_FLAG, input::UNDULATION_M)
}

/// The flight on Pad 2 at T−60 s. `ship_dry` [kg] is not public and has no
/// default. `hold` selects the main throttle scenario (Flight 7's acceleration
/// plateau); otherwise full throttle, the upper scenario (ruling 28 section 5).
pub fn try_booster_flight(ship_dry: Option<f64>, hold: bool, dt: f64) -> Result<BoosterFlight, InputError> {
    let stage = Stage {
        engine: L0Table { throttle: input::THROTTLE.to_vec(), thrust_vac: input::THRUST_VAC.to_vec(), mdot: input::MASS_FLOW.to_vec(), exit_area: input::EXIT_AREA },
        reference_area: input::REFERENCE_AREA,
        axial_coefficient: line(&input::AXIAL_MACH, &input::AXIAL_COEFFICIENT),
        base_force: line(&input::BASE_HEIGHT, &input::BASE_FORCE),
    };
    let programme = Programme {
        pitch: line(&input::PITCH_SPEED, &input::PITCH_ANGLE),
        low_speed: LowSpeed::Linear,
        azimuth: input::AZIMUTH,
        throttle: if hold { ThrottleLaw::HoldAcceleration(input::HELD_ACCELERATION) } else { ThrottleLaw::Full },
        tower_clear_height: input::TOWER_HEIGHT,
        meco_speed: input::CUTOFF_SPEED,
        engines_after_meco: input::ENGINES_AFTER_CUTOFF,
        meco_to_staging: input::CUTOFF_TO_STAGING,
    };
    let [lat, lon, h] = input::PAD;
    let masses = Masses { booster_dry: input::BOOSTER_DRY, booster_propellant: input::BOOSTER_PROPELLANT, ship_propellant: input::SHIP_PROPELLANT, ship_dry };
    let [r_apogee, r_perigee, inclination, cutoff_height] = input::SHIP_TARGET;
    let ship = ShipStart {
        target: Target { r_apogee, r_perigee, inclination, r_cutoff: WGS84_A + cutoff_height },
        cutoff_height,
        engines: Vehicle { thrust: input::SHIP_ENGINES[0], mdot: input::SHIP_ENGINES[1] },
        engine_count: input::SHIP_ENGINE_COUNT,
        prediction_step: input::GUIDANCE_STEP,
    };
    BoosterFlight::try_new(Ascent::new(try_environment()?, stage, input::LIFTOFF_JD_UT1), programme, input::ENGINE_COUNT, Geodetic { lat, lon, h }, &masses, ship, input::START, dt)
}
