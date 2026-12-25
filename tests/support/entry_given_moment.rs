// Moment of the body about the centre of mass (C136 part 1, method, section 5):
// what the flaps would have to balance. Positive nose up.
#![allow(dead_code)]

use starship_core::aero::table::CoeffTable;

/// M ÷ (q S) [m]: x from the engine end, z towards the leeward side; the axial
/// force points to the engine end.
pub fn moment(cn: f64, ca: f64, centre_of_pressure: f64, x: f64, z: f64) -> f64 {
    cn * (centre_of_pressure - x) - ca * z
}

/// Least and most over every pairing of the ends given.
pub fn range(cn: [f64; 2], ca: [f64; 2], centre: [f64; 2], x: [f64; 2], z: [f64; 2]) -> [f64; 2] {
    let mut out = [f64::INFINITY, f64::NEG_INFINITY];
    for i in 0..32usize {
        let pick = |v: [f64; 2], bit: usize| v[(i >> bit) & 1];
        let m = moment(pick(cn, 0), pick(ca, 1), pick(centre, 2), pick(x, 3), pick(z, 4));
        out = [out[0].min(m), out[1].max(m)];
    }
    out
}

/// Centre of pressure of part 2a [m from the engine end], both ends of its shift
/// (ruling 53): `length` − (x from the nose), x = length − C_m·length ÷ C_N since
/// the table's moment is about the base.
pub fn fast_centre(cn: f64, cm: f64, length: f64, shift: [f64; 2]) -> [f64; 2] {
    let plain = cm * length / cn;
    // a shift is calculated less measured, from the nose, in lengths
    [plain + shift[0] * length, plain + shift[1] * length]
}

/// Value of a one-column table inside its range.
pub fn at(table: &CoeffTable, x: f64) -> f64 {
    table.eval(&[x]).expect("inside the table")
}
