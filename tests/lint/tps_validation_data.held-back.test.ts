// Holds readings of held-back data (rulings 140 and 141): do not open or search before
// the limits and the inputs of C132 are committed. A failure prints no reading.
// C132 — Shuttle TPS flight temperature validation data (spec §16.9; Duet
// D-47): STS-5 measured temperatures and trajectory digitized from Gong, Ko,
// Quinn & Richards (1987, NASA TM-88278), and the arc-jet search record.
// Pass conditions. Written after the digitized values had been seen. Fixed in
// the working notes before the data were looked at: (3) and (4) (the D-45 and
// D-46 rules, with the side-axis rule of fig. 2 written with the script).
// Chosen after seeing the data, and disclosed as such: the peak checks in (6)
// (the report's stated peaks, a 5 F printed-rounding allowance), the order
// checks in (5) (altitude and velocity fall during entry), and the axis
// allowance of one marker size in (4) (a fig. 22(a) marker sits just past the
// last tick).
// Conditions:
//  (1) every file names its source (title, author, publisher, report, date,
//      NTRS URL, PDF SHA-256 and size, read date), the page offset, and the
//      printed and PDF page of the figure; every temperature file states its
//      heating condition, each statement with its pages, and its measurement
//      location with the figure that shows it;
//  (2) each file names the SHA-256 of every tools/c132_digitize_* script,
//      equal to the files in the repo, and the PDF SHA-256 equals the pinned one;
//  (3) recomputation: the affine map is refitted here from the stored
//      calibration points; its largest residual and scale equal the stored
//      ones, and every value is the map of its stored fit-B pixel; fig. 2
//      altitude and velocity are the side-axis line (refitted here from its
//      ticks) applied to the angle-of-attack value of the pixel;
//  (4) every value carries an uncertainty on both axes by the stated rule and
//      lies on the plotted axes within it and one marker size;
//  (5) excluded markers carry no value and a known reason; markers are in time
//      order; fig. 2 altitude and velocity do not rise with time beyond their
//      uncertainties;
//  (6) the report's stated peaks: no kept marker above the stated peak (fig.
//      17(b), 17(f), 20(a)) beyond its uncertainty plus 5 F, and the fig. 17(b)
//      peak marker equals the stated 1840 F within the same allowance;
//  (7) the arc-jet record is unverified, 【找不到】, holds no value, and lists
//      every candidate with its URL, checksum, pages read and why it was not used.
// Each rule is also run on a broken copy, which it must reject.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect } from 'vitest';
import { parse } from 'yaml';
import { quietIt as it, whole } from './heldBack';

const root = fileURLToPath(new URL('../../', import.meta.url));
type Obj = Record<string, any>;
const DIR = 'data/reference/tps_validation';
const read = (n: string) => whole(`${root}${DIR}/${n}`, parse(readFileSync(`${root}${DIR}/${n}`, 'utf8')) as Obj);
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;
const TRAJ = 'sts5_trajectory_fig2.yaml';
const TEMPS = ['sts5_ws328_v07t9705_fig17b.yaml', 'sts5_ws328_v07t9704_fig17f.yaml', 'sts5_fs877_v09t9201_fig20a.yaml', 'sts5_ws134_v09t9205_fig22a.yaml'];
const FIGS = [TRAJ, ...TEMPS];
const LOG = 'arcjet_li900_search_log.yaml';
const SCRIPTS = ['c132_digitize_common.py', 'c132_digitize_gong1987.py', 'c132_digitize_yaml.py'];
const OFFSET: Record<string, number> = { '19880002647': 2 };
const halfUnit = (n: number) => 0.5 * 10 ** -n + 1e-9;
const REASONS = new Set(['overlap', 'touch', 'ambiguous_shape']);

