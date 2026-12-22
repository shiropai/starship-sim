// C101 — aerodynamic analog data (spec §16.9), D-95 (Duet): the three NTRS
// papers D-12 cited but did not read: BIBB2011 (Orion hypersonic database),
// SHEA2020 (SLS ascent database), DWW2008 (Ares I SAVANT model).
// Pass (fixed before the data were written, except where marked):
//  (1) each of the three sources is now kind primary, its URL is the PDF
//      link of the read record, and the record gives a SHA-256, a size, the
//      page count and the pages read; the record's DWW2008 capture file is
//      the source's digitized file;
//  (2) every value of the three entries has pages and an uncertainty (analog)
//      or a page note (sourced), and the transcribed values equal the record
//      (a value written into aero_analogs.yaml is a value printed in the paper);
//  (3) a value that was looked for and not found (SLS absolute coefficients)
//      is null, unverified, and its search log names the pages read and the
//      SBU notice;
//  (4) BIBB2011 Table 3 as printed: the RSS column equals sqrt(alt^2 + c2c^2)
//      within the print rounding of all three columns (an arithmetic check of
//      the transcription against the paper's own formula), and the RSS is
//      larger than sigma_ks in every row, as p. 15 states;
//  (5) DWW2008 Figs. 17-21: the record matches the script in its folder, five
//      figures of 18 vertices, each with an uncertainty on both axes no
//      smaller than the calibration residual; vertices 1-17 lie on the
//      plotted axes within it; vertex 18 lies past the right frame by less
//      than 0.02 Mach and repeats the value of vertex 17 (the capture record
//      says so); all five curves share one Mach grid within the summed
//      uncertainties (one table of breakpoints);
//  (6) the C_A peak entered in aero_analogs.yaml is the largest vertex of
//      Fig. 17 within its uncertainty.
//  (7) Chosen after viewing the figures, disclosed: a body of revolution has
//      C_Y_beta = -C_N_alpha and C_My_beta = -C_Mp_alpha (sideslip is the same
//      flow as angle of attack turned 90 deg about the axis; Ares I is
//      axisymmetric up to its protuberances). The digitized curves are checked
//      against this at all 18 vertices within the summed uncertainties. This
//      checks the extraction against physics, not the paper's data source.
// Each rule also runs on a broken copy, which it must reject.
// Report-only (printed, not asserted): the Ares I C_A peak Mach against the
// Ares I-X FTV database and flight peaks of aresix_fig15 (D-12).
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
type Obj = Record<string, unknown>;
const read = (p: string) => parse(readFileSync(`${root}${p}`, 'utf8')) as Obj;
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;
const DIR = 'data/reference/aero_analogs/ntrs_2011_2020_2008';
const REC = `${DIR}/read_record.yaml`;
const DIG = `${DIR}/dww2008_figs17_21.yaml`;
const IDS = ['BIBB2011', 'SHEA2020', 'DWW2008'];
const ENTRIES: [string, string, string][] = [
  ['rarefied', 'orion_bibb2011', 'BIBB2011'],
  ['ascent', 'sls_shea2020', 'SHEA2020'],
  ['ascent', 'ares_i_du_wie_whorton', 'DWW2008'],
];
const doc = () => read('data/aero_analogs.yaml');

// ---- (1) sources and the read record ----
function sourceProblems(d: Obj, rec: Obj): string[] {
  const bad: string[] = [];
  const pdfs = rec.pdfs as Record<string, Obj>;
  for (const id of IDS) {
    const s = (d.sources as Record<string, Obj>)[id];
    const r = pdfs[id];
    if (s.kind !== 'primary') bad.push(`${id}: kind ${String(s.kind)}`);
    if (!r) { bad.push(`${id}: not in the read record`); continue; }
    if (s.url !== r.url) bad.push(`${id}: url differs from the record`);
    if (s.record !== REC) bad.push(`${id}: does not point to the record`);
    if (!/^[0-9a-f]{64}$/.test(String(r.sha256))) bad.push(`${id}: no PDF checksum`);
    if (!(Number.isInteger(r.bytes) && (r.bytes as number) > 0)) bad.push(`${id}: no PDF size`);
    if (!(Number.isInteger(r.pages) && (r.pages as number) > 0)) bad.push(`${id}: no page count`);
    if (typeof r.pages_read !== 'string' || !/^1-\d+/.test(r.pages_read)) bad.push(`${id}: no pages read`);
  }
  const dww = (d.sources as Record<string, Obj>).DWW2008;
  if (dww.digitized !== DIG || pdfs.DWW2008?.digitized !== DIG) bad.push('DWW2008: digitized file not linked');
  return bad;
}

