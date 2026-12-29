//! NRLMSISE-00 empirical atmosphere (Picone, Hedin & Drob, NRL, 2001), spec §3.4.
//!
//! Line-by-line port of the official Fortran `nrlmsise00_sub.for` (subroutines
//! GTD7, GTS7, GLOBE7, GLOB7S, TSELEC, DENSU, DENSM, SPLINE, SPLINT, SPLINI,
//! DNET, CCOR, CCOR2, SCALH, GLATF), distributed by NRL and mirrored at
//! https://spdf.gsfc.nasa.gov/pub/models/old_nonpublic/old_models_from_nssdc/atmospheric/msis/nrlmsise00/
//! Coefficients are generated from the Fortran BLOCK DATA (see `data.rs`).
//!
//! Differences from the Fortran, none of which change results for a single call:
//! * f64 instead of REAL*4.
//! * No SAVE/COMMON caching: every call recomputes from its inputs (the
//!   Fortran only skips work when inputs are unchanged). The one piece of
//!   cross-call state that does matter inside a call — APT(1) in COMMON/LPOLY,
//!   which GLOB7S reads from the most recent GLOBE7 — is kept in `Lpoly` and
//!   updated in the same order as the Fortran.
//! * Units: CGS like the Fortran default (cm⁻³, g/cm³, K); see `Output::si`.
//! * Transcendentals go through `crate::math` (libm) for determinism.

mod data;

use crate::math::{cos, exp, ln, pow, sin};
use data::{PARM7, PAVGM, PDM, PTM};
use crate::check::{finite, finite_all, InputError};

const DGTR: f64 = 1.74533e-2;
const DR: f64 = 1.72142e-2;
const HR: f64 = 0.2618;
const SR: f64 = 7.2722e-5;
const RGAS: f64 = 831.4;

// Offsets into COMMON/PARM7 (column-major, Fortran order).
const OFF_PT: usize = 0;
const OFF_PD: usize = 150;
const OFF_PS: usize = 1500;
const OFF_PDL: usize = 1650;
const OFF_PTL: usize = 1700;
const OFF_PMA: usize = 2100;

fn pt() -> &'static [f64] {
    &PARM7[OFF_PT..OFF_PT + 150]
}
fn pd(j: usize) -> &'static [f64] {
    let o = OFF_PD + (j - 1) * 150;
    &PARM7[o..o + 150]
}
fn ps() -> &'static [f64] {
    &PARM7[OFF_PS..OFF_PS + 150]
}
fn pdl(i: usize, j: usize) -> f64 {
    PARM7[OFF_PDL + (j - 1) * 25 + (i - 1)]
}
fn ptl(k: usize) -> &'static [f64] {
    let o = OFF_PTL + (k - 1) * 100;
    &PARM7[o..o + 100]
}
fn pma(k: usize) -> &'static [f64] {
    let o = OFF_PMA + (k - 1) * 100;
    &PARM7[o..o + 100]
}
fn ptm(i: usize) -> f64 {
    PTM[i - 1]
}
fn pdm(i: usize, j: usize) -> f64 {
    PDM[(j - 1) * 10 + (i - 1)]
}
fn pavgm(i: usize) -> f64 {
    PAVGM[i - 1]
}

/// Model switches (TSELEC). Index 1..=25 as in the Fortran documentation.
#[derive(Clone, Copy, Debug)]
pub struct Switches {
    sw: [f64; 25],
    swc: [f64; 25],
}

impl Switches {
    /// TSELEC(SV): 0 = off, 1 = on, 2 = main effects off but cross terms on,
    /// −1 for switch 9 selects the 3-hour Ap history array.
    pub(crate) fn from_sv(sv: &[f64; 25]) -> Self {
        let mut sw = [0.0; 25];
        let mut swc = [0.0; 25];
        for i in 0..25 {
            sw[i] = sv[i] % 2.0; // AMOD keeps the sign of the dividend, like Rust %
            swc[i] = if sv[i].abs() == 1.0 || sv[i].abs() == 2.0 { 1.0 } else { 0.0 };
        }
        Self { sw, swc }
    }
    fn sw(&self, i: usize) -> f64 {
        self.sw[i - 1]
    }
    fn swc(&self, i: usize) -> f64 {
        self.swc[i - 1]
    }
}

impl Default for Switches {
    fn default() -> Self {
        Self::from_sv(&[1.0; 25])
    }
}

/// Inputs of GTD7.
#[derive(Clone, Copy, Debug)]
pub struct Input {
    /// Year and day as YYDDD (year ignored by the model).
    pub iyd: i32,
    /// Universal time [s].
    pub sec: f64,
    /// Altitude [km].
    pub alt: f64,
    /// Geodetic latitude [deg].
    pub glat: f64,
    /// Geodetic longitude [deg].
    pub glong: f64,
    /// Local apparent solar time [h].
    pub stl: f64,
    /// 81-day average F10.7.
    pub f107a: f64,
    /// Previous-day F10.7.
    pub f107: f64,
    /// AP(1) = daily Ap; AP(2..7) = 3-hour history used when switch 9 = −1.
    pub ap: [f64; 7],
}

/// Day inputs of GTD7 that come from the run's settings rather than from the
/// trajectory (C105, Duet D-16): date, universal time and solar and magnetic
/// activity. Nothing here has a default; the caller reads them from its
/// configuration (for example `data/entry.yaml` `space_weather`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpaceWeather {
    /// Year and day as YYDDD (year ignored by the model).
    pub iyd: i32,
    /// Universal time [s].
    pub sec: f64,
    /// 81-day average F10.7.
    pub f107a: f64,
    /// Previous-day F10.7.
    pub f107: f64,
    /// AP(1) = daily Ap; AP(2..7) = 3-hour history used when switch 9 = −1.
    pub ap: [f64; 7],
}

impl Input {
    /// GTD7 input at altitude `alt_km` above (`glat`, `glong`) [deg] for the
    /// given day inputs. Local apparent solar time is STL = SEC/3600 +
    /// GLONG/15, the consistent value the Fortran header asks for (GTD7
    /// header, "NOTES ON INPUT VARIABLES", lines 61–68 of nrlmsise00_sub.for).
    pub fn from_space_weather(sw: &SpaceWeather, alt_km: f64, glat: f64, glong: f64) -> Input {
        Input { iyd: sw.iyd, sec: sw.sec, alt: alt_km, glat, glong, stl: sw.sec / 3600.0 + glong / 15.0, f107a: sw.f107a, f107: sw.f107, ap: sw.ap }
    }
}

/// Outputs of GTD7 in the Fortran's default CGS units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Output {
    /// D(1..9): He, O, N2, O2, Ar [cm⁻³], total mass density [g/cm³],
    /// H, N, anomalous O [cm⁻³].
    pub d: [f64; 9],
    /// T(1) exospheric temperature, T(2) temperature at altitude [K].
    pub t: [f64; 2],
}

impl Output {
    /// Total mass density [kg/m³].
    pub fn density_si(&self) -> f64 {
        self.d[5] * 1000.0
    }
    pub fn temperature(&self) -> f64 {
        self.t[1]
    }
}

/// COMMON/LPOLY: Legendre polynomials and time terms shared by GLOBE7 → GLOB7S.
#[derive(Clone, Copy, Debug, Default)]
struct Lpoly {
    plg: [[f64; 4]; 9],
    ctloc: f64,
    stloc: f64,
    c2tloc: f64,
    s2tloc: f64,
    c3tloc: f64,
    s3tloc: f64,
    day: f64,
    dfa: f64,
    apdf: f64,
    apt1: f64,
    xlong: f64,
}

impl Lpoly {
    fn p(&self, i: usize, j: usize) -> f64 {
        self.plg[i - 1][j - 1]
    }
}