// ---- (1) sources and heating conditions ----------------------------------------------
function sourceProblems(name: string, d: Obj): string[] {
  const bad: string[] = [];
  const s = d.source ?? {};
  for (const k of ['title', 'author', 'publisher', 'report', 'date', 'url', 'ntrs_id', 'sha256', 'read_date', 'page_offset_note'])
    if (typeof s[k] !== 'string' || !s[k].trim()) bad.push(`${name}: source.${k} missing`);
  if (typeof s.url === 'string' && !(s.url.startsWith('https://ntrs.nasa.gov/') && s.url.includes(s.ntrs_id))) bad.push(`${name}: source.url not the NTRS record`);
  if (typeof s.sha256 === 'string' && !/^[0-9a-f]{64}$/.test(s.sha256)) bad.push(`${name}: source.sha256 malformed`);
  if (!Number.isInteger(s.bytes) || s.bytes <= 0) bad.push(`${name}: source.bytes missing`);
  if (typeof s.read_date === 'string' && !/^\d{4}-\d{2}-\d{2}$/.test(s.read_date)) bad.push(`${name}: read_date not YYYY-MM-DD`);
  const off = OFFSET[s.ntrs_id];
  if (off === undefined) bad.push(`${name}: unknown report ${s.ntrs_id}`);
  else if (s.page_offset_note !== `printed page n is PDF page n+${off}`) bad.push(`${name}: page offset note`);
  const items: [string, Obj][] = [['figure', d.figure ?? {}]];
  (d.heating_condition?.statements ?? []).forEach((st: Obj, i: number) => items.push([`heating statement ${i + 1}`, st]));
  for (const [what, it] of items) {
    if (!Number.isInteger(it.page) || !Number.isInteger(it.pdf_page)) bad.push(`${name}: ${what} page missing`);
    else if (off !== undefined && it.pdf_page - it.page !== off) bad.push(`${name}: ${what} page ${it.page} is not PDF page ${it.pdf_page}`);
  }
  if (d.capture?.pdf_page !== d.figure?.pdf_page) bad.push(`${name}: capture page differs from the figure page`);
  if (name !== TRAJ) {
    const h = d.heating_condition ?? {};
    const st = (h.statements ?? []) as Obj[];
    if (st.length === 0) bad.push(`${name}: no heating condition`);
    for (const [i, x] of st.entries()) if (typeof x.text !== 'string' || x.text.trim().length < 10) bad.push(`${name}: heating statement ${i + 1} has no text`);
    if (typeof h.flight !== 'string' || !h.flight.includes(TRAJ)) bad.push(`${name}: heating condition does not name the digitized trajectory`);
    const loc = d.figure?.location;
    if (typeof loc !== 'string' || !/report fig\. \d+ \(p\. \d+, PDF page \d+\)/.test(loc)) bad.push(`${name}: location without its figure and pages`);
    if (typeof d.figure?.measurement !== 'string' || !/^V0\dT\d{4}$/.test(d.figure.measurement)) bad.push(`${name}: measurement id missing`);
  }
  return bad;
}

// ---- (2) record and scripts ---------------------------------------------------------
const PINNED = readFileSync(`${root}tools/c132_digitize_common.py`, 'utf8');
function scriptProblems(name: string, d: Obj): string[] {
  const bad: string[] = [];
  const c = d.capture ?? {};
  if (!PINNED.includes(d.source?.sha256) || !PINNED.includes(`bytes=${d.source?.bytes}`)) bad.push(`${name}: PDF checksum not the one the scripts pin`);
  if (c.original_figure_committed !== false) bad.push(`${name}: original figure not declared absent`);
  const scripts = (c.scripts ?? []) as { path: string; sha256: string }[];
  const named = scripts.map((s) => s.path).sort();
  if (JSON.stringify(named) !== JSON.stringify(SCRIPTS.map((s) => `tools/${s}`).sort())) bad.push(`${name}: scripts listed ${named.join(', ')}`);
  for (const s of scripts) {
    if (!/^tools\/c132_digitize_[a-z0-9_]+\.py$/.test(s.path) || !existsSync(`${root}${s.path}`)) {
      bad.push(`${name}: script ${s.path} missing`);
      continue;
    }
    const h = createHash('sha256').update(readFileSync(`${root}${s.path}`)).digest('hex');
    if (h !== s.sha256) bad.push(`${name}: ${s.path} checksum differs from the record`);
  }
  return bad;
}

