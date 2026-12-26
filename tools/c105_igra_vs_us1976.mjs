// C105 report (Duet D-72): Brownsville IGRA radiosonde climatology (D-09,
// data/atmosphere/starbase/igra_usm00072250_stats.json) against the U.S.
// Standard Atmosphere 1976, level by standard pressure level. Report only:
// no atmosphere model is changed.
//
// At each standard pressure level p the standard atmosphere gives one
// geopotential height H_std(p), temperature T_std(p) and density
// rho_std(p) = p M0 / (R* T_std). The radiosonde statistics give, at the same
// p, the mean (all months and each month) of the geopotential height, the
// temperature and the dry-air density p / (R T) that tools/c98_igra.py
// computed per sounding with R = R*/M0 of the same standard. The report gives
//   dT   = mean T - T_std                     [K]
//   drho = mean rho / rho_std - 1             [1]
//   dH   = mean geopotential height - H_std   [m]
// for all months and each month, and the seasonal range (largest minus
// smallest monthly value) with the months where it peaks.
// Because rho is averaged per sounding, mean rho is not p/(R mean T)
// (Jensen's inequality); drho is reported as computed, not derived from dT.
//
// The D-09 data carry the flag 未解釋的系統差 (NCEI cross-check,
// data/reports/c98_ncei_comparison.json); the report copies that flag and its
// source, and must be read with it.
//
// Standard atmosphere constants: U.S. Standard Atmosphere, 1976,
// NOAA-S/T 76-1562 / NASA-TM-X-74335, NTRS 19770009539, Table 2 (R*, g0',
// T0, P0; report p. 2), Table 3 (sea-level composition, M0; report p. 3),
// Table 4 (layer bases and gradients; report p. 3), equations (23a), (33a),
// (33b). The same values as core/src/env/us1976.rs (checked by C09 against
// Table I); this file repeats them so the report does not depend on WASM.
//
// Usage: node tools/c105_igra_vs_us1976.mjs           (writes the report)
//        node tools/c105_igra_vs_us1976.mjs --check   (exit 1 if out of date)
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

export const STATS = 'data/atmosphere/starbase/igra_usm00072250_stats.json';
export const NCEI = 'data/reports/c98_ncei_comparison.json';
export const REPORT = 'data/reports/c105_igra_vs_us1976.json';

/** US 1976 Table 2. */
export const R_STAR = 8.31432e3; // N m / (kmol K)
export const G0 = 9.80665; // m^2 / (s^2 m')
export const R0 = 6.356766e6; // m
export const T0 = 288.15; // K
export const P0 = 1.01325e5; // Pa
/** US 1976 Table 3: [M_i kg/kmol, F_i]. */
export const COMPOSITION = [
  [28.0134, 0.78084], [31.9988, 0.209476], [39.948, 0.00934], [44.00995, 0.000314], [20.183, 0.00001818],
  [4.0026, 0.00000524], [83.8, 0.00000114], [131.3, 0.000000087], [16.04303, 0.000002], [2.01594, 0.0000005],
];
export const M0 = COMPOSITION.reduce((s, [m, f]) => s + m * f, 0);
/** US 1976 Table 4: [H_b m', L_M,b K/m']; the last base is the top (84 852 m'). */
export const LAYERS = [
  [0, -6.5e-3], [11000, 0], [20000, 1e-3], [32000, 2.8e-3], [47000, 0], [51000, -2.8e-3], [71000, -2e-3], [84852, NaN],
];
const K = (G0 * M0) / R_STAR;

/** Temperature and pressure at the base of every layer (top included). */
function bases() {
  const out = [{ h: LAYERS[0][0], t: T0, p: P0 }];
  for (let i = 0; i < LAYERS.length - 1; i++) {
    const [hb, l] = LAYERS[i];
    const dh = LAYERS[i + 1][0] - hb;
    const { t, p } = out[i];
    out.push(l === 0 ? { h: hb + dh, t, p: p * Math.exp((-K * dh) / t) } : { h: hb + dh, t: t + l * dh, p: p * (t / (t + l * dh)) ** (K / l) });
  }
  return out;
}
const BASES = bases();

