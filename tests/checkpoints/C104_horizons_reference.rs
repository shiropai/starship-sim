//! C104 (D-01) — Reference Sun and Moon positions from JPL Horizons, for the
//! "Sun/Moon direction within 0.1°" pass condition of Duet.md D-01.
//! This file holds data only; the C104 tests that use it come later
//! (draft: see the PR description for the open questions).
//!
//! Source: NASA/JPL Horizons System, API https://ssd.jpl.nasa.gov/api/horizons.api,
//! queried 2026-12-11. Ephemeris DE441. Geometric cartesian states, frame
//! ICRF, centre Earth body centre (500@399), time scale TDB, units km.
//! Query parameters (identical for both bodies except COMMAND):
//!   format=text, COMMAND=10 (Sun) / 301 (Moon), EPHEM_TYPE=VECTORS,
//!   CENTER=500@399, REF_PLANE=FRAME, START_TIME=2026-01-01,
//!   STOP_TIME=2026-12-31, STEP_SIZE=73d, VEC_TABLE=1
//! The rows below are copied from the returned $$SOE … $$EOE block.
//! 【推導】 The text was read through a web-fetch tool, not saved byte for
//! byte; the reviewer can re-run the query above to confirm every digit.

/// (Julian date TDB, x, y, z) in km, geocentric ICRF.
pub type Row = (f64, f64, f64, f64);

pub const SUN: [Row; 5] = [
    (2461041.5, 2.607213844816194E+07, -1.328317036500193E+08, -5.757989896221673E+07), // 2026-Jan-01
    (2461114.5, 1.479524315924324E+08, -1.415499541721512E+07, -6.137098555165317E+06), // 2026-Mar-15
    (2461187.5, 6.314370858974213E+07, 1.264071074064097E+08, 5.479447486412778E+07),   // 2026-May-27
    (2461260.5, -1.074940496043280E+08, 9.820880167379835E+07, 4.257285644627348E+07),  // 2026-Aug-08
    (2461333.5, -1.336278200946106E+08, -6.045252311549924E+07, -2.620424348127617E+07), // 2026-Oct-20
];

pub const MOON: [Row; 5] = [
    (2461041.5, 1.443257274919273E+05, 2.895841575449329E+05, 1.601589230016842E+05),   // 2026-Jan-01
    (2461114.5, 2.203867294272192E+05, -2.893987195392976E+05, -1.476922204889116E+05), // 2026-Mar-15
    (2461187.5, -3.794195923893870E+05, -9.670766173398095E+04, -6.767185481184493E+04), // 2026-May-27
    (2461260.5, 1.231414693789376E+05, 3.026175635253571E+05, 1.672303587917380E+05),   // 2026-Aug-08
    (2461333.5, 2.605444605364154E+05, -2.727210472010153E+05, -1.294773403591047E+05), // 2026-Oct-20
];