// ---- (3) affine recomputation ---------------------------------------------------------
type Affine = { c: number[][]; resid: [number, number]; scale: [number, number] };
function solve3(A: number[][], y: number[]): number[] {
  const M = A.map((r, i) => [...r, y[i]]);
  for (let i = 0; i < 3; i++) {
    let p = i;
    for (let k = i + 1; k < 3; k++) if (Math.abs(M[k][i]) > Math.abs(M[p][i])) p = k;
    [M[i], M[p]] = [M[p], M[i]];
    for (let k = 0; k < 3; k++) {
      if (k === i) continue;
      const f = M[k][i] / M[i][i];
      for (let j = i; j < 4; j++) M[k][j] -= f * M[i][j];
    }
  }
  return M.map((r, i) => r[3] / r[i]);
}
/** points: [col, row, x, y]; data = [col, row, 1] @ c (c is 3 x 2). */
function fitAffine(points: number[][]): Affine {
  const A = [[0, 0, 0], [0, 0, 0], [0, 0, 0]];
  const b = [[0, 0], [0, 0], [0, 0]];
  for (const [cc, rr, x, y] of points) {
    const p = [cc, rr, 1];
    for (let i = 0; i < 3; i++) {
      for (let j = 0; j < 3; j++) A[i][j] += p[i] * p[j];
      b[i][0] += p[i] * x;
      b[i][1] += p[i] * y;
    }
  }
  const s = [0, 1].map((k) => solve3(A, b.map((r) => r[k])));
  const c = [0, 1, 2].map((i) => [s[0][i], s[1][i]]);
  const resid: [number, number] = [0, 0];
  for (const [cc, rr, x, y] of points) {
    resid[0] = Math.max(resid[0], Math.abs(cc * c[0][0] + rr * c[1][0] + c[2][0] - x));
    resid[1] = Math.max(resid[1], Math.abs(cc * c[0][1] + rr * c[1][1] + c[2][1] - y));
  }
  const det = c[0][0] * c[1][1] - c[0][1] * c[1][0];
  const inv = [[c[1][1] / det, -c[0][1] / det], [-c[1][0] / det, c[0][0] / det]];
  return { c, resid, scale: [Math.hypot(inv[0][0], inv[0][1]), Math.hypot(inv[1][0], inv[1][1])] };
}
const apply = (a: Affine, cc: number, rr: number): [number, number] => [
  cc * a.c[0][0] + rr * a.c[1][0] + a.c[2][0],
  cc * a.c[0][1] + rr * a.c[1][1] + a.c[2][1],
];
/** data units moved by 0.01 px on both pixel axes */
const pxMove = (a: Affine, k: number, px = 0.01) => px * (Math.abs(a.c[0][k]) + Math.abs(a.c[1][k]));

function calibrationProblems(name: string, d: Obj): { bad: string[]; a: Affine } {
  const bad: string[] = [];
  const cal = d.calibration;
  const ax = (cal.columns as string[]).slice(2);
  const pts = (cal.points as number[][]).map((p) => p.map(Number));
  if (pts.length < 6) bad.push(`${name}: ${pts.length} calibration points`);
  const a = fitAffine(pts);
  for (const i of [0, 1]) {
    const r = cal.max_abs_residual[ax[i]];
    if (Math.abs(a.resid[i] - r) > 1e-4 + pxMove(a, i)) bad.push(`${name}: ${ax[i]} residual ${a.resid[i].toPrecision(4)} vs stored ${r}`);
    const s = cal.px_per_unit[ax[i]];
    if (Math.abs(a.scale[i] - s) > 0.01 + 1e-3 * a.scale[i]) bad.push(`${name}: ${ax[i]} scale ${a.scale[i].toFixed(3)} vs stored ${s}`);
  }
  return { bad, a };
}

