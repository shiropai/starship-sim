// D-110 (C44, C105): GFZ Potsdam's combined Kp, ap, Ap and F10.7 file against
// the CelesTrak SW-All rows the repository already uses.
//
// Source: Geomagnetic Observatory Niemegk, GFZ, Kp_ap_Ap_SN_F107_since_1932.txt,
// https://kp.gfz.de/fileadmin/files_for_gfz_cms/Kp_ap_Ap_SN_F107_since_1932.txt
// Format and licence: https://kp.gfz.de/app/format/Kp_ap_Ap_SN_F107_format.txt
// ("CC BY 4.0 except for the sunspot numbers contained in these files, which
// have the CC BY-NC 4.0 license"). The sunspot number column (SN) is dropped on
// extraction and never stored.
//
// D-111: data/entry.yaml space_weather now cites GFZ. A second download
// (manifest_d111.yaml, kp_ap_f107_rows_d111.csv) holds every day of the 81-day
// window centred on each flight's msis_day, so the single-day inputs and the
// 81-day mean F10.7 of every flight are recomputed from stored GFZ rows. GFZ
// marks a day without an F10.7 value with -1 (format description); the mean
// uses the observed days only and lists the missing ones. The CelesTrak rows of
// the D-104 window (sw_rows_d104.csv) are compared separately, their predicted
// (PRD) rows reported apart, and CelesTrak's F10.7_OBS_CENTER81 of each flight
// day (sw_rows_d111.csv, downloaded the same day) is compared with the GFZ mean.
//
// Usage:
//   node tools/c44_gfz_compare.mjs --extract PATH        rows of the downloaded file for every
//                                                        CelesTrak day -> data/reference/space_weather/gfz/ (D-110)
//   node tools/c44_gfz_compare.mjs --extract-d111 PATH   rows for every day of every flight's
//                                                        81-day window and every CelesTrak day (D-111)
//   node tools/c44_gfz_compare.mjs                       write data/reports/c44_gfz_compare.json
//   node tools/c44_gfz_compare.mjs --check               exit 1 if the report is stale
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { parse } from 'yaml';

export const GFZ_DIR = 'data/reference/space_weather/gfz';
export const GFZ_ROWS = `${GFZ_DIR}/kp_ap_f107_rows.csv`;
export const MANIFEST = `${GFZ_DIR}/manifest.yaml`;
export const REPORT = 'data/reports/c44_gfz_compare.json';
export const CELESTRAK = ['data/reference/space_weather/celestrak_sw_rows.csv', 'data/reference/space_weather/celestrak/sw_rows_d97.csv'];
export const GFZ_ROWS_D111 = `${GFZ_DIR}/kp_ap_f107_rows_d111.csv`;
export const MANIFEST_D111 = `${GFZ_DIR}/manifest_d111.yaml`;
export const CELESTRAK_D104 = 'data/reference/space_weather/celestrak/sw_rows_d104.csv';
export const CELESTRAK_D111 = 'data/reference/space_weather/celestrak/sw_rows_d111.csv';
export const ENTRY = 'data/entry.yaml';
/** Half width of the NRLMSISE-00 81-day window centred on the day (F107A, GTD7 header). */
export const HALF_WINDOW = 40;
export const GFZ_COLUMNS = ['date', 'Kp1', 'Kp2', 'Kp3', 'Kp4', 'Kp5', 'Kp6', 'Kp7', 'Kp8', 'ap1', 'ap2', 'ap3', 'ap4', 'ap5', 'ap6', 'ap7', 'ap8', 'Ap', 'F107obs', 'F107adj', 'D'];

function csv(path) {
  const lines = readFileSync(path, 'utf8').split('\n').filter((l) => l.trim() && !l.startsWith('#'));
  const head = lines[0].split(',');
  return lines.slice(1).map((l) => Object.fromEntries(l.split(',').map((c, i) => [head[i], c])));
}

/** CelesTrak rows by date (a date in both files must agree). */
export function celestrakRows(paths = CELESTRAK) {
  const m = new Map();
  for (const p of paths) {
    for (const r of csv(p)) {
      const old = m.get(r.DATE);
      if (old && JSON.stringify(old.row) !== JSON.stringify(r)) throw new Error(`${r.DATE}: CelesTrak files disagree`);
      m.set(r.DATE, { row: r, file: old ? old.file : p });
    }
  }
  return m;
}