// ---- (2), (3) entry values ----
type Rows = { columns: string[]; rows: unknown[][] };
const cell = (t: Rows, key: string, col: string) => {
  const r = t.rows.find((x) => x[0] === key);
  return r ? (r[t.columns.indexOf(col)] as number) : NaN;
};
/** The value each entry parameter must equal, read from the record or the digitized file. */
function expected(rec: Obj, dig: Dig): Record<string, number> {
  const b = rec.BIBB2011 as Record<string, Rows & Obj>;
  const s = rec.SHEA2020 as Obj;
  const tun = s.tunnels as { mach_tested: number[]; unit_reynolds_per_ft: number[] }[];
  const ca = dig.figures[0].points.slice(0, 17);
  const top = ca.reduce((a, r) => (r[2] > a[2] ? r : a));
  return {
    'rarefied.orion_bibb2011.margin_index': (b.margin_index as Obj).value as number,
    'rarefied.orion_bibb2011.coverage_factor_k': Math.sqrt(3),
    'rarefied.orion_bibb2011.delta_hs_cd': cell(b.fig23_delta_hs, 'CD', 'delta_hs'),
    'rarefied.orion_bibb2011.delta_hs_cl': cell(b.fig23_delta_hs, 'CL', 'delta_hs'),
    'rarefied.orion_bibb2011.delta_hs_cm_cg': cell(b.fig23_delta_hs, 'Cmcg', 'delta_hs'),
    'rarefied.orion_bibb2011.delta_hs_ld': cell(b.fig23_delta_hs, 'L/D', 'delta_hs'),
    'rarefied.orion_bibb2011.sigma_ks_cd': cell(b.table3_altitude_code_to_code, 'CD', 'sigma_ks'),
    'rarefied.orion_bibb2011.sigma_ks_cl': cell(b.table3_altitude_code_to_code, 'CL', 'sigma_ks'),
    'rarefied.orion_bibb2011.sigma_ks_cm_cgx': cell(b.table3_altitude_code_to_code, 'Cmcgx', 'sigma_ks'),
    'rarefied.orion_bibb2011.sigma_grid_cd': cell(b.table2_sigma_grid, 'CD', 'sigma_grid'),
    'rarefied.orion_bibb2011.sigma_grid_cl': cell(b.table2_sigma_grid, 'CL', 'sigma_grid'),
    'rarefied.orion_bibb2011.sigma_grid_cm_cg': cell(b.table2_sigma_grid, 'Cmcg', 'sigma_grid'),
    'rarefied.orion_bibb2011.trim_alpha_variation': ((b.trim as Obj).fig27_trim_alpha_deg_range as Obj).high as number,
    'rarefied.orion_bibb2011.ld_range_at_trim': ((b.trim as Obj).ld_range as Obj).value as number,
    'ascent.sls_shea2020.model_scale': (s.model_scale as Obj).value as number,
    'ascent.sls_shea2020.transonic_tunnel_mach_min': tun[0].mach_tested[0],
    'ascent.sls_shea2020.supersonic_tunnel_mach_max': tun[1].mach_tested[1],
    'ascent.sls_shea2020.tunnel_reynolds_per_foot_min': Math.min(...tun.flatMap((t) => t.unit_reynolds_per_ft)),
    'ascent.sls_shea2020.tunnel_reynolds_per_foot_max': Math.max(...tun.flatMap((t) => t.unit_reynolds_per_ft)),
    'ascent.sls_shea2020.uncertainty_bound_sigma': (s.uncertainty_coverage as Obj).sigma as number,
    'ascent.ares_i_du_wie_whorton.mach_at_ca_peak': top[0],
    'ascent.ares_i_du_wie_whorton.ca_peak': top[2],
  };
}
/** Tolerance of the equality: half the last printed digit of the entry value, or the reading bound of a digitized one. */
function tolerance(path: string, dig: Dig): number {
  if (path.endsWith('mach_at_ca_peak')) return dig.figures[0].points[0][1];
  if (path.endsWith('ca_peak')) return dig.figures[0].points[0][3];
  if (path.endsWith('coverage_factor_k')) return 5e-8;
  return 1e-12;
}

