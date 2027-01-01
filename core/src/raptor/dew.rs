//! Whether water condenses in a preburner or at the outlet of its turbine (ruling 141,
//! section 3). The steady tables hold gas only, so a solution with a place below the dew
//! point is outside what the model can describe; it is marked, not refused, because the
//! flight needs 40 % throttle.
//!
//! Vapour pressure: W. Wagner, A. Pruss, J. Phys. Chem. Ref. Data 22, 783 (1993), eq. (1),
//! the release of IAPWS on the saturated states (SR1-86(1992)). The paper was not opened
//! here; the numbers give CoolProp's pressure within 0.01 % from 274 to 646 K. Ideal gas: what 300 bar of
//! oxygen adds to the vapour pressure (about 17 %) is left out.

const TC: f64 = 647.096;
const PC: f64 = 22.064e6;
const A: [(f64, f64); 6] = [(-7.85951783, 1.0), (1.84408259, 1.5), (-11.7866497, 3.0), (22.6807411, 3.5), (-15.9618719, 4.0), (1.80122502, 7.5)];
/// Moles per kilogram of methane and of oxygen.
const MOL_CH4: f64 = 1.0 / 0.016043;
const MOL_O2: f64 = 1.0 / 0.031998;

/// Shown with a solution that has such a place.
pub const WATER_CONDENSES: &str = "水會凝結，只算氣體，超出模型有效範圍";

/// Saturation pressure of water [Pa]; None above the critical temperature, where no
/// liquid forms.
fn saturation_pressure(t: f64) -> Option<f64> {
    (t < TC).then(|| {
        let x = 1.0 - t / TC;
        PC * crate::math::exp(TC / t * A.iter().map(|(a, n)| a * crate::math::pow(x, *n)).sum::<f64>())
    })
}

/// Mole fraction of water. Much oxygen: all methane burns to CO2 and H2O. Little oxygen:
/// at most this much, all of it bound in water; the real share is lower.
fn water(of: f64) -> f64 {
    let (fuel, ox) = (MOL_CH4 / (1.0 + of), MOL_O2 * of / (1.0 + of));
    (2.0 * fuel).min(2.0 * ox) / (fuel + ox)
}

pub(crate) fn below(of: f64, p: f64, t: f64) -> bool {
    saturation_pressure(t).is_some_and(|sat| water(of) * p > sat)
}
