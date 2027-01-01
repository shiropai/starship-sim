// Flights, all seen before, that are flown again whenever the program changes and the
// guidance must not: other mathematical functions, another place, other memory (review
// 2027-01-02-h, section 1). Never evidence.
#![allow(dead_code)]

use super::entry_closed_batch::{after_ruling_127, changing_for_faults, Listed};
use super::entry_closed_cases::ClosedWorld;
use std::collections::BTreeSet;

/// The 24 of batch 5 that did not arrive (ruling 155).
const MISSED: [(&str, &[usize]); 6] = [
    ("new: table", &[445, 544]),
    ("new: more of the product", &[701]),
    ("new: opposite", &[2273]),
    ("new: more opposite of the product", &[1809]),
    ("new: changes with Mach", &[2844, 2857, 2900, 2913, 2941, 2956, 2984, 3697, 3740, 4048, 4089, 4145, 4440, 4649, 4748, 4789, 4944]),
    ("new: changes with the angle", &[5033, 5054]),
];
/// Of those that did, the 30 that ended nearest to the allowed distance.
const NEAREST: [(&str, &[usize]); 6] = [
    ("new: more opposite of the product", &[1857, 1869, 2268, 2277, 2352]),
    ("new: opposite", &[1856, 1877, 1973, 2213, 2249]),
    ("new: changes with Mach", &[2997, 3501, 3712, 3753, 3781, 3893, 4104, 4188, 4901, 4957]),
    ("new: more of the product", &[316, 349, 657, 1284]),
    ("new: changes with the angle", &[5063, 5066]),
    ("new: table", &[236, 368, 1072, 1413]),
];
/// Of batch 6: the 16 that were flown on two kinds of processor, and the one that ends in an error.
const REPORTED: [(&str, &[usize]); 8] = [
    ("new: drift never corrected", &[5, 1072, 2072]),
    ("new: 0.4 deg at the entry", &[423, 1490, 2414]),
    ("new: no outage", &[841, 1883]),
    ("new: no fix from 81.4 to 21.3 km", &[192, 1259, 2225]),
    ("new: without the trim", &[610, 1677, 2567]),
    ("new: less density, learned the old way", &[272]),
    ("new: more density, learned the old way", &[976]),
    ("new: more density", &[624]),
];
/// Cases for finding faults, whose coefficients change on the way (ruling 149).
const FOR_FAULTS: &str = "for faults";

fn wanted() -> BTreeSet<(&'static str, usize)> {
    [&MISSED[..], &NEAREST, &REPORTED].concat().into_iter().flat_map(|(set, numbers)| numbers.iter().map(move |n| (set, *n))).collect()
}

/// Every one of the lists above, in the order of the batches, and the cases for faults.
pub fn flights(w: &ClosedWorld) -> Vec<Listed> {
    let wanted = wanted();
    let listed: Vec<Listed> = after_ruling_127(w).concat().into_iter().filter(|(set, c)| wanted.contains(&(set.as_str(), c.number))).collect();
    assert_eq!(listed.len(), wanted.len(), "a flight that no batch has");
    listed.into_iter().chain(changing_for_faults(w).into_iter().map(|c| (FOR_FAULTS.to_string(), c))).collect()
}