function valueProblems(d: Obj, rec: Obj, dig: Dig): string[] {
  const bad: string[] = [];
  const want = expected(rec, dig);
  const seen = new Set<string>();
  for (const [g, k, id] of ENTRIES) {
    const e = (d[g] as Record<string, Obj>)[k];
    if (!(Array.isArray(e.sources) && e.sources.includes(id))) bad.push(`${g}.${k}: does not cite ${id}`);
    if (typeof e.pages !== 'string' || !/(read|Record|Digitized)/.test(e.pages)) bad.push(`${g}.${k}: pages do not say what was read`);
    for (const [n, v] of Object.entries(e)) {
      if (typeof v !== 'object' || v === null || !('value' in v)) continue;
      const p = `${g}.${k}.${n}`;
      const o = v as Obj;
      if (o.value === null) {
        if (o.status !== 'unverified') bad.push(`${p}: null but ${String(o.status)}`);
        if (typeof o.search_log !== 'string' || !/pp\. 1-\d+/.test(o.search_log) || !/SBU/.test(o.search_log)) bad.push(`${p}: search log names no pages read or no SBU notice`);
        continue;
      }
      seen.add(p);
      if (o.status === 'analog' && (typeof o.uncertainty !== 'string' || typeof o.pages !== 'string' || !/p\. \d+/.test(o.pages))) bad.push(`${p}: no uncertainty or page`);
      if (o.status === 'sourced' && (typeof o.note !== 'string' || !/^p\. \d+/.test(o.note))) bad.push(`${p}: no page`);
      if (!(p in want)) { bad.push(`${p}: not in the record`); continue; }
      if (!(Math.abs((o.value as number) - want[p]) <= tolerance(p, dig))) bad.push(`${p}: ${String(o.value)} is not the record's ${want[p]}`);
    }
  }
  for (const p of Object.keys(want)) if (!seen.has(p)) bad.push(`${p}: missing`);
  return bad;
}

// ---- (4) Table 3 ----
function table3Problems(t: Rows): string[] {
  const bad: string[] = [];
  for (const r of t.rows) {
    const g = (c: string) => r[t.columns.indexOf(c)] as number;
    const [a, c, rss, ks] = ['sigma_alt', 'sigma_c2c', 'rss_alt_c2c', 'sigma_ks'].map(g);
    const [ua, uc, ur] = ['u_print_alt', 'u_print_c2c', 'u_print_rss'].map(g);
    const lo = Math.hypot(a - ua, c - uc);
    const hi = Math.hypot(a + ua, c + uc);
    if (!(rss + ur >= lo && rss - ur <= hi)) bad.push(`${String(r[0])}: RSS ${rss} outside [${lo.toPrecision(3)}, ${hi.toPrecision(3)}]`);
    if (!(rss > ks)) bad.push(`${String(r[0])}: RSS ${rss} not above sigma_ks ${ks}`);
  }
  return bad;
}

// ---- (5)-(7) DWW2008 figures ----
type Fig = {
  figure: number;
  quantity: string;
  axes: { mach: number[]; value: number[] };
  calibration_max_abs_residual: { mach: number; value: number };
  points: [number, number, number, number, number[]][];
};
type Dig = { status: string; source: string; capture: Obj; figures: Fig[] };
// point_columns: [mach, u_mach, value, u_value, vertex_raw]