/** One data line of the GFZ daily file, sunspot number dropped. */
export function parseGfzLine(line) {
  const f = line.trim().split(/\s+/);
  if (f.length !== 28) throw new Error(`GFZ line has ${f.length} fields: ${line}`);
  const date = `${f[0]}-${f[1]}-${f[2]}`;
  // f[3] days, f[4] days_m, f[5] Bsr, f[6] dB, f[7..14] Kp, f[15..22] ap, f[23] Ap, f[24] SN (dropped), f[25] F10.7obs, f[26] F10.7adj, f[27] D
  return [date, ...f.slice(7, 15), ...f.slice(15, 23), f[23], f[25], f[26], f[27]];
}

export function gfzRows(path = GFZ_ROWS) {
  return new Map(csv(path).map((r) => [r.date, r]));
}

const kpCode = (kp) => Math.round(Number(kp) * 10); // CelesTrak KPn = 10 Kp (thirds rounded)

/** Day-by-day comparison; every CelesTrak day gets an entry. */
export function compare(ct = celestrakRows(), gfz = gfzRows()) {
  const days = [];
  for (const date of [...ct.keys()].sort()) {
    const c = ct.get(date).row;
    const g = gfz.get(date);
    if (!g) {
      days.push({ date, celestrak_file: ct.get(date).file, status: 'missing_in_gfz' });
      continue;
    }
    const diffs = [];
    const cmp = (name, a, b) => {
      if (a !== b) diffs.push({ quantity: name, gfz: a, celestrak: b, difference: Math.round((a - b) * 1000) / 1000 });
    };
    for (let i = 1; i <= 8; i++) {
      cmp(`Kp${i} (x10)`, kpCode(g[`Kp${i}`]), Number(c[`KP${i}`]));
      cmp(`ap${i}`, Number(g[`ap${i}`]), Number(c[`AP${i}`]));
    }
    cmp('Ap', Number(g.Ap), Number(c.AP_AVG));
    cmp('F10.7 observed', Number(g.F107obs), Number(c['F10.7_OBS']));
    cmp('F10.7 adjusted', Number(g.F107adj), Number(c['F10.7_ADJ']));
    days.push({
      date,
      celestrak_file: ct.get(date).file,
      gfz_kp_status: { 0: 'preliminary', 1: 'definitive', 2: 'definitive' }[g.D] ?? `unknown D=${g.D}`,
      celestrak_f107_type: c['F10.7_DATA_TYPE'],
      status: diffs.length ? 'differs' : 'identical',
      differences: diffs,
    });
  }
  const n = (s) => days.filter((d) => d.status === s).length;
  return { days, summary: { days: days.length, identical: n('identical'), differs: n('differs'), missing_in_gfz: n('missing_in_gfz') } };
}

const DAY_MS = 86400000;
export const shiftDay = (day, n) => new Date(Date.parse(`${day}T00:00:00Z`) + n * DAY_MS).toISOString().slice(0, 10);

/** msis_day of every data/entry.yaml space_weather entry. */
export function flightDays(path = ENTRY) {
  const sw = parse(readFileSync(path, 'utf8')).space_weather;
  return Object.fromEntries(Object.entries(sw).filter(([, v]) => v && v.msis_day).map(([k, v]) => [k, String(v.msis_day)]));
}

/** Every day of the 81-day window centred on `day`. */
export const windowDays = (day) => Array.from({ length: 2 * HALF_WINDOW + 1 }, (_, i) => shiftDay(day, i - HALF_WINDOW));

/**
 * NRLMSISE-00 day inputs of `day` from GFZ rows: f107 = observed F10.7 of the
 * previous day, ap = daily Ap of the day, f107a = mean observed F10.7 over the
 * window (days without a value, -1 in the GFZ file, left out and listed).
 * Throws if a needed row is absent.
 */
export function msisInputs(day, gfz) {
  const need = (d) => {
    const r = gfz.get(d);
    if (!r) throw new Error(`${day}: no GFZ row for ${d}`);
    return r;
  };
  const prev = need(shiftDay(day, -1));
  const obs = [];
  const missing = [];
  for (const d of windowDays(day)) {
    const v = Number(need(d).F107obs);
    if (v > 0) obs.push(v);
    else missing.push(d);
  }
  if (!(Number(prev.F107obs) > 0)) throw new Error(`${day}: previous day has no observed F10.7`);
  const sum = obs.reduce((a, b) => a + b, 0);
  return { msis_day: day, f107: Number(prev.F107obs), ap: Number(need(day).Ap), f107a: sum / obs.length, f107a_sum: Math.round(sum * 10) / 10, observed_days: obs.length, missing_days: missing };
}

/** Rows of one CelesTrak CSV by date. */
export const celestrakFile = (path) => new Map(csv(path).map((r) => [r.DATE, r]));