/** Standard atmosphere at geopotential height h [m'] (0 … 84 852 m'). */
export function atGeopotential(h) {
  if (!(h >= 0 && h <= LAYERS[LAYERS.length - 1][0])) return null;
  let i = 0;
  while (i + 1 < LAYERS.length - 1 && h >= LAYERS[i + 1][0]) i++;
  const [hb, l] = LAYERS[i];
  const { t: tb, p: pb } = BASES[i];
  const dh = h - hb;
  const t = tb + l * dh;
  const p = l === 0 ? pb * Math.exp((-K * dh) / tb) : pb * (tb / t) ** (K / l);
  return { h, t, p, rho: (p * M0) / (R_STAR * t) };
}

/** Geopotential height from geometric altitude z (US 1976 eq. for H). */
export const geopotential = (z) => (R0 * z) / (R0 + z);

/** Standard atmosphere at pressure p [Pa] (the inverse of eqs. 33a, 33b). */
export function atPressure(p) {
  const top = BASES[BASES.length - 1];
  if (!(p <= P0 && p >= top.p)) return null;
  let i = 0;
  while (i + 1 < LAYERS.length - 1 && p <= BASES[i + 1].p) i++;
  const [hb, l] = LAYERS[i];
  const { t: tb, p: pb } = BASES[i];
  let h;
  let t;
  if (l === 0) {
    t = tb;
    h = hb + (tb / K) * Math.log(pb / p);
  } else {
    t = tb * (p / pb) ** (-l / K);
    h = hb + (t - tb) / l;
  }
  return { h, t, p, rho: (p * M0) / (R_STAR * t) };
}

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
const sha256 = (text) => createHash('sha256').update(text).digest('hex');

/** Signed difference of one statistic for all months and each month. */
function diff(level, key, f) {
  const all = level.all_months[key];
  const monthly = level.by_month.map((m) => (m && m[key] && m[key].n > 0 ? { n: m[key].n, value: f(m[key].mean) } : null));
  const present = monthly.map((m, i) => [m, i]).filter(([m]) => m);
  const out = {
    n: all && all.n > 0 ? all.n : 0,
    all_months: all && all.n > 0 ? f(all.mean) : null,
    sd_of_soundings: all && all.n > 0 ? all.sd : null,
    by_month: monthly.map((m) => (m ? m.value : null)),
    by_month_n: monthly.map((m) => (m ? m.n : 0)),
    months_present: present.length,
  };
  if (present.length === 12) {
    const hi = present.reduce((a, b) => (b[0].value > a[0].value ? b : a));
    const lo = present.reduce((a, b) => (b[0].value < a[0].value ? b : a));
    out.seasonal_range = hi[0].value - lo[0].value;
    out.max_month = MONTHS[hi[1]];
    out.min_month = MONTHS[lo[1]];
  } else {
    out.seasonal_range = null;
    out.note = 'not every month has soundings at this level; no seasonal range';
  }
  return out;
}