/// Per-call state that the Fortran keeps in COMMON blocks.
struct State {
    sw: Switches,
    lp: Lpoly,
    gsurf: f64,
    re: f64,
    tn1: [f64; 5],
    tgn1: [f64; 2],
    tn2: [f64; 4],
    tgn2: [f64; 2],
    tn3: [f64; 5],
    tgn3: [f64; 2],
    dm28: f64,
}

/// GTD7: neutral densities and temperature (MASS = 48, all species).
pub(crate) fn gtd7(input: &Input, sw: &Switches) -> Output {
    let mut st = State {
        sw: *sw,
        lp: Lpoly::default(),
        gsurf: 0.0,
        re: 0.0,
        tn1: [0.0; 5],
        tgn1: [0.0; 2],
        tn2: [0.0; 4],
        tgn2: [0.0; 2],
        tn3: [0.0; 5],
        tgn3: [0.0; 2],
        dm28: 0.0,
    };
    gtd7_impl(input, 48, &mut st)
}

// ---- C113 part 2 (Duet D-08): checked entry points --------------------------
// Same `try_*` pattern as D-06; error type is the crate's existing
// `InputError` (crate::check), see us1976.rs.
//
// What is checked, and on what basis. Source: the official Fortran
// nrlmsise00_sub.for, header of SUBROUTINE GTD7 (NRL; NASA SPDF mirror
// https://spdf.gsfc.nasa.gov/pub/models/old_nonpublic/old_models_from_nssdc/atmospheric/msis/nrlmsise00/nrlmsise00_sub.for,
// 108 293 bytes, SHA-256 5fc43b10dbd88bdbfbb7c3cf49b9a10ce1016f6183fd3b7396205d43d4ae9f0e,
// read 2026-12-11):
// * the day of year DDD = IYD mod 1000 is 1 … 366: header line 37, "IYD -
//   YEAR AND DAY AS YYDDD (day of year from 1 to 365 (or 366))"; GLOBE7
//   takes DAY = YRD − INT(YRD/1000)·1000, the same as `iyd % 1000` here;
// * every real input (SEC, ALT, GLAT, GLONG, STL, F107A, F107, AP(1..7)) and
//   every switch value is finite: the Fortran has no use for NaN or ±∞ and
//   they propagate into every output;
// * |GLAT| ≤ 90°: the definition of geodetic latitude 【推導】 (the header,
//   line 41, only says "GEODETIC LATITUDE(DEG)");
// * every output (D(1..9), T(1..2)) is finite: an input that is finite but
//   drives the model to overflow is refused, not returned as NaN or ∞.
// The header gives no numeric range for ALT ("from the surface to lower
// exosphere", lines 6–7), F10.7 or Ap (lines 44–56; lines 76–78 only advise
// F107 = F107A = 150 and AP = 4 below 80 km). So beyond finiteness nothing
// else is refused here, and nothing is guessed.

impl Switches {
    /// Checked `from_sv`: every switch value must be finite.
    pub fn try_from_sv(sv: &[f64; 25]) -> Result<Self, InputError> {
        finite_all("sv", sv.iter())?;
        Ok(Self::from_sv(sv))
    }
}

/// Checked `gtd7`; see the list above. Legal results are those of `gtd7`.
pub fn try_gtd7(input: &Input, sw: &Switches) -> Result<Output, InputError> {
    if !(1..=366).contains(&(input.iyd % 1000)) {
        return Err(InputError::OutOfDomain("iyd"));
    }
    finite("sec", input.sec)?;
    finite("alt", input.alt)?;
    finite("glat", input.glat)?;
    finite("glong", input.glong)?;
    finite("stl", input.stl)?;
    finite("f107a", input.f107a)?;
    finite("f107", input.f107)?;
    finite_all("ap", input.ap.iter())?;
    finite_all("switches", sw.sw.iter().chain(sw.swc.iter()))?;
    if !(input.glat.abs() <= 90.0) {
        return Err(InputError::OutOfDomain("glat"));
    }
    let out = gtd7(input, sw);
    if out.d.iter().chain(out.t.iter()).all(|x| x.is_finite()) { Ok(out) } else { Err(InputError::NonFiniteResult("gtd7")) }
}

const ZN3: [f64; 5] = [32.5, 20.0, 15.0, 10.0, 0.0];
const ZN2: [f64; 4] = [72.5, 55.0, 45.0, 32.5];
const ZMIX: f64 = 62.5;

fn gtd7_impl(inp: &Input, mass: i32, st: &mut State) -> Output {
    let mut d = [0.0; 9];
    let mut t = [0.0; 2];

    let xlat = if st.sw.sw(2) == 0.0 { 45.0 } else { inp.glat };
    let (gv, reff) = glatf(xlat);
    st.gsurf = gv;
    st.re = reff;

    let xmm = pdm(5, 3);
    let altt = inp.alt.max(ZN2[0]);
    let mut mss = mass;
    if inp.alt < ZMIX && mass > 0 {
        mss = 28;
    }
    let mut ginp = *inp;
    ginp.alt = altt;
    let (ds, ts) = gts7(&ginp, mss, st);
    let dm28m = st.dm28;
    t[0] = ts[0];
    t[1] = ts[1];
    if inp.alt >= ZN2[0] {
        d = ds;
        return Output { d, t };
    }

    // Lower mesosphere / upper stratosphere nodes.
    let sw20 = st.sw.sw(20);
    let sw22 = st.sw.sw(22);
    st.tgn2[0] = st.tgn1[1];
    st.tn2[0] = st.tn1[4];
    st.tn2[1] = pma(1)[0] * pavgm(1) / (1.0 - sw20 * glob7s(pma(1), st));
    st.tn2[2] = pma(2)[0] * pavgm(2) / (1.0 - sw20 * glob7s(pma(2), st));
    st.tn2[3] = pma(3)[0] * pavgm(3) / (1.0 - sw20 * sw22 * glob7s(pma(3), st));
    st.tgn2[1] = pavgm(9) * pma(10)[0] * (1.0 + sw20 * sw22 * glob7s(pma(10), st)) * st.tn2[3] * st.tn2[3]
        / pow(pma(3)[0] * pavgm(3), 2.0);
    st.tn3[0] = st.tn2[3];
    // Fortran uses ALT < ZN3(1) and leaves the nodes stale at exactly 32.5 km;
    // computing them at <= is identical everywhere else and avoids that edge.
    if inp.alt <= ZN3[0] {
        // Lower stratosphere and troposphere nodes.
        st.tgn3[0] = st.tgn2[1];
        st.tn3[1] = pma(4)[0] * pavgm(4) / (1.0 - sw22 * glob7s(pma(4), st));
        st.tn3[2] = pma(5)[0] * pavgm(5) / (1.0 - sw22 * glob7s(pma(5), st));
        st.tn3[3] = pma(6)[0] * pavgm(6) / (1.0 - sw22 * glob7s(pma(6), st));
        st.tn3[4] = pma(7)[0] * pavgm(7) / (1.0 - sw22 * glob7s(pma(7), st));
        st.tgn3[1] = pma(8)[0] * pavgm(8) * (1.0 + sw22 * glob7s(pma(8), st)) * st.tn3[4] * st.tn3[4]
            / pow(pma(7)[0] * pavgm(7), 2.0);
    }
    if mass == 0 {
        let (_, tz) = densm(inp.alt, 1.0, 0.0, &ZN3, &st.tn3, &st.tgn3, &ZN2, &st.tn2, &st.tgn2, st.gsurf, st.re);
        t[1] = tz;
        return Output { d, t };
    }
    // Linear transition to full mixing below ZN2(1).
    let dmc = if inp.alt > ZMIX { 1.0 - (ZN2[0] - inp.alt) / (ZN2[0] - ZMIX) } else { 0.0 };
    let dz28 = ds[2];
    // N2
    let dmr = ds[2] / dm28m - 1.0;
    let (d3, tz) = densm(inp.alt, dm28m, xmm, &ZN3, &st.tn3, &st.tgn3, &ZN2, &st.tn2, &st.tgn2, st.gsurf, st.re);
    d[2] = d3 * (1.0 + dmr * dmc);
    // He
    if mass == 4 || mass == 48 {
        let dmr = ds[0] / (dz28 * pdm(2, 1)) - 1.0;
        d[0] = d[2] * pdm(2, 1) * (1.0 + dmr * dmc);
    }
    // O and anomalous O are zero here.
    // O2
    if mass == 32 || mass == 48 {
        let dmr = ds[3] / (dz28 * pdm(2, 4)) - 1.0;
        d[3] = d[2] * pdm(2, 4) * (1.0 + dmr * dmc);
    }
    // Ar
    if mass == 40 || mass == 48 {
        let dmr = ds[4] / (dz28 * pdm(2, 5)) - 1.0;
        d[4] = d[2] * pdm(2, 5) * (1.0 + dmr * dmc);
    }
    // H and N are zero here.
    if mass == 48 {
        d[5] = 1.66e-24 * (4.0 * d[0] + 16.0 * d[1] + 28.0 * d[2] + 32.0 * d[3] + 40.0 * d[4] + d[6] + 14.0 * d[7]);
    }
    t[1] = tz;
    Output { d, t }
}