function figureProblems(t: Dig): string[] {
  const bad: string[] = [];
  if (!/^[0-9a-f]{64}$/.test(String(t.capture.pdf_sha256))) bad.push('capture: no PDF checksum');
  if (typeof t.capture.uncertainty_rule !== 'string') bad.push('capture: no uncertainty rule');
  if (t.status !== 'analog') bad.push('not marked analog');
  const figs = t.figures.map((f) => f.figure).join(',');
  if (figs !== '17,18,19,20,21') bad.push(`figures ${figs}`);
  for (const f of t.figures) {
    const cal = f.calibration_max_abs_residual;
    const [m0, m1] = f.axes.mach;
    const [v0, v1] = f.axes.value;
    if (f.points.length !== 18) { bad.push(`Fig. ${f.figure}: ${f.points.length} points`); continue; }
    f.points.forEach(([m, um, v, uv], i) => {
      const id = `Fig. ${f.figure} #${i + 1}`;
      if (!(um > 0 && um >= cal.mach)) bad.push(`${id}: u_mach ${um} below the calibration residual`);
      if (!(uv > 0 && uv >= cal.value)) bad.push(`${id}: u_value ${uv} below the calibration residual`);
      if (!(v >= v0 - uv && v <= v1 + uv)) bad.push(`${id}: value ${v} off the plotted axis`);
      if (i < 17 && !(m >= m0 - um && m <= m1 + um)) bad.push(`${id}: Mach ${m} off the plotted axis`);
      const ref = t.figures[0].points[i];
      if (Math.abs(m - ref[0]) > um + ref[1]) bad.push(`${id}: Mach ${m} is not the grid Mach ${ref[0]}`);
    });
    const [m18, , v18] = f.points[17];
    const v17 = f.points[16][2];
    if (!(m18 > m1 && m18 - m1 < 0.02 && v18 === v17)) bad.push(`Fig. ${f.figure} #18: not the drawn end just past the frame`);
  }
  return bad;
}

function symmetryProblems(t: Dig): string[] {
  const bad: string[] = [];
  const q = (n: string) => t.figures.find((f) => f.quantity === n) as Fig;
  for (const [a, b] of [['CN_alpha', 'CY_beta'], ['CMp_alpha', 'CMy_beta']]) {
    q(a).points.forEach((r, i) => {
      const s = q(b).points[i];
      if (Math.abs(r[2] + s[2]) > r[3] + s[3]) bad.push(`Mach ${r[0]}: ${b} ${s[2]} is not -${a} (${r[2]})`);
    });
  }
  return bad;
}