/** The D-104 window rows against GFZ; predicted rows are listed apart, not as differences. */
export function compareD104(gfz) {
  const out = [];
  for (const [date, c] of [...celestrakFile(CELESTRAK_D104)].sort()) {
    const g = gfz.get(date);
    if (!g) {
      out.push({ date, status: 'missing_in_gfz' });
      continue;
    }
    if (c['F10.7_DATA_TYPE'] !== 'OBS') {
      out.push({ date, status: 'celestrak_predicted', celestrak_type: c['F10.7_DATA_TYPE'], celestrak_f107: Number(c['F10.7_OBS']), gfz_f107: Number(g.F107obs) });
      continue;
    }
    const diffs = [];
    if (Number(g.F107obs) !== Number(c['F10.7_OBS'])) diffs.push({ quantity: 'F10.7 observed', gfz: Number(g.F107obs), celestrak: Number(c['F10.7_OBS']) });
    if (Number(g.Ap) !== Number(c.AP_AVG)) diffs.push({ quantity: 'Ap', gfz: Number(g.Ap), celestrak: Number(c.AP_AVG) });
    out.push({ date, status: diffs.length ? 'differs' : 'identical', differences: diffs });
  }
  const n = (s) => out.filter((d) => d.status === s).length;
  return { file: CELESTRAK_D104, days: out, summary: { days: out.length, identical: n('identical'), differs: n('differs'), celestrak_predicted: n('celestrak_predicted'), missing_in_gfz: n('missing_in_gfz') } };
}

/** CelesTrak's CENTER81 of `day`: from the D-111 download, else from the older
 * D-104 one, whose last days are predictions: how many of them fall in the
 * window of `day` is stated. Null if neither holds the day. */
function celestrakCenter81(day, gfzMean, d111, d104) {
  const file = [[CELESTRAK_D111, d111], [CELESTRAK_D104, d104]].find(([, rows]) => rows.has(day));
  if (!file) return null;
  const [path, rows] = file;
  const value = Number(rows.get(day)['F10.7_OBS_CENTER81']);
  const predicted = path === CELESTRAK_D104 ? { predicted_days_in_window: windowDays(day).filter((d) => rows.get(d)?.['F10.7_DATA_TYPE'] === 'PRD').length } : {};
  return { value, file: path, minus_gfz: Math.round((value - gfzMean) * 1000) / 1000, ...predicted };
}

/** Each flight's inputs recomputed from GFZ, against entry.yaml and CelesTrak's CENTER81 of the same day. */
export function flights(gfz = gfzRowsD111(), entry = ENTRY) {
  const doc = parse(readFileSync(entry, 'utf8')).space_weather;
  const [d111, d104] = [celestrakFile(CELESTRAK_D111), celestrakFile(CELESTRAK_D104)];
  return Object.entries(flightDays(entry)).sort(([a], [b]) => a.localeCompare(b, 'en', { numeric: true })).map(([k, day]) => {
    const g = msisInputs(day, gfz);
    return {
      flight: k,
      ...g,
      f107a: Math.round(g.f107a * 1000) / 1000,
      entry_yaml: { f107: doc[k].f107.value, f107a: doc[k].f107a.value, ap: doc[k].ap.value },
      celestrak_center81: celestrakCenter81(day, g.f107a, d111, d104),
    };
  });
}

/** The D-110 GFZ rows against the D-111 download on the days both hold. */
export function downloadsAgree(oldRows = gfzRows(), newRows = gfzRowsD111()) {
  const diffs = [];
  for (const [d, r] of oldRows) {
    const n = newRows.get(d);
    if (!n) {
      diffs.push({ date: d, status: 'missing_in_d111' });
      continue;
    }
    const changed = GFZ_COLUMNS.filter((c) => r[c] !== n[c]);
    if (changed.length) diffs.push({ date: d, status: 'changed', columns: changed, d110_D: r.D, d111_D: n.D });
  }
  return { days: oldRows.size, differences: diffs };
}

export function gfzRowsD111(path = GFZ_ROWS_D111) {
  return gfzRows(path);
}