/// GLATF: latitude-dependent surface gravity [cm/s²] and effective radius [km].
fn glatf(lat: f64) -> (f64, f64) {
    let c2 = cos(2.0 * DGTR * lat);
    let gv = 980.616 * (1.0 - 0.0026373 * c2);
    let reff = 2.0 * gv / (3.085462e-6 + 2.27e-9 * c2) * 1.0e-5;
    (gv, reff)
}

const MT: [i32; 11] = [48, 0, 4, 16, 28, 32, 40, 1, 49, 14, 17];
const ALTL: [f64; 8] = [200.0, 300.0, 160.0, 250.0, 240.0, 450.0, 320.0, 450.0];
const ALPHA: [f64; 9] = [-0.38, 0.0, 0.0, 0.0, 0.17, 0.0, -0.38, 0.0, 0.0];

struct Thermo {
    s: f64,
    zn1: [f64; 5],
}

/// GTS7: thermospheric portion (ALT > 72.5 km).
fn gts7(inp: &Input, mass: i32, st: &mut State) -> ([f64; 9], [f64; 2]) {
    let mut d = [0.0; 9];
    let mut t = [0.0; 2];
    let yrd = inp.iyd as f64;
    let za = pdl(16, 2);
    let zn1 = [za, 110.0, 100.0, 90.0, 72.5];
    let alt = inp.alt;
    let sw = st.sw;
    let g7 = |p: &[f64], st: &mut State| globe7(yrd, inp, p, st);

    let tinf = if alt > zn1[0] { ptm(1) * pt()[0] * (1.0 + sw.sw(16) * g7(pt(), st)) } else { ptm(1) * pt()[0] };
    t[0] = tinf;
    let g0 = if alt > zn1[4] { ptm(4) * ps()[0] * (1.0 + sw.sw(19) * g7(ps(), st)) } else { ptm(4) * ps()[0] };
    let tlb = ptm(2) * (1.0 + sw.sw(17) * g7(pd(4), st)) * pd(4)[0];
    let s = g0 / (tinf - tlb);
    if alt < 300.0 {
        st.tn1[1] = ptm(7) * ptl(1)[0] / (1.0 - sw.sw(18) * glob7s(ptl(1), st));
        st.tn1[2] = ptm(3) * ptl(2)[0] / (1.0 - sw.sw(18) * glob7s(ptl(2), st));
        st.tn1[3] = ptm(8) * ptl(3)[0] / (1.0 - sw.sw(18) * glob7s(ptl(3), st));
        st.tn1[4] = ptm(5) * ptl(4)[0] / (1.0 - sw.sw(18) * sw.sw(20) * glob7s(ptl(4), st));
        st.tgn1[1] = ptm(9) * pma(9)[0] * (1.0 + sw.sw(18) * sw.sw(20) * glob7s(pma(9), st)) * st.tn1[4] * st.tn1[4]
            / pow(ptm(5) * ptl(4)[0], 2.0);
    } else {
        st.tn1[1] = ptm(7) * ptl(1)[0];
        st.tn1[2] = ptm(3) * ptl(2)[0];
        st.tn1[3] = ptm(8) * ptl(3)[0];
        st.tn1[4] = ptm(5) * ptl(4)[0];
        st.tgn1[1] = ptm(9) * pma(9)[0] * st.tn1[4] * st.tn1[4] / pow(ptm(5) * ptl(4)[0], 2.0);
    }
    let th = Thermo { s, zn1 };
    let zlb = ptm(6);
    // DENSU wrapper with this call's profile; returns (density, temperature).
    let du = |z: f64, dlb: f64, tinf: f64, tlb: f64, xm: f64, alpha: f64, st: &mut State| {
        densu(z, dlb, tinf, tlb, xm, alpha, zlb, th.s, &th.zn1, &mut st.tn1, &mut st.tgn1, st.gsurf, st.re)
    };

    if mass == 0 {
        let (_, tz) = du(alt.abs(), 1.0, tinf, tlb, 0.0, 0.0, st);
        t[1] = tz;
        return (d, t);
    }
    let Some(j) = MT.iter().position(|&m| m == mass) else {
        return (d, t);
    };
    // N2 variation factor at Zlb
    let g28 = sw.sw(21) * g7(pd(3), st);
    let day = yrd % 1000.0;
    // Variation of turbopause height
    let zhf = pdl(25, 2) * (1.0 + sw.sw(5) * pdl(25, 1) * sin(DGTR * inp.glat) * cos(DR * (day - pt()[13])));
    let xmm = pdm(5, 3);
    let z = alt;

    let mut b28 = 0.0;
    let mut zhm28 = 0.0;
    if !(z > ALTL[5] && mass != 28 && mass != 48) {
        // **** N2 DENSITY ****
        let db28 = pdm(1, 3) * exp(g28) * pd(3)[0];
        let (dn2, tz) = du(z, db28, tinf, tlb, 28.0, ALPHA[2], st);
        d[2] = dn2;
        t[1] = tz;
        let zh28 = pdm(3, 3) * zhf;
        zhm28 = pdm(4, 3) * pdl(6, 2);
        let xmd = 28.0 - xmm;
        b28 = du(zh28, db28, tinf, tlb, xmd, ALPHA[2] - 1.0, st).0;
        if !(z > ALTL[2] || sw.sw(15) == 0.0) {
            let dm28 = du(z, b28, tinf, tlb, xmm, ALPHA[2], st).0;
            st.dm28 = dm28;
            d[2] = dnet(d[2], dm28, zhm28, xmm, 28.0);
        }
    }
    // Fortran computed GO TO (20,50,20,25,90,35,40,45,25,48,46), J
    #[derive(PartialEq, PartialOrd, Clone, Copy)]
    enum L {
        He,
        O,
        O2,
        Ar,
        H,
        N,
        AnomO,
        End,
    }
    let start = match j + 1 {
        1 | 3 => L::He,
        2 => {
            let (_, tz) = du(alt.abs(), 1.0, tinf, tlb, 0.0, 0.0, st);
            t[1] = tz;
            return (d, t);
        }
        4 | 9 => L::O,
        5 => L::End,
        6 => L::O2,
        7 => L::Ar,
        8 => L::H,
        10 => L::N,
        11 => L::AnomO,
        _ => L::End,
    };
    let all = mass == 48;

    if start <= L::He && start != L::End {
        // **** HE DENSITY ****
        let g4 = sw.sw(21) * g7(pd(1), st);
        let db04 = pdm(1, 1) * exp(g4) * pd(1)[0];
        let (dhe, tz) = du(z, db04, tinf, tlb, 4.0, ALPHA[0], st);
        d[0] = dhe;
        t[1] = tz;
        if !(z > ALTL[0] || sw.sw(15) == 0.0) {
            let zh04 = pdm(3, 1);
            let b04 = du(zh04, db04, tinf, tlb, 4.0 - xmm, ALPHA[0] - 1.0, st).0;
            let dm04 = du(z, b04, tinf, tlb, xmm, 0.0, st).0;
            let zhm04 = zhm28;
            d[0] = dnet(d[0], dm04, zhm04, xmm, 4.0);
            let rl = ln(b28 * pdm(2, 1) / b04);
            let zc04 = pdm(5, 1) * pdl(1, 2);
            let hc04 = pdm(6, 1) * pdl(2, 2);
            d[0] *= ccor(z, rl, hc04, zc04);
        }
        if !all {
            return (d, t);
        }
    }
    if start <= L::O && start != L::End {
        // **** O DENSITY ****
        let g16 = sw.sw(21) * g7(pd(2), st);
        let db16 = pdm(1, 2) * exp(g16) * pd(2)[0];
        let (dox, tz) = du(z, db16, tinf, tlb, 16.0, ALPHA[1], st);
        d[1] = dox;
        t[1] = tz;
        if !(z > ALTL[1] || sw.sw(15) == 0.0) {
            let zh16 = pdm(3, 2);
            let b16 = du(zh16, db16, tinf, tlb, 16.0 - xmm, ALPHA[1] - 1.0, st).0;
            let dm16 = du(z, b16, tinf, tlb, xmm, 0.0, st).0;
            let zhm16 = zhm28;
            d[1] = dnet(d[1], dm16, zhm16, xmm, 16.0);
            let rl = pdm(2, 2) * pdl(17, 2) * (1.0 + sw.sw(1) * pdl(24, 1) * (inp.f107a - 150.0));
            let hc16 = pdm(6, 2) * pdl(4, 2);
            let zc16 = pdm(5, 2) * pdl(3, 2);
            let hc216 = pdm(6, 2) * pdl(5, 2);
            d[1] *= ccor2(z, rl, hc16, zc16, hc216);
            let hcc16 = pdm(8, 2) * pdl(14, 2);
            let zcc16 = pdm(7, 2) * pdl(13, 2);
            let rc16 = pdm(4, 2) * pdl(15, 2);
            d[1] *= ccor(z, rc16, hcc16, zcc16);
        }
        if mass != 48 && mass != 49 {
            return (d, t);
        }
    }
    if start <= L::O2 && start != L::End {
        // **** O2 DENSITY ****
        let g32 = sw.sw(21) * g7(pd(5), st);
        let db32 = pdm(1, 4) * exp(g32) * pd(5)[0];
        let (do2, tz) = du(z, db32, tinf, tlb, 32.0, ALPHA[3], st);
        d[3] = do2;
        t[1] = tz;
        if sw.sw(15) != 0.0 {
            if z <= ALTL[3] {
                let zh32 = pdm(3, 4);
                let b32 = du(zh32, db32, tinf, tlb, 32.0 - xmm, ALPHA[3] - 1.0, st).0;
                let dm32 = du(z, b32, tinf, tlb, xmm, 0.0, st).0;
                let zhm32 = zhm28;
                d[3] = dnet(d[3], dm32, zhm32, xmm, 32.0);
                let rl = ln(b28 * pdm(2, 4) / b32);
                let hc32 = pdm(6, 4) * pdl(8, 2);
                let zc32 = pdm(5, 4) * pdl(7, 2);
                d[3] *= ccor(z, rl, hc32, zc32);
            }
            let hcc32 = pdm(8, 4) * pdl(23, 2);
            let hcc232 = pdm(8, 4) * pdl(23, 1);
            let zcc32 = pdm(7, 4) * pdl(22, 2);
            let rc32 = pdm(4, 4) * pdl(24, 2) * (1.0 + sw.sw(1) * pdl(24, 1) * (inp.f107a - 150.0));
            d[3] *= ccor2(z, rc32, hcc32, zcc32, hcc232);
        }
        if !all {
            return (d, t);
        }
    }
    if start <= L::Ar && start != L::End {
        // **** AR DENSITY ****
        let g40 = sw.sw(21) * g7(pd(6), st);
        let db40 = pdm(1, 5) * exp(g40) * pd(6)[0];
        let (dar, tz) = du(z, db40, tinf, tlb, 40.0, ALPHA[4], st);
        d[4] = dar;
        t[1] = tz;
        if !(z > ALTL[4] || sw.sw(15) == 0.0) {
            let zh40 = pdm(3, 5);
            let b40 = du(zh40, db40, tinf, tlb, 40.0 - xmm, ALPHA[4] - 1.0, st).0;
            let dm40 = du(z, b40, tinf, tlb, xmm, 0.0, st).0;
            let zhm40 = zhm28;
            d[4] = dnet(d[4], dm40, zhm40, xmm, 40.0);
            let rl = ln(b28 * pdm(2, 5) / b40);
            let hc40 = pdm(6, 5) * pdl(10, 2);
            let zc40 = pdm(5, 5) * pdl(9, 2);
            d[4] *= ccor(z, rl, hc40, zc40);
        }
        if !all {
            return (d, t);
        }
    }
    if start <= L::H && start != L::End {
        // **** HYDROGEN DENSITY ****
        let g1 = sw.sw(21) * g7(pd(7), st);
        let db01 = pdm(1, 6) * exp(g1) * pd(7)[0];
        let (dh, tz) = du(z, db01, tinf, tlb, 1.0, ALPHA[6], st);
        d[6] = dh;
        t[1] = tz;
        if !(z > ALTL[6] || sw.sw(15) == 0.0) {
            let zh01 = pdm(3, 6);
            let b01 = du(zh01, db01, tinf, tlb, 1.0 - xmm, ALPHA[6] - 1.0, st).0;
            let dm01 = du(z, b01, tinf, tlb, xmm, 0.0, st).0;
            let zhm01 = zhm28;
            d[6] = dnet(d[6], dm01, zhm01, xmm, 1.0);
            let rl = ln(b28 * pdm(2, 6) * pdl(18, 2).abs() / b01);
            let hc01 = pdm(6, 6) * pdl(12, 2);
            let zc01 = pdm(5, 6) * pdl(11, 2);
            d[6] *= ccor(z, rl, hc01, zc01);
            let hcc01 = pdm(8, 6) * pdl(20, 2);
            let zcc01 = pdm(7, 6) * pdl(19, 2);
            let rc01 = pdm(4, 6) * pdl(21, 2);
            d[6] *= ccor(z, rc01, hcc01, zcc01);
        }
        if !all {
            return (d, t);
        }
    }
    if start <= L::N && start != L::End {
        // **** ATOMIC NITROGEN DENSITY ****
        let g14 = sw.sw(21) * g7(pd(8), st);
        let db14 = pdm(1, 7) * exp(g14) * pd(8)[0];
        let (dn, tz) = du(z, db14, tinf, tlb, 14.0, ALPHA[7], st);
        d[7] = dn;
        t[1] = tz;
        if !(z > ALTL[7] || sw.sw(15) == 0.0) {
            let zh14 = pdm(3, 7);
            let b14 = du(zh14, db14, tinf, tlb, 14.0 - xmm, ALPHA[7] - 1.0, st).0;
            let dm14 = du(z, b14, tinf, tlb, xmm, 0.0, st).0;
            let zhm14 = zhm28;
            d[7] = dnet(d[7], dm14, zhm14, xmm, 14.0);
            let rl = ln(b28 * pdm(2, 7) * pdl(3, 1).abs() / b14);
            let hc14 = pdm(6, 7) * pdl(2, 1);
            let zc14 = pdm(5, 7) * pdl(1, 1);
            d[7] *= ccor(z, rl, hc14, zc14);
            let hcc14 = pdm(8, 7) * pdl(5, 1);
            let zcc14 = pdm(7, 7) * pdl(4, 1);
            let rc14 = pdm(4, 7) * pdl(6, 1);
            d[7] *= ccor(z, rc14, hcc14, zcc14);
        }
        if !all {
            return (d, t);
        }
    }
    if start <= L::AnomO && start != L::End {
        // **** ANOMALOUS OXYGEN DENSITY ****
        let g16h = sw.sw(21) * g7(pd(9), st);
        let db16h = pdm(1, 8) * exp(g16h) * pd(9)[0];
        let tho = pdm(10, 8) * pdl(7, 1);
        // T2 here is a dummy in the Fortran; T(2) is not overwritten.
        let (dd, _) = du(z, db16h, tho, tho, 16.0, ALPHA[8], st);
        let zsht = pdm(6, 8);
        let zmho = pdm(5, 8);
        let zsho = scalh(zmho, 16.0, tho, st);
        d[8] = dd * exp(-zsht / zsho * (exp(-(z - zmho) / zsht) - 1.0));
        if !all {
            return (d, t);
        }
        d[5] = 1.66e-24 * (4.0 * d[0] + 16.0 * d[1] + 28.0 * d[2] + 32.0 * d[3] + 40.0 * d[4] + d[6] + 14.0 * d[7]);
    }
    (d, t)
}