/** Report from the parsed D-09 statistics and the parsed NCEI cross-check report. */
export function compareReport(stats, ncei, inputs = {}) {
  const levels = [];
  for (const level of stats.levels) {
    if (level.pressure_pa === null || level.pressure_pa === undefined) continue; // surface: no fixed pressure
    const std = atPressure(level.pressure_pa);
    if (!std) {
      levels.push({ level: level.level, pressure_pa: level.pressure_pa, us1976: null, note: 'outside the US 1976 pressure range' });
      continue;
    }
    const row = {
      level: level.level,
      pressure_pa: level.pressure_pa,
      us1976: { geopotential_height_m: std.h, temperature_k: std.t, density_kg_m3: std.rho },
      dT_k: diff(level, 't', (t) => t - std.t),
      drho_rel: diff(level, 'rho', (r) => r / std.rho - 1),
      dH_m: diff(level, 'gph', (h) => h - std.h),
    };
    if (row.dT_k.n < 1000) row.small_sample = `only ${row.dT_k.n} soundings reach this level in the window`;
    levels.push(row);
  }
  const flag = ncei && ncei.meta && ncei.meta.flag ? ncei.meta.flag : null;
  return {
    meta: {
      checkpoint: 'C105',
      dispatch: 'Duet D-72',
      generator: 'tools/c105_igra_vs_us1976.mjs',
      report_only: 'no atmosphere model is changed',
      inputs,
      us1976: 'U.S. Standard Atmosphere, 1976, NOAA-S/T 76-1562 / NASA-TM-X-74335, NTRS 19770009539 (https://ntrs.nasa.gov/citations/19770009539): Table 2 p. 2, Tables 3 and 4 p. 3, eqs. (23a), (33a), (33b); M0 = sum F_i M_i of Table 3',
      igra: stats.meta ? stats.meta.citation : null,
      window_years: stats.meta ? stats.meta.window_years : null,
      definitions: {
        dT_k: 'mean radiosonde temperature at the level minus US 1976 temperature at the same pressure [K]',
        drho_rel: 'mean radiosonde dry-air density p/(R T) (R = R*/M0, water vapour neglected, D-09 【推導】) over US 1976 density at the same pressure, minus 1',
        dH_m: 'mean geopotential height of the level minus US 1976 geopotential height of the same pressure [m]',
        seasonal_range: 'largest minus smallest monthly value (only when all 12 months have soundings)',
        sd_of_soundings: 'standard deviation of the single soundings around the all-months mean (from D-09), for scale',
      },
      surface: 'the surface level is left out: it has no fixed pressure',
    },
    flag,
    flag_source: flag ? `${NCEI} (meta.flag); data/atmosphere/starbase/README.md, "NCEI cross-check result"` : null,
    flag_meaning: flag
      ? 'D-09: the radiosonde means recomputed from the soundings differ systematically from NCEI\'s own monthly means (heights lower by a median 1.5-1.65 m at 300-200 hPa, surface and 1000 hPa temperatures by about 0.23-0.27 K); the cause is not established. Differences below these sizes are not resolved by this report.'
      : null,
    levels,
  };
}

export const render = (report) => JSON.stringify(report, null, 1) + '\n';

export function build(root) {
  const statsText = readFileSync(root + STATS, 'utf8');
  const nceiText = readFileSync(root + NCEI, 'utf8');
  const tool = readFileSync(root + 'tools/c105_igra_vs_us1976.mjs', 'utf8');
  return compareReport(JSON.parse(statsText), JSON.parse(nceiText), {
    [STATS]: sha256(statsText),
    [NCEI]: sha256(nceiText),
    'tools/c105_igra_vs_us1976.mjs': sha256(tool),
  });
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const root = fileURLToPath(new URL('../', import.meta.url));
  const text = render(build(root));
  if (process.argv.includes('--check')) {
    if (readFileSync(root + REPORT, 'utf8') !== text) {
      console.error(`${REPORT} is out of date: run node tools/c105_igra_vs_us1976.mjs`);
      process.exit(1);
    }
  } else {
    writeFileSync(root + REPORT, text);
  }
  const r = JSON.parse(text);
  for (const l of r.levels) {
    if (!l.us1976) continue;
    const f = (x, d) => (x === null || x === undefined ? '  -  ' : x.toFixed(d));
    console.log(
      `${l.level.padStart(8)} H_std ${f(l.us1976.geopotential_height_m, 0).padStart(6)} T_std ${f(l.us1976.temperature_k, 2)}  dT ${f(l.dT_k.all_months, 2).padStart(7)} (season ${f(l.dT_k.seasonal_range, 2)})  drho ${f(100 * (l.drho_rel.all_months ?? NaN), 2).padStart(6)} %  dH ${f(l.dH_m.all_months, 1).padStart(7)}  n ${l.dT_k.n}`,
    );
  }
  console.log(`flag: ${r.flag}`);
}
