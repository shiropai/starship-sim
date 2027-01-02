//! C105: the air of one flight, in one place for the simulation loop (C112).
//!
//! `FlightEnvironment` joins the parts built earlier: the flight-day moist
//! profile faired into NRLMSISE-00 for the flight's own space weather
//! (`sounding`, D-86, D-105) and the flight-day ERA5 mean wind (`wind`, D-85).
//! It adds no physics to them. New here is the velocity of a vehicle relative
//! to the air: the air turns with the Earth and moves with the wind, so in
//! ECI (x axis at the CIO, `earth::eci_to_ecef`)
//!
//!   v_air = ω × r + R(ECEF→ECI) · (E u + N v + gust),  v_rel = v − v_air,
//!
//! with E, N, U the local east, north and up unit vectors at the geodetic
//! position 【推導: kinematics of a frame turning at the constant ω】.
//!
//! Limits, stated and not corrected:
//!  - Heights. The air's heights are above the geoid, the vehicle's height is
//!    above the WGS84 ellipsoid: h_air = h − N, with N the EGM2008 geoid
//!    undulation of the launch site, one value for the whole flight
//!    (supervisor review 2026-12-22-b § 16).
//!  - The profile of the launch site is used wherever the vehicle is.
//!  - Mean wind has no vertical component (ERA5 u and v only). Above the ERA5
//!    top (about 77 km with the model levels) the mean wind is 0 with `wind::NO_DATA_FLAG`.
//!  - Pressure (engine back pressure) and speed of sound come from the
//!    temperature and density of the same point with the ideal-gas law and the
//!    virtual temperature, so they agree with them; at the profile's levels
//!    this gives back the stored pressure. Where the air is NRLMSISE-00 the
//!    sea-level molar mass M₀ is kept; above 86 km the true one is smaller,
//!    but the pressure there is below 0.4 Pa (US1976, 86 km). The ratio of
//!    specific heats is that of dry air (US1976 Table 2).
//!  - Gusts are the caller's: a turbulence state advances once per step, not
//!    in every integrator stage.

use crate::check::{finite, finite_all, finite_result, InputError};
use crate::env::dispersion::TrueAtmosphere;
use crate::env::earth::{ecef_to_eci, ecef_to_geodetic, eci_to_ecef, enu_to_ecef, Geodetic, WGS84_OMEGA};
use crate::env::sounding::{check_moist_profile, moist_profile_at, virtual_temperature, MoistProfile, TruthPoint};
use crate::env::us1976;
use crate::env::wind::{try_flight_day_mean_wind, Era5Level, MeanWind};
use crate::gnc::entry::DensityModel;
use nalgebra::Vector3;

/// Truth atmosphere and mean wind of one flight.
#[derive(Clone, Debug)]
pub struct FlightEnvironment {
    atmosphere: TrueAtmosphere,
    profile: MoistProfile,
    wind: Vec<Era5Level>,
    wind_flag: &'static str,
    undulation_m: f64,
}

/// The air at one height: temperature and density with the flag of their
/// source, the pressure [Pa] and speed of sound [m/s] that belong to them, and
/// the mean wind with its own flag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirPoint {
    /// Height above the geoid [m].
    pub height: f64,
    pub air: TruthPoint,
    pub pressure: f64,
    pub speed_of_sound: f64,
    pub wind: MeanWind,
}

/// The air at the vehicle and the vehicle's velocity relative to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AirRelative {
    pub position: Geodetic,
    pub at: AirPoint,
    /// Velocity relative to the air, ECI axes [m/s].
    pub velocity_eci: Vector3<f64>,
}

impl AirRelative {
    /// Dynamic pressure ½ ρ v² [Pa] at the airspeed.
    pub fn dynamic_pressure(&self) -> f64 {
        0.5 * self.at.air.density * self.velocity_eci.norm_squared()
    }
}

impl FlightEnvironment {
    /// Checks the profile and the wind levels; the wind levels are those of
    /// `wind::try_with_surface_wind`. `undulation_m` is the height of the
    /// geoid above the ellipsoid at the site [m] (negative at Starbase).
    pub fn try_new(atmosphere: TrueAtmosphere, profile: MoistProfile, wind: Vec<Era5Level>, wind_flag: &'static str, undulation_m: f64) -> Result<Self, InputError> {
        check_moist_profile(&profile)?;
        finite("undulation_m", undulation_m)?;
        try_flight_day_mean_wind(&wind, wind_flag, 0.0, atmosphere.latitude())?;
        let env = Self { atmosphere, profile, wind, wind_flag, undulation_m };
        env.try_at(0.0)?;
        Ok(env)
    }

    /// The air and the mean wind at height `z` [m] above the geoid.
    pub fn try_at(&self, z: f64) -> Result<AirPoint, InputError> {
        let air = self.atmosphere.try_at_moist_profile(&self.profile, z)?;
        let mixing_ratio = moist_profile_at(&self.profile, z, self.atmosphere.latitude()).map_or(0.0, |(_, _, w)| w);
        let t_v = virtual_temperature(air.temperature, mixing_ratio);
        let pressure = air.density * us1976::R_STAR * t_v / us1976::m0();
        let wind = try_flight_day_mean_wind(&self.wind, self.wind_flag, z, self.atmosphere.latitude())?;
        Ok(AirPoint { height: z, air, pressure, speed_of_sound: us1976::speed_of_sound(t_v), wind })
    }

    /// The air at ECI position `r` [m] and the velocity of a vehicle moving
    /// at `v` [m/s, ECI] relative to it, at Earth Rotation Angle `era` [rad].
    /// `gust_enu` [m/s] is added to the mean wind (east, north, up).
    pub fn try_relative(&self, r: &Vector3<f64>, v: &Vector3<f64>, era: f64, gust_enu: &Vector3<f64>) -> Result<AirRelative, InputError> {
        finite_all("r", r.iter())?;
        finite_all("v", v.iter())?;
        finite_all("gust_enu", gust_enu.iter())?;
        finite("era", era)?;
        let position = ecef_to_geodetic(&eci_to_ecef(r, era)?)?;
        let at = self.try_at(position.h - self.undulation_m)?;
        let wind_enu = Vector3::new(at.wind.u, at.wind.v, 0.0) + gust_enu;
        let wind_eci = ecef_to_eci(&(enu_to_ecef(&position) * wind_enu), era)?;
        let rotation = Vector3::new(0.0, 0.0, WGS84_OMEGA).cross(r);
        let velocity_eci = v - rotation - wind_eci;
        finite_result("velocity_eci", velocity_eci.iter())?;
        Ok(AirRelative { position, at, velocity_eci })
    }
}

impl DensityModel for FlightEnvironment {
    fn try_density(&self, h: f64) -> Result<f64, InputError> {
        self.try_at(h).map(|a| a.air.density)
    }
}