/// SCALH: scale height [km].
fn scalh(alt: f64, xm: f64, temp: f64, st: &State) -> f64 {
    let g = st.gsurf / pow(1.0 + alt / st.re, 2.0);
    RGAS * temp / (g * xm)
}

/// GLOBE7: G(L) function for the upper thermosphere parameters.
fn globe7(yrd: f64, inp: &Input, p: &[f64], st: &mut State) -> f64 {
    let sw = st.sw;
    let pp = |i: usize| p[i - 1];
    let lat = inp.glat;
    let long = inp.glong;
    let tloc = inp.stl;
    let sec = inp.sec;
    let ap = &inp.ap;
    let mut t = [0.0f64; 15];
    let sw9 = if sw.sw(9) < 0.0 { -1.0 } else { 1.0 };
    let iyr = (yrd / 1000.0).trunc();
    let day = yrd - iyr * 1000.0;
    let lp = &mut st.lp;
    lp.xlong = long;
    lp.day = day;

    // Legendre polynomials
    let c = sin(lat * DGTR);
    let s = cos(lat * DGTR);
    let c2 = c * c;
    let c4 = c2 * c2;
    let s2 = s * s;
    let plg = &mut lp.plg;
    plg[1][0] = c;
    plg[2][0] = 0.5 * (3.0 * c2 - 1.0);
    plg[3][0] = 0.5 * (5.0 * c * c2 - 3.0 * c);
    plg[4][0] = (35.0 * c4 - 30.0 * c2 + 3.0) / 8.0;
    plg[5][0] = (63.0 * c2 * c2 * c - 70.0 * c2 * c + 15.0 * c) / 8.0;
    plg[6][0] = (11.0 * c * plg[5][0] - 5.0 * plg[4][0]) / 6.0;
    plg[1][1] = s;
    plg[2][1] = 3.0 * c * s;
    plg[3][1] = 1.5 * (5.0 * c2 - 1.0) * s;
    plg[4][1] = 2.5 * (7.0 * c2 * c - 3.0 * c) * s;
    plg[5][1] = 1.875 * (21.0 * c4 - 14.0 * c2 + 1.0) * s;
    plg[6][1] = (11.0 * c * plg[5][1] - 6.0 * plg[4][1]) / 5.0;
    plg[2][2] = 3.0 * s2;
    plg[3][2] = 15.0 * s2 * c;
    plg[4][2] = 7.5 * (7.0 * c2 - 1.0) * s2;
    plg[5][2] = 3.0 * c * plg[4][2] - 2.0 * plg[3][2];
    plg[6][2] = (11.0 * c * plg[5][2] - 7.0 * plg[4][2]) / 4.0;
    plg[7][2] = (13.0 * c * plg[6][2] - 8.0 * plg[5][2]) / 5.0;
    plg[3][3] = 15.0 * s2 * s;
    plg[4][3] = 105.0 * s2 * s * c;
    plg[5][3] = (9.0 * c * plg[4][3] - 7.0 * plg[3][3]) / 2.0;
    plg[6][3] = (11.0 * c * plg[5][3] - 8.0 * plg[4][3]) / 3.0;

    if !(sw.sw(7) == 0.0 && sw.sw(8) == 0.0 && sw.sw(14) == 0.0) {
        lp.stloc = sin(HR * tloc);
        lp.ctloc = cos(HR * tloc);
        lp.s2tloc = sin(2.0 * HR * tloc);
        lp.c2tloc = cos(2.0 * HR * tloc);
        lp.s3tloc = sin(3.0 * HR * tloc);
        lp.c3tloc = cos(3.0 * HR * tloc);
    }
    let cd14 = cos(DR * (day - pp(14)));
    let cd18 = cos(2.0 * DR * (day - pp(18)));
    let cd32 = cos(DR * (day - pp(32)));
    let cd39 = cos(2.0 * DR * (day - pp(39)));

    let lp = *lp;
    let pl = |i: usize, j: usize| lp.p(i, j);
    // F10.7 effect
    let df = inp.f107 - inp.f107a;
    let dfa = inp.f107a - 150.0;
    st.lp.dfa = dfa;
    t[1] = pp(20) * df * (1.0 + pp(60) * dfa) + pp(21) * df * df + pp(22) * dfa + pp(30) * dfa * dfa;
    let f1 = 1.0 + (pp(48) * dfa + pp(20) * df + pp(21) * df * df) * sw.swc(1);
    let f2 = 1.0 + (pp(50) * dfa + pp(20) * df + pp(21) * df * df) * sw.swc(1);
    // Time independent
    t[2] = (pp(2) * pl(3, 1) + pp(3) * pl(5, 1) + pp(23) * pl(7, 1)) + (pp(15) * pl(3, 1)) * dfa * sw.swc(1) + pp(27) * pl(2, 1);
    // Symmetrical annual
    t[3] = pp(19) * cd32;
    // Symmetrical semiannual
    t[4] = (pp(16) + pp(17) * pl(3, 1)) * cd18;
    // Asymmetrical annual
    t[5] = f1 * (pp(10) * pl(2, 1) + pp(11) * pl(4, 1)) * cd14;
    // Asymmetrical semiannual
    t[6] = pp(38) * pl(2, 1) * cd39;
    // Diurnal
    if sw.sw(7) != 0.0 {
        let t71 = (pp(12) * pl(3, 2)) * cd14 * sw.swc(5);
        let t72 = (pp(13) * pl(3, 2)) * cd14 * sw.swc(5);
        t[7] = f2
            * ((pp(4) * pl(2, 2) + pp(5) * pl(4, 2) + pp(28) * pl(6, 2) + t71) * lp.ctloc
                + (pp(7) * pl(2, 2) + pp(8) * pl(4, 2) + pp(29) * pl(6, 2) + t72) * lp.stloc);
    }
    // Semidiurnal
    if sw.sw(8) != 0.0 {
        let t81 = (pp(24) * pl(4, 3) + pp(36) * pl(6, 3)) * cd14 * sw.swc(5);
        let t82 = (pp(34) * pl(4, 3) + pp(37) * pl(6, 3)) * cd14 * sw.swc(5);
        t[8] = f2
            * ((pp(6) * pl(3, 3) + pp(42) * pl(5, 3) + t81) * lp.c2tloc
                + (pp(9) * pl(3, 3) + pp(43) * pl(5, 3) + t82) * lp.s2tloc);
    }
    // Terdiurnal
    if sw.sw(14) != 0.0 {
        t[14] = f2
            * ((pp(40) * pl(4, 4) + (pp(94) * pl(5, 4) + pp(47) * pl(7, 4)) * cd14 * sw.swc(5)) * lp.s3tloc
                + (pp(41) * pl(4, 4) + (pp(95) * pl(5, 4) + pp(49) * pl(7, 4)) * cd14 * sw.swc(5)) * lp.c3tloc);
    }
    // Magnetic activity
    if sw9 != -1.0 {
        let apd = ap[0] - 4.0;
        let mut p44 = pp(44);
        let p45 = pp(45);
        if p44 < 0.0 {
            p44 = 1.0e-5;
        }
        let apdf = apd + (p45 - 1.0) * (apd + (exp(-p44 * apd) - 1.0) / p44);
        st.lp.apdf = apdf;
        if sw.sw(9) != 0.0 {
            t[9] = apdf
                * (pp(33) + pp(46) * pl(3, 1) + pp(35) * pl(5, 1)
                    + (pp(101) * pl(2, 1) + pp(102) * pl(4, 1) + pp(103) * pl(6, 1)) * cd14 * sw.swc(5)
                    + (pp(122) * pl(2, 2) + pp(123) * pl(4, 2) + pp(124) * pl(6, 2)) * sw.swc(7) * cos(HR * (tloc - pp(125))));
        }
    } else if pp(52) != 0.0 {
        let mut exp1 = exp(-10800.0 * pp(52).abs() / (1.0 + pp(139) * (45.0 - lat.abs())));
        if exp1 > 0.99999 {
            exp1 = 0.99999;
        }
        // P(25) clamp from the Fortran (mutates P there; idempotent, so local here).
        let p25 = if pp(25) < 1.0e-4 { 1.0e-4 } else { pp(25) };
        let p26 = pp(26);
        let g0 = |a: f64| a - 4.0 + (p26 - 1.0) * (a - 4.0 + (exp(-p25.abs() * (a - 4.0)) - 1.0) / p25.abs());
        let sumex = |ex: f64| 1.0 + (1.0 - pow(ex, 19.0)) / (1.0 - ex) * pow(ex, 0.5);
        let sg0 = |ex: f64| {
            (g0(ap[1])
                + (g0(ap[2]) * ex + g0(ap[3]) * ex * ex + g0(ap[4]) * pow(ex, 3.0)
                    + (g0(ap[5]) * pow(ex, 4.0) + g0(ap[6]) * pow(ex, 12.0)) * (1.0 - pow(ex, 8.0)) / (1.0 - ex)))
                / sumex(ex)
        };
        st.lp.apt1 = sg0(exp1);
        if sw.sw(9) != 0.0 {
            let apt1 = st.lp.apt1;
            t[9] = apt1
                * (pp(51) + pp(97) * pl(3, 1) + pp(55) * pl(5, 1)
                    + (pp(126) * pl(2, 1) + pp(127) * pl(4, 1) + pp(128) * pl(6, 1)) * cd14 * sw.swc(5)
                    + (pp(129) * pl(2, 2) + pp(130) * pl(4, 2) + pp(131) * pl(6, 2)) * sw.swc(7) * cos(HR * (tloc - pp(132))));
        }
    }
    let apdf = st.lp.apdf;
    let apt1 = st.lp.apt1;
    if !(sw.sw(10) == 0.0 || long <= -1000.0) {
        // Longitudinal
        if sw.sw(11) != 0.0 {
            t[11] = (1.0 + pp(81) * dfa * sw.swc(1))
                * ((pp(65) * pl(3, 2) + pp(66) * pl(5, 2) + pp(67) * pl(7, 2)
                    + pp(104) * pl(2, 2) + pp(105) * pl(4, 2) + pp(106) * pl(6, 2)
                    + sw.swc(5) * (pp(110) * pl(2, 2) + pp(111) * pl(4, 2) + pp(112) * pl(6, 2)) * cd14)
                    * cos(DGTR * long)
                    + (pp(91) * pl(3, 2) + pp(92) * pl(5, 2) + pp(93) * pl(7, 2)
                        + pp(107) * pl(2, 2) + pp(108) * pl(4, 2) + pp(109) * pl(6, 2)
                        + sw.swc(5) * (pp(113) * pl(2, 2) + pp(114) * pl(4, 2) + pp(115) * pl(6, 2)) * cd14)
                        * sin(DGTR * long));
        }
        // UT and mixed UT, longitude
        if sw.sw(12) != 0.0 {
            t[12] = (1.0 + pp(96) * pl(2, 1))
                * (1.0 + pp(82) * dfa * sw.swc(1))
                * (1.0 + pp(120) * pl(2, 1) * sw.swc(5) * cd14)
                * ((pp(69) * pl(2, 1) + pp(70) * pl(4, 1) + pp(71) * pl(6, 1)) * cos(SR * (sec - pp(72))));
            t[12] += sw.swc(11)
                * (pp(77) * pl(4, 3) + pp(78) * pl(6, 3) + pp(79) * pl(8, 3))
                * cos(SR * (sec - pp(80)) + 2.0 * DGTR * long)
                * (1.0 + pp(138) * dfa * sw.swc(1));
        }
        // UT, longitude magnetic activity
        if sw.sw(13) != 0.0 {
            if sw9 != -1.0 {
                t[13] = apdf * sw.swc(11) * (1.0 + pp(121) * pl(2, 1))
                    * ((pp(61) * pl(3, 2) + pp(62) * pl(5, 2) + pp(63) * pl(7, 2)) * cos(DGTR * (long - pp(64))))
                    + apdf * sw.swc(11) * sw.swc(5)
                        * (pp(116) * pl(2, 2) + pp(117) * pl(4, 2) + pp(118) * pl(6, 2))
                        * cd14 * cos(DGTR * (long - pp(119)))
                    + apdf * sw.swc(12)
                        * (pp(84) * pl(2, 1) + pp(85) * pl(4, 1) + pp(86) * pl(6, 1))
                        * cos(SR * (sec - pp(76)));
            } else if pp(52) != 0.0 {
                t[13] = apt1 * sw.swc(11) * (1.0 + pp(133) * pl(2, 1))
                    * ((pp(53) * pl(3, 2) + pp(99) * pl(5, 2) + pp(68) * pl(7, 2)) * cos(DGTR * (long - pp(98))))
                    + apt1 * sw.swc(11) * sw.swc(5)
                        * (pp(134) * pl(2, 2) + pp(135) * pl(4, 2) + pp(136) * pl(6, 2))
                        * cd14 * cos(DGTR * (long - pp(137)))
                    + apt1 * sw.swc(12)
                        * (pp(56) * pl(2, 1) + pp(57) * pl(4, 1) + pp(58) * pl(6, 1))
                        * cos(SR * (sec - pp(59)));
            }
        }
    }
    let mut tinf = pp(31);
    for i in 1..=14 {
        tinf += sw.sw(i).abs() * t[i];
    }
    tinf
}