describe('C101 D-95: BIBB2011, SHEA2020 and DWW2008 read and transcribed', () => {
  const rec = () => read(REC);
  const dig = () => read(DIG) as unknown as Dig;

  it('(1) the three sources are read primary sources with a checksummed record', () => {
    const d = doc();
    expect(sourceProblems(d, rec())).toEqual([]);
    const b = clone(d);
    const r = clone(rec());
    ((b.sources as Obj).SHEA2020 as Obj).kind = 'primary_cited_not_yet_read';
    ((b.sources as Obj).BIBB2011 as Obj).url = 'https://ntrs.nasa.gov/citations/20110013644';
    ((r.pdfs as Obj).DWW2008 as Obj).sha256 = 'unknown';
    expect(sourceProblems(b, r)).toEqual(['BIBB2011: url differs from the record', 'SHEA2020: kind primary_cited_not_yet_read', 'DWW2008: no PDF checksum']);
  });

  it('(2), (3), (6) every value has pages and an uncertainty and equals the record; what was not found stays null', () => {
    const d = doc();
    const r = rec();
    const g = dig();
    expect(valueProblems(d, r, g)).toEqual([]);
    const b = clone(d);
    const o = (b.rarefied as Obj).orion_bibb2011 as Obj;
    (o.sigma_ks_cl as Obj).value = 0.0025;
    delete (o.delta_hs_cd as Obj).uncertainty;
    const sls = (b.ascent as Obj).sls_shea2020 as Obj;
    (sls.absolute_coefficients as Obj).search_log = 'not found';
    delete sls.model_scale;
    const ares = (b.ascent as Obj).ares_i_du_wie_whorton as Obj;
    (ares.mach_at_ca_peak as Obj).value = 1.40;
    expect(valueProblems(b, r, g)).toEqual([
      'rarefied.orion_bibb2011.delta_hs_cd: no uncertainty or page',
      'rarefied.orion_bibb2011.sigma_ks_cl: 0.0025 is not the record\'s 0.0018',
      'ascent.sls_shea2020.absolute_coefficients: search log names no pages read or no SBU notice',
      'ascent.ares_i_du_wie_whorton.mach_at_ca_peak: 1.4 is not the record\'s 1.4552',
      'ascent.sls_shea2020.model_scale: missing',
    ]);
  });

  it('(4) BIBB2011 Table 3: RSS column within print rounding of sqrt(alt^2 + c2c^2), and above sigma_ks (p. 15)', () => {
    const t = (rec().BIBB2011 as Obj).table3_altitude_code_to_code as Rows;
    expect(table3Problems(t)).toEqual([]);
    const b = clone(t);
    b.rows[0][b.columns.indexOf('rss_alt_c2c')] = 0.0047;
    b.rows[2][b.columns.indexOf('sigma_ks')] = 0.0006;
    expect(table3Problems(b)).toEqual(['CD: RSS 0.0047 outside [0.00329, 0.00343]', 'Cmcgx: RSS 0.00052 not above sigma_ks 0.0006']);
  });

  it('(5) DWW2008 Figs. 17-21: record matches the script, uncertainties, axes, shared Mach grid, drawn end vertex', () => {
    const t = dig();
    expect(t.source).toBe(((doc().sources as Obj).DWW2008 as Obj).url);
    expect(t.capture.pdf_sha256).toBe(((rec().pdfs as Obj).DWW2008 as Obj).sha256);
    const script = readFileSync(`${root}${String(t.capture.script)}`);
    const sha = (x: Buffer) => createHash('sha256').update(x).digest('hex');
    expect(sha(script)).toBe(t.capture.script_sha256);
    expect(sha(Buffer.concat([script, Buffer.from('\n')]))).not.toBe(t.capture.script_sha256);
    expect(figureProblems(t)).toEqual([]);
    const b = clone(t);
    b.figures[1].points[3][3] = 0;
    b.figures[2].points[5][0] = 1.3;
    b.figures[3].points[17][2] = 2.0;
    b.figures[4].points[0][2] = -6.2;
    expect(figureProblems(b)).toEqual([
      'Fig. 18 #4: u_value 0 below the calibration residual',
      'Fig. 19 #6: Mach 1.3 is not the grid Mach 1.053',
      'Fig. 20 #18: not the drawn end just past the frame',
      'Fig. 21 #1: value -6.2 off the plotted axis',
    ]);
  });

  it('(7) chosen after viewing: C_Y_beta = -C_N_alpha and C_My_beta = -C_Mp_alpha (body of revolution) at all 18 vertices', () => {
    const t = dig();
    expect(symmetryProblems(t)).toEqual([]);
    const b = clone(t);
    b.figures[2].points[10][2] = -0.150;
    expect(symmetryProblems(b)).toEqual([`Mach ${t.figures[1].points[10][0]}: CY_beta -0.15 is not -CN_alpha (${t.figures[1].points[10][2]})`]);
  });

  it('report-only: Ares I C_A peak Mach against the Ares I-X peaks (aresix_fig15, D-12)', () => {
    const a = (doc().ascent as Record<string, Obj>);
    const dww = (a.ares_i_du_wie_whorton.mach_at_ca_peak as Obj).value as number;
    const db = (a.ares_ix_databook.mach_at_caf_peak_database as Obj).value as number;
    const fl = (a.ares_ix_databook.mach_at_caf_peak_flight as Obj).value as number;
    console.log(`C101 D-95 (report-only): Ares I SAVANT C_A peak at Mach ${dww}; Ares I-X database ${db}, flight ${fl}`);
    expect(Number.isFinite(dww)).toBe(true);
  });
});