/** Side axes of fig. 2: the angle-of-attack value of each tick equals the map of its pixel, and the line refits. */
type Side = { k0: number; k1: number; resid: number };
function sideProblems(name: string, d: Obj, a: Affine): { bad: string[]; side: Record<string, Side> } {
  const bad: string[] = [];
  const side: Record<string, Side> = {};
  for (const s of ['altitude', 'velocity']) {
    const sa = d.side_axes?.[s];
    if (!sa) {
      bad.push(`${name}: side axis ${s} missing`);
      continue;
    }
    const t = (sa.ticks as number[][]).map((r) => r.map(Number));
    if (t.length < 4) bad.push(`${name}: ${s} has ${t.length} ticks`);
    for (const [col, row, eq, v] of t) {
      const m = apply(a, col, row)[1];
      if (Math.abs(m - eq) > 5e-5 + pxMove(a, 1)) bad.push(`${name}: ${s} tick ${v} is not the map of its pixel (${m.toFixed(4)} vs ${eq})`);
    }
    const n = t.length;
    const mx = t.reduce((q, r) => q + r[2], 0) / n;
    const my = t.reduce((q, r) => q + r[3], 0) / n;
    const k1 = t.reduce((q, r) => q + (r[2] - mx) * (r[3] - my), 0) / t.reduce((q, r) => q + (r[2] - mx) ** 2, 0);
    const k0 = my - k1 * mx;
    const resid = Math.max(...t.map((r) => Math.abs(k0 + k1 * r[2] - r[3])));
    if (Math.abs(k1 - sa.k1) > 1e-4 * Math.abs(k1)) bad.push(`${name}: ${s} slope ${k1.toFixed(3)} vs stored ${sa.k1}`);
    if (Math.abs(k0 - sa.k0) > 1e-3 * Math.abs(k1)) bad.push(`${name}: ${s} offset ${k0.toFixed(3)} vs stored ${sa.k0}`);
    if (Math.abs(resid - sa.max_abs_residual) > 1e-4 * Math.abs(k1) + 1e-3) bad.push(`${name}: ${s} residual ${resid.toFixed(3)} vs stored ${sa.max_abs_residual}`);
    side[s] = { k0: sa.k0, k1: sa.k1, resid: sa.max_abs_residual };
  }
  return { bad, side };
}

// ---- (3)+(4) points ----------------------------------------------------------------
type Pt = { id: string; series: string; x: number; y: number; ux: number; uy: number; a: number[]; b: number[]; size: number; dec: [number, number] };
const rowsOf = (cols: string[], rows: unknown[][]) => rows.map((r) => Object.fromEntries(cols.map((c, i) => [c, r[i]])) as Obj);
const SIDE_DEC: Record<string, number> = { altitude: 0, velocity: 0, angle_of_attack: 2 };

function points(name: string, d: Obj): Pt[] {
  return rowsOf(d.marker_columns, d.markers).map((r, i) =>
    d.side_axes
      ? { id: `${name}:m${i}`, series: r.series, x: r.t_s, y: r.value, ux: r.u_t_s, uy: r.u_value, a: r.page_A, b: r.page_B, size: r.size_B_px, dec: [2, SIDE_DEC[r.series] ?? 2] }
      : { id: `${name}:m${i}`, series: 'temperature_F', x: r.t_s, y: r.temperature_F, ux: r.u_t_s, uy: r.u_temperature_F, a: r.page_A, b: r.page_B, size: r.size_B_px, dec: [2, 1] },
  );
}