/// GLOB7S: version of GLOBE for the lower atmosphere (uses COMMON/LPOLY).
fn glob7s(p: &[f64], st: &State) -> f64 {
    let sw = st.sw;
    let lp = &st.lp;
    let pp = |i: usize| p[i - 1];
    let pl = |i: usize, j: usize| lp.p(i, j);
    let day = lp.day;
    let mut t = [0.0f64; 15];
    let cd32 = cos(DR * (day - pp(32)));
    let cd18 = cos(2.0 * DR * (day - pp(18)));
    let cd14 = cos(DR * (day - pp(14)));
    let cd39 = cos(2.0 * DR * (day - pp(39)));
    t[1] = pp(22) * lp.dfa;
    t[2] = pp(2) * pl(3, 1) + pp(3) * pl(5, 1) + pp(23) * pl(7, 1) + pp(27) * pl(2, 1) + pp(15) * pl(4, 1) + pp(60) * pl(6, 1);
    t[3] = (pp(19) + pp(48) * pl(3, 1) + pp(30) * pl(5, 1)) * cd32;
    t[4] = (pp(16) + pp(17) * pl(3, 1) + pp(31) * pl(5, 1)) * cd18;
    t[5] = (pp(10) * pl(2, 1) + pp(11) * pl(4, 1) + pp(21) * pl(6, 1)) * cd14;
    t[6] = (pp(38) * pl(2, 1)) * cd39;
    if sw.sw(7) != 0.0 {
        let t71 = pp(12) * pl(3, 2) * cd14 * sw.swc(5);
        let t72 = pp(13) * pl(3, 2) * cd14 * sw.swc(5);
        t[7] = (pp(4) * pl(2, 2) + pp(5) * pl(4, 2) + t71) * lp.ctloc + (pp(7) * pl(2, 2) + pp(8) * pl(4, 2) + t72) * lp.stloc;
    }
    if sw.sw(8) != 0.0 {
        let t81 = (pp(24) * pl(4, 3) + pp(36) * pl(6, 3)) * cd14 * sw.swc(5);
        let t82 = (pp(34) * pl(4, 3) + pp(37) * pl(6, 3)) * cd14 * sw.swc(5);
        t[8] = (pp(6) * pl(3, 3) + pp(42) * pl(5, 3) + t81) * lp.c2tloc + (pp(9) * pl(3, 3) + pp(43) * pl(5, 3) + t82) * lp.s2tloc;
    }
    if sw.sw(14) != 0.0 {
        t[14] = pp(40) * pl(4, 4) * lp.s3tloc + pp(41) * pl(4, 4) * lp.c3tloc;
    }
    if sw.sw(9) != 0.0 {
        if sw.sw(9) == 1.0 {
            t[9] = lp.apdf * (pp(33) + pp(46) * pl(3, 1) * sw.swc(2));
        }
        if sw.sw(9) == -1.0 {
            t[9] = pp(51) * lp.apt1 + pp(97) * pl(3, 1) * lp.apt1 * sw.swc(2);
        }
    }
    if !(sw.sw(10) == 0.0 || sw.sw(11) == 0.0 || lp.xlong <= -1000.0) {
        t[11] = (1.0
            + pl(2, 1) * (pp(81) * sw.swc(5) * cos(DR * (day - pp(82))) + pp(86) * sw.swc(6) * cos(2.0 * DR * (day - pp(87))))
            + pp(84) * sw.swc(3) * cos(DR * (day - pp(85)))
            + pp(88) * sw.swc(4) * cos(2.0 * DR * (day - pp(89))))
            * ((pp(65) * pl(3, 2) + pp(66) * pl(5, 2) + pp(67) * pl(7, 2) + pp(75) * pl(2, 2) + pp(76) * pl(4, 2) + pp(77) * pl(6, 2))
                * cos(DGTR * lp.xlong)
                + (pp(91) * pl(3, 2) + pp(92) * pl(5, 2) + pp(93) * pl(7, 2) + pp(78) * pl(2, 2) + pp(79) * pl(4, 2) + pp(80) * pl(6, 2))
                    * sin(DGTR * lp.xlong));
    }
    let mut tt = 0.0;
    for i in 1..=14 {
        tt += sw.sw(i).abs() * t[i];
    }
    tt
}

