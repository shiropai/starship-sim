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
// Usage:
//   node tools/c44_gfz_compare.mjs --extract PATH   rows of the downloaded file for every
//                                                   CelesTrak day -> data/reference/space_weather/gfz/
//   node tools/c44_gfz_compare.mjs                  write data/reports/c44_gfz_compare.json
//   node tools/c44_gfz_compare.mjs --check          exit 1 if the report is stale
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync } from 'node:fs';
import { parse } from 'yaml';

export const GFZ_DIR = 'data/reference/space_weather/gfz';
export const GFZ_ROWS = `${GFZ_DIR}/kp_ap_f107_rows.csv`;
export const MANIFEST = `${GFZ_DIR}/manifest.yaml`;
export const REPORT = 'data/reports/c44_gfz_compare.json';
export const CELESTRAK = ['data/reference/space_weather/celestrak_sw_rows.csv', 'data/reference/space_weather/celestrak/sw_rows_d97.csv'];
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

export function report() {
  const m = parse(readFileSync(MANIFEST, 'utf8'));
  return {
    note: 'D-110 (C44, C105): GFZ Kp_ap_Ap_SN_F107_since_1932.txt (sunspot number not stored) against the CelesTrak SW-All rows in data/reference/space_weather, day by day. Kp compared as 10 Kp rounded, the CelesTrak coding. Written by tools/c44_gfz_compare.mjs.',
    gfz_source: { url: m.url, retrieved: m.retrieved, sha256: m.sha256, licence: m.licence },
    celestrak_files: CELESTRAK,
    ...compare(),
  };
}

const stringify = (o) => JSON.stringify(o, null, 1) + '\n';

if (import.meta.url === `file://${process.argv[1]}`) {
  const i = process.argv.indexOf('--extract');
  if (i > 0) {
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