function pointProblems(name: string, d: Obj): string[] {
  const { bad, a } = calibrationProblems(name, d);
  const cal = d.calibration;
  const res = (cal.columns as string[]).slice(2).map((n) => cal.max_abs_residual[n] as number);
  const sides = d.side_axes ? sideProblems(name, d, a) : { bad: [], side: {} as Record<string, Side> };
  bad.push(...sides.bad);
  const ax = d.figure.axes;
  const pts = points(name, d);
  if (pts.length === 0) bad.push(`${name}: no points`);
  for (const p of pts) {
    const side = sides.side[p.series];
    if (d.side_axes && !(p.series in SIDE_DEC)) {
      bad.push(`${p.id}: unknown series ${p.series}`);
      continue;
    }
    const [x, y0] = apply(a, p.b[0], p.b[1]);
    const y = side ? side.k0 + side.k1 * y0 : y0;
    const slope = side ? Math.abs(side.k1) : 1;
    if (Math.abs(x - p.x) > halfUnit(p.dec[0]) + pxMove(a, 0)) bad.push(`${p.id}: t ${p.x} is not the map of its pixel (${x.toFixed(p.dec[0] + 1)})`);
    // the script rounds the angle-of-attack value to 0.001 deg before the side map
    if (Math.abs(y - p.y) > halfUnit(p.dec[1]) + slope * (pxMove(a, 1) + (side ? 5e-4 : 0))) bad.push(`${p.id}: value ${p.y} is not the map of its pixel (${y.toFixed(p.dec[1] + 1)})`);
    // the rule on the angle-of-attack (or temperature) axis; A and B sit on half pixels and are stored exactly
    const rule = (k: 0 | 1) => res[k] + Math.max(2, Math.abs(p.a[k] - p.b[k])) / a.scale[k];
    const want: [number, number] = [rule(0), side ? Math.abs(side.k1) * rule(1) + side.resid : rule(1)];
    const floor: [number, number] = [res[0], side ? side.resid + Math.abs(side.k1) * res[1] : res[1]];
    const got = [p.ux, p.uy];
    for (const k of [0, 1] as const) {
      // stored residuals and scales are rounded (1 % of the pixel term covers it); the script rounds the
      // angle-of-attack bound to 0.001 deg before the side map
      const tol = halfUnit(p.dec[k]) + 0.01 * (want[k] - floor[k]) + (k === 1 && side ? slope * 5e-4 : 0) + 1e-4;
      if (Math.abs(got[k] - want[k]) > tol) bad.push(`${p.id}: u_${k ? 'value' : 't'} ${got[k]} differs from the rule (${want[k].toFixed(p.dec[k] + 1)})`);
      if (!(got[k] >= floor[k] - halfUnit(p.dec[k]))) bad.push(`${p.id}: u_${k ? 'value' : 't'} below the calibration residual`);
    }
    const range = side ? ax[p.series] : ax.y;
    const mx = p.ux + p.size / a.scale[0];
    const my = p.uy + (slope * p.size) / a.scale[1];
    if (!(p.x >= ax.x.min - mx && p.x <= ax.x.max + mx)) bad.push(`${p.id}: t ${p.x} off the plotted axis`);
    if (!(p.y >= range.min - my && p.y <= range.max + my)) bad.push(`${p.id}: value ${p.y} off the plotted axis`);
  }
  return bad;
}

// ---- (5) exclusions and order --------------------------------------------------------
function orderProblems(name: string, d: Obj): string[] {
  const bad: string[] = [];
  for (const [i, e] of ((d.excluded ?? []) as Obj[]).entries()) {
    if (!REASONS.has(e.reason)) bad.push(`${name}: excluded ${i} has reason ${e.reason}`);
    if (e.reason === 'ambiguous_shape' && !d.side_axes) bad.push(`${name}: excluded ${i} ambiguous outside fig. 2`);
    for (const k of ['t_s', 'temperature_F', 'value', 'u_t_s', 'u_value']) if (k in e) bad.push(`${name}: excluded ${i} carries ${k}`);
  }
  const by = new Map<string, Pt[]>();
  for (const p of points(name, d)) by.set(p.series, [...(by.get(p.series) ?? []), p]);
  for (const [s, g] of by) {
    for (let i = 1; i < g.length; i++) {
      if (!(g[i].x > g[i - 1].x)) bad.push(`${name}:${s} marker ${i} out of time order`);
      if ((s === 'altitude' || s === 'velocity') && g[i].y > g[i - 1].y + g[i].uy + g[i - 1].uy) bad.push(`${name}:${s} rises at t ${g[i].x}`);
    }
  }
  return bad;
}