fn zeta(zz: f64, zl: f64, re: f64) -> f64 {
    (zz - zl) * (re + zl) / (re + zz)
}

/// DENSU: temperature and density profiles above 72.5 km. Returns (density, Tz).
/// Like the Fortran, it overwrites TN1(1) and TGN1(1) below ZA.
#[allow(clippy::too_many_arguments)]
fn densu(
    alt: f64,
    dlb: f64,
    tinf: f64,
    tlb: f64,
    xm: f64,
    alpha: f64,
    zlb: f64,
    s2: f64,
    zn1: &[f64; 5],
    tn1: &mut [f64; 5],
    tgn1: &mut [f64; 2],
    gsurf: f64,
    re: f64,
) -> (f64, f64) {
    let za = zn1[0];
    let mut z = alt.max(za);
    let zg2 = zeta(z, zlb, re);
    let tt = tinf - (tinf - tlb) * exp(-s2 * zg2);
    let ta = tt;
    let mut tz = tt;
    let mut densu = tz;
    let mn = 5;
    let (mut xs, mut ys, mut y2out) = ([0.0; 5], [0.0; 5], [0.0; 5]);
    let (mut x, mut zgdif, mut t1, mut z1) = (0.0, 0.0, 0.0, 0.0);
    if alt < za {
        let dta = (tinf - ta) * s2 * pow((re + zlb) / (re + za), 2.0);
        tgn1[0] = dta;
        tn1[0] = ta;
        z = alt.max(zn1[mn - 1]);
        z1 = zn1[0];
        let z2 = zn1[mn - 1];
        t1 = tn1[0];
        let t2 = tn1[mn - 1];
        let zg = zeta(z, z1, re);
        zgdif = zeta(z2, z1, re);
        for k in 0..mn {
            xs[k] = zeta(zn1[k], z1, re) / zgdif;
            ys[k] = 1.0 / tn1[k];
        }
        let yd1 = -tgn1[0] / (t1 * t1) * zgdif;
        let yd2 = -tgn1[1] / (t2 * t2) * zgdif * pow((re + z2) / (re + z1), 2.0);
        spline(&xs, &ys, yd1, yd2, &mut y2out);
        x = zg / zgdif;
        let y = splint(&xs, &ys, &y2out, x);
        tz = 1.0 / y;
        densu = tz;
    }
    if xm == 0.0 {
        return (densu, tz);
    }
    // Density above ZA
    let glb = gsurf / pow(1.0 + zlb / re, 2.0);
    let gamma = xm * glb / (s2 * RGAS * tinf);
    let mut expl = exp(-s2 * gamma * zg2);
    if expl > 50.0 || tt <= 0.0 {
        expl = 50.0;
    }
    let densa = dlb * pow(tlb / tt, 1.0 + alpha + gamma) * expl;
    densu = densa;
    if alt >= za {
        return (densu, tz);
    }
    // Density below ZA
    let glb = gsurf / pow(1.0 + z1 / re, 2.0);
    let gamm = xm * glb * zgdif / RGAS;
    let yi = splini(&xs, &ys, &y2out, x);
    let mut expl = gamm * yi;
    if expl > 50.0 || tz <= 0.0 {
        expl = 50.0;
    }
    densu = densu * pow(t1 / tz, 1.0 + alpha) * exp(-expl);
    (densu, tz)
}