export function report() {
  const m = parse(readFileSync(MANIFEST, 'utf8'));
  return {
    note: 'D-110 (C44, C105): GFZ Kp_ap_Ap_SN_F107_since_1932.txt (sunspot number not stored) against the CelesTrak SW-All rows in data/reference/space_weather, day by day. Kp compared as 10 Kp rounded, the CelesTrak coding. Written by tools/c44_gfz_compare.mjs.',
    gfz_source: { url: m.url, retrieved: m.retrieved, sha256: m.sha256, licence: m.licence },
    celestrak_files: CELESTRAK,
    ...compare(),
    d111: (() => {
      const m111 = parse(readFileSync(MANIFEST_D111, 'utf8'));
      const g = gfzRowsD111();
      return {
        note: 'D-111: GFZ download of manifest_d111.yaml. flights: NRLMSISE-00 inputs of every data/entry.yaml space_weather day recomputed from the stored GFZ rows (f107 observed F10.7 of the previous day, ap daily Ap, f107a mean observed F10.7 over the 81 days centred on the day, days without a value left out), with entry.yaml and CelesTrak F10.7_OBS_CENTER81 of the same day. d104_window: the CelesTrak rows of sw_rows_d104.csv against GFZ, predicted rows apart. gfz_downloads: the D-110 rows against this download.',
        gfz_source: { url: m111.url, retrieved: m111.retrieved, sha256: m111.sha256 },
        flights: flights(g),
        d104_window: compareD104(g),
        gfz_downloads: downloadsAgree(gfzRows(), g),
      };
    })(),
  };
}

const stringify = (o) => JSON.stringify(o, null, 1) + '\n';

if (import.meta.url === `file://${process.argv[1]}`) {
  const i = process.argv.indexOf('--extract');
  const j = process.argv.indexOf('--extract-d111');
  if (j > 0) {
    const path = process.argv[j + 1];
    const bytes = readFileSync(path);
    const sha = createHash('sha256').update(bytes).digest('hex');
    const want = new Set([...celestrakRows().keys(), ...celestrakFile(CELESTRAK_D104).keys()]);
    for (const day of Object.values(flightDays())) for (const d of windowDays(day)) want.add(d);
    const out = [];
    for (const line of bytes.toString('utf8').split('\n')) {
      if (!line.trim() || line.startsWith('#')) continue;
      const r = parseGfzLine(line);
      if (want.has(r[0])) out.push(r.join(','));
    }
    const head = `# D-111: GFZ Potsdam, Geomagnetic Observatory Niemegk: Kp_ap_Ap_SN_F107_since_1932.txt, rows for every day of\n# the 81-day window centred on each data/entry.yaml space_weather msis_day and every CelesTrak day\n# (tools/c44_gfz_compare.mjs --extract-d111). Full file SHA-256 ${sha}; see manifest_d111.yaml.\n# Licence CC BY 4.0; cite Matzka et al. 2021, Space Weather, doi:10.1029/2020SW002641. The sunspot number column\n# (CC BY-NC 4.0) is not stored. D: 0 Kp preliminary, 1 or 2 Kp definitive. Missing data -1.\n`;
    writeFileSync(GFZ_ROWS_D111, head + GFZ_COLUMNS.join(',') + '\n' + out.join('\n') + '\n');
    console.log(`${out.length} of ${want.size} days written; full file ${bytes.length} B, SHA-256 ${sha}`);
  } else if (i > 0) {
    const path = process.argv[i + 1];
    const bytes = readFileSync(path);
    const sha = createHash('sha256').update(bytes).digest('hex');
    const want = new Set(celestrakRows().keys());
    const out = [];
    for (const line of bytes.toString('utf8').split('\n')) {
      if (!line.trim() || line.startsWith('#')) continue;
      const r = parseGfzLine(line);
      if (want.has(r[0])) out.push(r.join(','));
    }
    const head = `# GFZ Potsdam, Geomagnetic Observatory Niemegk: Kp_ap_Ap_SN_F107_since_1932.txt, rows for the days\n# in the CelesTrak files of data/reference/space_weather (tools/c44_gfz_compare.mjs --extract).\n# Full file SHA-256 ${sha}; see manifest.yaml. Licence CC BY 4.0; cite Matzka et al. 2021,\n# Space Weather, doi:10.1029/2020SW002641. The sunspot number column (CC BY-NC 4.0) is not stored.\n# D: 0 Kp preliminary, 1 or 2 Kp definitive (format description). Missing data -1.\n`;
    writeFileSync(GFZ_ROWS, head + GFZ_COLUMNS.join(',') + '\n' + out.join('\n') + '\n');
    console.log(`${out.length} of ${want.size} days written; full file ${bytes.length} B, SHA-256 ${sha}`);
  } else if (process.argv.includes('--check')) {
    const now = stringify(report());
    if (readFileSync(REPORT, 'utf8') !== now) {
      console.error('report is stale');
      process.exit(1);
    }
    console.log('up to date');
  } else {
    const r = report();
    writeFileSync(REPORT, stringify(r));
    console.log(JSON.stringify(r.summary));
  }
}