// ---- (6) the report's stated peaks ---------------------------------------------------
const PEAKS: Record<string, number> = { 'sts5_ws328_v07t9705_fig17b.yaml': 1840, 'sts5_ws328_v07t9704_fig17f.yaml': 1400, 'sts5_fs877_v09t9201_fig20a.yaml': 1720 };
const PRINT = 5; // the report gives peaks to the nearest 10 F
function peakProblems(name: string, d: Obj, peak: number, mustReach: boolean): string[] {
  const bad: string[] = [];
  const quoted = (d.figure.report_statements as string[]).some((s) => s.includes(`${peak} F`));
  if (!quoted) bad.push(`${name}: the stated peak ${peak} F is not quoted`);
  const pts = points(name, d);
  for (const p of pts) if (p.y > peak + p.uy + PRINT) bad.push(`${p.id}: ${p.y} F above the stated peak ${peak} F`);
  if (mustReach) {
    const top = pts.reduce((m, p) => (p.y > m.y ? p : m));
    if (Math.abs(top.y - peak) > top.uy + PRINT) bad.push(`${name}: peak marker ${top.y} F is not the stated ${peak} F`);
  }
  return bad;
}

// ---- (7) arc-jet search record ---------------------------------------------------------
function logProblems(d: Obj): string[] {
  const bad: string[] = [];
  if (d.status !== 'unverified') bad.push(`log: status ${d.status}`);
  if (typeof d.verdict !== 'string' || !d.verdict.includes('【找不到】')) bad.push('log: verdict not marked 【找不到】');
  if (typeof d.search_log !== 'string' || d.search_log.length < 100) bad.push('log: search_log missing');
  if (!/^\d{4}-\d{2}-\d{2}$/.test(String(d.read_date))) bad.push('log: read_date');
  const walk = (o: unknown, path: string) => {
    if (o && typeof o === 'object') for (const [k, v] of Object.entries(o)) {
      if (['value', 'values', 'temperature_F', 'markers', 'curves'].includes(k)) bad.push(`log: ${path}${k} holds a value`);
      walk(v, `${path}${k}.`);
    }
  };
  walk(d, '');
  const cands = (d.candidates ?? []) as Obj[];
  if (cands.length === 0) bad.push('log: no candidates');
  for (const c of cands) {
    for (const k of ['title', 'author', 'publisher', 'url', 'sha256', 'pages_read', 'what_it_holds', 'why_not_used'])
      if (typeof c[k] !== 'string' || !c[k].trim()) bad.push(`log: ${c.id} ${k} missing`);
    if (typeof c.url === 'string' && !/^https:\/\/ntrs\.nasa\.gov\/api\/citations\/\d+\/downloads\/\d+\.pdf$/.test(c.url)) bad.push(`log: ${c.id} url not an NTRS download`);
    if (typeof c.sha256 === 'string' && !/^[0-9a-f]{64}$/.test(c.sha256)) bad.push(`log: ${c.id} sha256 malformed`);
    if (!Number.isInteger(c.bytes) || !Number.isInteger(c.pdf_pages)) bad.push(`log: ${c.id} size missing`);
  }
  return bad;
}