/// DENSM: temperature and density profiles for the lower atmosphere. Returns (density or Tz, Tz).
#[allow(clippy::too_many_arguments)]
fn densm(
    alt: f64,
    d0: f64,
    xm: f64,
    zn3: &[f64; 5],
    tn3: &[f64; 5],
    tgn3: &[f64; 2],
    zn2: &[f64; 4],
    tn2: &[f64; 4],
    tgn2: &[f64; 2],
    gsurf: f64,
    re: f64,
) -> (f64, f64) {
    let mut densm = d0;
    let mut tz = 0.0;
    if alt <= zn2[0] {
        // Stratosphere / mesosphere temperature
        let mn = 4;
        let z = alt.max(zn2[mn - 1]);
        let z1 = zn2[0];
        let z2 = zn2[mn - 1];
        let t1 = tn2[0];
        let t2 = tn2[mn - 1];
        let zg = zeta(z, z1, re);
        let zgdif = zeta(z2, z1, re);
        let (mut xs, mut ys, mut y2) = ([0.0; 4], [0.0; 4], [0.0; 4]);
        for k in 0..mn {
            xs[k] = zeta(zn2[k], z1, re) / zgdif;
            ys[k] = 1.0 / tn2[k];
        }
        let yd1 = -tgn2[0] / (t1 * t1) * zgdif;
        let yd2 = -tgn2[1] / (t2 * t2) * zgdif * pow((re + z2) / (re + z1), 2.0);
        spline(&xs, &ys, yd1, yd2, &mut y2);
        let x = zg / zgdif;
        tz = 1.0 / splint(&xs, &ys, &y2, x);
        if xm != 0.0 {
            let glb = gsurf / pow(1.0 + z1 / re, 2.0);
            let gamm = xm * glb * zgdif / RGAS;
            let mut expl = gamm * splini(&xs, &ys, &y2, x);
            if expl > 50.0 {
                expl = 50.0;
            }
            densm = densm * (t1 / tz) * exp(-expl);
        }
        if alt <= zn3[0] {
            // Troposphere / stratosphere temperature
            let mn = 5;
            let z = alt;
            let z1 = zn3[0];
            let z2 = zn3[mn - 1];
            let t1 = tn3[0];
            let t2 = tn3[mn - 1];
            let zg = zeta(z, z1, re);
            let zgdif = zeta(z2, z1, re);
            let (mut xs, mut ys, mut y2) = ([0.0; 5], [0.0; 5], [0.0; 5]);
            for k in 0..mn {
                xs[k] = zeta(zn3[k], z1, re) / zgdif;
                ys[k] = 1.0 / tn3[k];
            }
            let yd1 = -tgn3[0] / (t1 * t1) * zgdif;
            let yd2 = -tgn3[1] / (t2 * t2) * zgdif * pow((re + z2) / (re + z1), 2.0);
            spline(&xs, &ys, yd1, yd2, &mut y2);
            let x = zg / zgdif;
            tz = 1.0 / splint(&xs, &ys, &y2, x);
            if xm != 0.0 {
                let glb = gsurf / pow(1.0 + z1 / re, 2.0);
                let gamm = xm * glb * zgdif / RGAS;
                let mut expl = gamm * splini(&xs, &ys, &y2, x);
                if expl > 50.0 {
                    expl = 50.0;
                }
                densm = densm * (t1 / tz) * exp(-expl);
            }
        }
    }
    if xm == 0.0 {
        densm = tz;
    }
    (densm, tz)
}