describe('C132 Shuttle TPS flight temperature validation data (STS-5, TM-88278)', () => {
  const docs = Object.fromEntries(FIGS.map((n) => [n, read(n)]));
  const log = read(LOG);

  it('(1) every file names its source, the pages, the heating condition and the location', () => {
    for (const n of FIGS) expect(sourceProblems(n, docs[n])).toEqual([]);
    const b = clone(docs['sts5_ws328_v07t9705_fig17b.yaml']);
    b.source.url = 'http://example.org/x.pdf';
    b.figure.pdf_page = 40;
    b.heating_condition.statements[1].pdf_page = 7;
    delete b.source.read_date;
    expect(sourceProblems('b', b)).toEqual([
      'b: source.read_date missing',
      'b: source.url not the NTRS record',
      'b: figure page 37 is not PDF page 40',
      'b: heating statement 2 page 6 is not PDF page 7',
      'b: capture page differs from the figure page',
    ]);
    const c = clone(docs['sts5_fs877_v09t9201_fig20a.yaml']);
    c.heating_condition = { flight: 'STS-5', statements: [] };
    c.figure.location = 'lower glove';
    c.figure.measurement = '';
    c.source.page_offset_note = 'printed page n is PDF page n+3';
    expect(sourceProblems('c', c)).toEqual([
      'c: page offset note',
      'c: no heating condition',
      'c: heating condition does not name the digitized trajectory',
      'c: location without its figure and pages',
      'c: measurement id missing',
    ]);
  });

  it('(2) the record names the scripts and the pinned PDF, and both match', () => {
    for (const n of FIGS) expect(scriptProblems(n, docs[n])).toEqual([]);
    const b = clone(docs[TRAJ]);
    b.capture.scripts[1].sha256 = '0'.repeat(64);
    b.capture.original_figure_committed = true;
    b.source.sha256 = 'f'.repeat(64);
    expect(scriptProblems('b', b)).toEqual([
      'b: PDF checksum not the one the scripts pin',
      'b: original figure not declared absent',
      'b: tools/c132_digitize_gong1987.py checksum differs from the record',
    ]);
    b.capture.scripts.pop();
    expect(scriptProblems('b', b)[2]).toMatch(/scripts listed/);
  });

  it('(3)(4) values recompute from the stored pixels; uncertainties follow the rule', () => {
    for (const n of FIGS) expect(pointProblems(n, docs[n])).toEqual([]);
    const counts = FIGS.map((n) => points(n, docs[n]).length);
    expect(counts.every((c) => c >= 10)).toBe(true);
    console.log(`C132 digitized markers: ${FIGS.map((n, i) => `${n} ${counts[i]}`).join(', ')}`);
    // broken copies: temperature figure
    const b = clone(docs['sts5_ws328_v07t9705_fig17b.yaml']);
    const bc = b.marker_columns as string[];
    b.markers[0][bc.indexOf('temperature_F')] += 3;
    b.markers[1][bc.indexOf('u_temperature_F')] = 1.0;
    b.markers[2][bc.indexOf('u_t_s')] = 5.0; // the 2 px floor dropped
    b.markers[3][bc.indexOf('t_s')] = 3200;
    let got = pointProblems('b', b);
    expect(got.some((s) => s.startsWith('b:m0: value') && s.includes('not the map'))).toBe(true);
    expect(got).toContain('b:m1: u_value 1 differs from the rule (3.77)');
    expect(got).toContain('b:m1: u_value below the calibration residual');
    expect(got.some((s) => s.startsWith('b:m2: u_t 5 differs'))).toBe(true);
    expect(got).toContain('b:m3: t 3200 off the plotted axis');
    const m = clone(docs['sts5_ws134_v09t9205_fig22a.yaml']);
    m.calibration.points[8][3] = 60; // a mislabelled tick moves the map
    expect(pointProblems('m', m).some((s) => s.includes('residual'))).toBe(true);
    // broken copies: trajectory
    const t = clone(docs[TRAJ]);
    const tc = t.marker_columns as string[];
    const alt = (t.markers as unknown[][]).findIndex((r) => r[0] === 'altitude');
    const vel = (t.markers as unknown[][]).findIndex((r) => r[0] === 'velocity');
    const aoa = (t.markers as unknown[][]).findIndex((r) => r[0] === 'angle_of_attack');
    t.markers[alt][tc.indexOf('value')] += 2000;
    t.markers[vel][tc.indexOf('u_value')] = 69; // the side line's residual alone
    t.markers[aoa][tc.indexOf('series')] = 'mach';
    got = pointProblems('t', t);
    expect(got.some((s) => s.startsWith(`t:m${alt}: value`) && s.includes('not the map'))).toBe(true);
    expect(got.some((s) => s.startsWith(`t:m${vel}: u_value 69 differs`))).toBe(true);
    expect(got).toContain(`t:m${aoa}: unknown series mach`);
    const s = clone(docs[TRAJ]);
    s.side_axes.altitude.ticks[2][3] = 310000; // a mislabelled side tick
    s.side_axes.velocity.ticks[0][2] += 0.5; // a tick moved off its pixel
    got = pointProblems('s', s);
    expect(got.some((x) => x.startsWith('s: altitude residual'))).toBe(true);
    expect(got.some((x) => x.startsWith('s: velocity tick 10000 is not the map'))).toBe(true);
  });

  it('(5) excluded markers carry no value; markers in time order; altitude and velocity fall', () => {
    for (const n of FIGS) expect(orderProblems(n, docs[n])).toEqual([]);
    const ex = FIGS.map((n) => (docs[n].excluded as Obj[]).length);
    console.log(`C132 excluded markers: ${FIGS.map((n, i) => `${n} ${ex[i]}`).join(', ')}`);
    const b = clone(docs['sts5_fs877_v09t9201_fig20a.yaml']);
    b.excluded[0].temperature_F = 1700;
    b.excluded[1].reason = 'faint';
    b.excluded[2].reason = 'ambiguous_shape';
    const bc = b.marker_columns as string[];
    b.markers[4][bc.indexOf('t_s')] = b.markers[2][bc.indexOf('t_s')];
    expect(orderProblems('b', b)).toEqual([
      'b: excluded 0 carries temperature_F',
      'b: excluded 1 has reason faint',
      'b: excluded 2 ambiguous outside fig. 2',
      'b:temperature_F marker 4 out of time order',
    ]);
    const t = clone(docs[TRAJ]);
    const tc = t.marker_columns as string[];
    const alts = (t.markers as unknown[][]).map((r, i) => [r, i] as const).filter(([r]) => r[0] === 'altitude');
    const [, i5] = alts[5];
    t.markers[i5][tc.indexOf('value')] = (alts[4][0][tc.indexOf('value')] as number) + 20000;
    expect(orderProblems('t', t).some((s) => s.startsWith('t:altitude rises at t'))).toBe(true);
  });

  it('(6) the peaks the report states: one figure reaches its peak, no marker lies above one', () => {
    for (const [n, peak] of Object.entries(PEAKS)) expect(peakProblems(n, docs[n], peak, n.includes('fig17b'))).toEqual([]);
    const b = clone(docs['sts5_ws328_v07t9704_fig17f.yaml']);
    b.markers[0][(b.marker_columns as string[]).indexOf('temperature_F')] = 1500;
    expect(peakProblems('b', b, 1400, false)).toEqual(['b:m0: 1500 F above the stated peak 1400 F']);
    const c = clone(docs['sts5_ws328_v07t9705_fig17b.yaml']);
    const cc = c.marker_columns as string[];
    const top = (c.markers as number[][]).reduce((m, r, i) => (r[cc.indexOf('temperature_F')] > c.markers[m][cc.indexOf('temperature_F')] ? i : m), 0);
    c.markers.splice(top, 1);
    c.markers.forEach((r: number[]) => (r[cc.indexOf('temperature_F')] = Math.min(r[cc.indexOf('temperature_F')], 1800)));
    expect(peakProblems('c', c, 1840, true)).toEqual(['c: peak marker 1800 F is not the stated 1840 F']);
    expect(peakProblems('c', c, 1850, false)).toEqual(['c: the stated peak 1850 F is not quoted']);
  });

  it('(7) the arc-jet record: unverified, 【找不到】, no value, every candidate sourced', () => {
    expect(logProblems(log)).toEqual([]);
    expect(log.candidates.map((c: Obj) => c.id)).toContain('milhoan1993');
    const b = clone(log);
    b.status = 'digitized';
    b.verdict = 'found';
    b.candidates[0].value = 2300;
    b.candidates[1].url = 'https://example.org/a.pdf';
    delete b.candidates[2].why_not_used;
    expect(logProblems(b)).toEqual([
      'log: status digitized',
      'log: verdict not marked 【找不到】',
      'log: candidates.0.value holds a value',
      `log: ${b.candidates[1].id} url not an NTRS download`,
      `log: ${b.candidates[2].id} why_not_used missing`,
    ]);
  });
});