/// SPLINE: second derivatives of a cubic spline (Numerical Recipes).
fn spline(x: &[f64], y: &[f64], yp1: f64, ypn: f64, y2: &mut [f64]) {
    let n = x.len();
    let mut u = [0.0f64; 10];
    if yp1 > 0.99e30 {
        y2[0] = 0.0;
        u[0] = 0.0;
    } else {
        y2[0] = -0.5;
        u[0] = (3.0 / (x[1] - x[0])) * ((y[1] - y[0]) / (x[1] - x[0]) - yp1);
    }
    for i in 1..n - 1 {
        let sig = (x[i] - x[i - 1]) / (x[i + 1] - x[i - 1]);
        let p = sig * y2[i - 1] + 2.0;
        y2[i] = (sig - 1.0) / p;
        u[i] = (6.0 * ((y[i + 1] - y[i]) / (x[i + 1] - x[i]) - (y[i] - y[i - 1]) / (x[i] - x[i - 1])) / (x[i + 1] - x[i - 1])
            - sig * u[i - 1])
            / p;
    }
    let (qn, un) = if ypn > 0.99e30 {
        (0.0, 0.0)
    } else {
        (0.5, (3.0 / (x[n - 1] - x[n - 2])) * (ypn - (y[n - 1] - y[n - 2]) / (x[n - 1] - x[n - 2])))
    };
    y2[n - 1] = (un - qn * u[n - 2]) / (qn * y2[n - 2] + 1.0);
    for k in (0..n - 1).rev() {
        y2[k] = y2[k] * y2[k + 1] + u[k];
    }
}

/// SPLINT: cubic spline interpolation.
fn splint(xa: &[f64], ya: &[f64], y2a: &[f64], x: f64) -> f64 {
    let n = xa.len();
    let mut klo = 0;
    let mut khi = n - 1;
    while khi - klo > 1 {
        let k = (khi + klo) / 2;
        if xa[k] > x {
            khi = k;
        } else {
            klo = k;
        }
    }
    let h = xa[khi] - xa[klo];
    let a = (xa[khi] - x) / h;
    let b = (x - xa[klo]) / h;
    a * ya[klo] + b * ya[khi] + ((a * a * a - a) * y2a[klo] + (b * b * b - b) * y2a[khi]) * h * h / 6.0
}

/// SPLINI: integral of the cubic spline from XA(1) to X.
fn splini(xa: &[f64], ya: &[f64], y2a: &[f64], x: f64) -> f64 {
    let n = xa.len();
    let mut yi = 0.0;
    let mut klo = 0;
    let mut khi = 1;
    while x > xa[klo] && khi < n {
        let xx = if khi < n - 1 { x.min(xa[khi]) } else { x };
        let h = xa[khi] - xa[klo];
        let a = (xa[khi] - xx) / h;
        let b = (xx - xa[klo]) / h;
        let a2 = a * a;
        let b2 = b * b;
        yi += ((1.0 - a2) * ya[klo] / 2.0
            + b2 * ya[khi] / 2.0
            + ((-(1.0 + a2 * a2) / 4.0 + a2 / 2.0) * y2a[klo] + (b2 * b2 / 4.0 - b2 / 2.0) * y2a[khi]) * h * h / 6.0)
            * h;
        klo += 1;
        khi += 1;
    }
    yi
}

/// DNET: turbopause correction (root-mean density).
fn dnet(dd: f64, dm: f64, zhm: f64, xmm: f64, xm: f64) -> f64 {
    let a = zhm / (xmm - xm);
    let mut dd = dd;
    if !(dm > 0.0 && dd > 0.0) {
        if dd == 0.0 && dm == 0.0 {
            dd = 1.0;
        }
        if dm == 0.0 {
            return dd;
        }
        if dd == 0.0 {
            return dm;
        }
    }
    let ylog = a * ln(dm / dd);
    if ylog < -10.0 {
        return dd;
    }
    if ylog > 10.0 {
        return dm;
    }
    dd * pow(1.0 + exp(ylog), 1.0 / a)
}

/// CCOR: chemistry / dissociation correction.
fn ccor(alt: f64, r: f64, h1: f64, zh: f64) -> f64 {
    let e = (alt - zh) / h1;
    let c = if e > 70.0 {
        0.0
    } else if e < -70.0 {
        r
    } else {
        r / (1.0 + exp(e))
    };
    exp(c)
}

/// CCOR2: O and O2 chemistry / dissociation correction.
fn ccor2(alt: f64, r: f64, h1: f64, zh: f64, h2: f64) -> f64 {
    let e1 = (alt - zh) / h1;
    let e2 = (alt - zh) / h2;
    let c = if e1 > 70.0 || e2 > 70.0 {
        0.0
    } else if e1 < -70.0 && e2 < -70.0 {
        r
    } else {
        r / (1.0 + 0.5 * (exp(e1) + exp(e2)))
    };
    exp(c)
}
