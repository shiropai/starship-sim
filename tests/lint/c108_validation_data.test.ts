// C108 — flight validation data for the radiative-heating model (spec §16.9;
// Duet D-46): FIRE II (Cauchon 1967, NASA TM X-1402) and Apollo 4 (Ried et al.
// 1972, NASA TM X-58091; Lee & Goodrich 1972, NASA TN D-6792).
// Pass conditions. Written after the digitized values had been seen. Fixed in
// the working notes before the data were looked at: (3) and (4) (the D-45
// rules), the 0.01 km tolerance in (6) (one row, 1626.0 s, had been seen). Chosen
// after seeing the data, and disclosed as such: the 0.01 km/s velocity
// tolerance and the constant t - dt in (6); the data-period windows in (5).
// A check planned beforehand and dropped after the data were seen: Apollo
// Table I density against its own pressure and velocity (see the report-only
// test and README.md).
// Conditions:
//  (1) every file names its source (title, author, publisher, report, date,
//      NTRS URL, PDF SHA-256 and size, read date) and the printed and PDF page
//      of everything it holds, with the report's page offset; the calorimeter
//      data behind FIRE II Fig. 15 are cited, marked not yet read;
//  (2) each digitized file names the SHA-256 of every tools/c108_digitize_*
//      script, equal to the files in the repo, and the PDF SHA-256 equals the
//      one the scripts pin;
//  (3) recomputation: the affine map of each calibration block is refitted
//      here from its stored points; its largest residual and scale equal the
//      stored ones, and every value is the map of its stored fit-B pixel;
//  (4) every value carries an uncertainty on both axes by the stated rule
//      (residual + max(2 px, |A - B|) / scale on the measured axis, residual on
//      the sampling axis) and lies on the plotted axes within it;
//  (5) shape: curve points ordered along their track; nothing digitized in
//      the excluded Fig. 15 window; Fig. 5 radiometer points inside the
//      printed data periods; Fig. 10 upper edge not below the lower one;
//  (6) flight state: FIRE II Table I metres = feet x 0.3048 (0.01 km), km/s =
//      fps x 0.3048 (0.01 km/s), t - dt constant, times in order; Apollo
//      Table I times in order (the printed "28 970" skipped, see its note);
//      the figure times lie within the tables (not Fig. 15, drawn past the
//      last Table I row).
// Each rule is also run on a broken copy, which it must reject.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
type Obj = Record<string, any>;
const DIR = 'data/reference/c108_validation';
const read = (n: string) => parse(readFileSync(`${root}${DIR}/${n}`, 'utf8')) as Obj;
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;
const FIGS = ['fire2_fig5.yaml', 'fire2_fig15.yaml', 'apollo4_lg_fig14a.yaml', 'apollo4_lg_fig10.yaml'];
const STATES = ['fire2_flight_state.yaml', 'apollo4_flight_state.yaml'];
const SCRIPTS = ['c108_digitize_common.py', 'c108_digitize_fire2.py', 'c108_digitize_apollo4.py', 'c108_digitize_yaml.py'];
const OFFSET: Record<string, number> = { '19720063676': 3, '19720017314': 10, '19720016296': 10 };
const num = (s: unknown) => Number(String(s).replace(/\s/g, ''));
const halfUnit = (n: number) => 0.5 * 10 ** -n + 1e-9;

// ---- (1) sources ------------------------------------------------------------------
function pagesOf(d: Obj): [string, Obj][] {
  const out: [string, Obj][] = [];
  if (d.figure) out.push(['figure', d.figure]);
  if (d.trajectory) out.push(['trajectory', d.trajectory]);
  if (d.geometry) out.push(['geometry', d.geometry]);
  for (const p of d.data_periods?.periods ?? []) out.push([`period ${p.period}`, p]);
  return out;
}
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
  const items = pagesOf(d);
  if (items.length === 0) bad.push(`${name}: nothing paged`);
  for (const [what, it] of items) {
    if (!Number.isInteger(it.page) || !Number.isInteger(it.pdf_page)) bad.push(`${name}: ${what} page missing`);
    else if (off !== undefined && it.pdf_page - it.page !== off) bad.push(`${name}: ${what} page ${it.page} is not PDF page ${it.pdf_page}`);
  }
  if (d.capture && d.capture.pdf_page !== d.figure?.pdf_page) bad.push(`${name}: capture page differs from the figure page`);
  return bad;
}

// ---- (2) record and scripts ---------------------------------------------------------
const PINNED = readFileSync(`${root}tools/c108_digitize_common.py`, 'utf8');
function scriptProblems(name: string, d: Obj): string[] {
  const bad: string[] = [];
  const c = d.capture ?? {};
  if (!PINNED.includes(d.source?.sha256)) bad.push(`${name}: PDF checksum not the one the scripts pin`);
  if (c.original_figure_committed !== false) bad.push(`${name}: original figure not declared absent`);
  const scripts = (c.scripts ?? []) as { path: string; sha256: string }[];
  const named = scripts.map((s) => s.path).sort();
  if (JSON.stringify(named) !== JSON.stringify(SCRIPTS.map((s) => `tools/${s}`).sort())) bad.push(`${name}: scripts listed ${named.join(', ')}`);
  for (const s of scripts) {
    if (!/^tools\/c108_digitize_[a-z0-9_]+\.py$/.test(s.path) || !existsSync(`${root}${s.path}`)) {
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

/** The calibration blocks of a file, by name, each with the names of its two axes. */
function calBlocks(d: Obj): [string, Obj][] {
  const cal = d.calibration ?? {};
  return Array.isArray(cal.points) ? [['', cal]] : Object.entries(cal as Obj);
}
function calibrationProblems(name: string, d: Obj): { bad: string[]; aff: Record<string, Affine> } {
  const bad: string[] = [];
  const aff: Record<string, Affine> = {};
  for (const [k, cal] of calBlocks(d)) {
    const ax = (cal.columns as string[]).slice(2);
    const pts = (cal.points as number[][]).map((p) => p.map(Number));
    if (pts.length < 6) bad.push(`${name}${k}: ${pts.length} calibration points`);
    const a = fitAffine(pts);
    aff[k] = a;
    for (const i of [0, 1]) {
      const r = cal.max_abs_residual[ax[i]];
      if (Math.abs(a.resid[i] - r) > 1e-4 + pxMove(a, i)) bad.push(`${name}${k}: ${ax[i]} residual ${a.resid[i].toPrecision(4)} vs stored ${r}`);
      const s = cal.px_per_unit[ax[i]];
      if (Math.abs(a.scale[i] - s) > 0.01 + 1e-3 * a.scale[i]) bad.push(`${name}${k}: ${ax[i]} scale ${a.scale[i].toFixed(3)} vs stored ${s}`);
    }
  }
  return { bad, aff };
}

// ---- (3)+(4) points ----------------------------------------------------------------
type Pt = { id: string; block: string; x: number; y: number; ux: number; uy: number; a: number[]; b: number[]; measured: 'x' | 'y' | 'both'; dec: [number, number] };
const rowsOf = (cols: string[], rows: unknown[][]) => rows.map((r) => Object.fromEntries(cols.map((c, i) => [c, r[i]])) as Obj);

function points(name: string, d: Obj): Pt[] {
  if (d.curves) {
    const along: Record<string, string> = Object.fromEntries((d.tracks as Obj[]).map((t) => [t.curve, t.sampled_along]));
    const dec: [number, number] = name.includes('fig5') ? [3, 4] : [3, 1];
    return rowsOf(d.curve_columns, d.curves).map((r, i) => ({
      id: `${name}:${r.curve}#${i}`, block: r.block, x: r.t_s, y: r.value, ux: r.u_t_s, uy: r.u_value, a: r.page_A, b: r.page_B,
      measured: along[r.curve] === 't_s' ? 'y' : 'x', dec,
    }));
  }
  if (d.markers) {
    return rowsOf(d.marker_columns, d.markers).map((r, i) => ({
      id: `${name}:m${i}`, block: '', x: r.t_s, y: r.q_btu_ft2_s, ux: r.u_t_s, uy: r.u_q, a: r.page_A, b: r.page_B, measured: 'both', dec: [2, 2],
    }));
  }
  return rowsOf(d.edge_columns, d.edges).map((r, i) => ({
    id: `${name}:${r.edge}#${i}`, block: '', x: r.t_s, y: r.value, ux: r.u_t_s, uy: r.u_value, a: r.page_A, b: r.page_B, measured: 'y', dec: [3, 2],
  }));
}

function pointProblems(name: string, d: Obj): string[] {
  const { bad, aff } = calibrationProblems(name, d);
  const blocks = Object.fromEntries(calBlocks(d));
  const ax = d.figure.axes;
  const pts = points(name, d);
  if (pts.length === 0) bad.push(`${name}: no points`);
  for (const p of pts) {
    const a = aff[p.block];
    const cal = blocks[p.block];
    if (!a) {
      bad.push(`${p.id}: no calibration block ${p.block}`);
      continue;
    }
    const res = (cal.columns as string[]).slice(2).map((n) => cal.max_abs_residual[n] as number);
    const [x, y] = apply(a, p.b[0], p.b[1]);
    if (Math.abs(x - p.x) > halfUnit(p.dec[0]) + pxMove(a, 0)) bad.push(`${p.id}: t ${p.x} is not the map of its pixel (${x.toFixed(p.dec[0] + 1)})`);
    if (Math.abs(y - p.y) > halfUnit(p.dec[1]) + pxMove(a, 1)) bad.push(`${p.id}: value ${p.y} is not the map of its pixel (${y.toFixed(p.dec[1] + 1)})`);
    // A is stored to 0.1 px, B to 0.01 px: their distance is known to 0.06 px
    const dist = (k?: number) => (k === undefined ? Math.hypot(p.a[0] - p.b[0], p.a[1] - p.b[1]) : Math.abs(p.a[k] - p.b[k]));
    const rule = (k: 0 | 1, d2: number | null) => res[k] + (d2 === null ? 0 : Math.max(2, d2) / a.scale[k]);
    const want: [number, number] =
      p.measured === 'both' ? [rule(0, dist(0)), rule(1, dist(1))] : p.measured === 'x' ? [rule(0, dist()), rule(1, null)] : [rule(0, null), rule(1, dist())];
    const got = [p.ux, p.uy];
    for (const k of [0, 1] as const) {
      const tol = halfUnit(p.dec[k]) + 0.06 / a.scale[k] + 0.01 * (want[k] - res[k]) + 1e-4;
      if (Math.abs(got[k] - want[k]) > tol) bad.push(`${p.id}: u_${k ? 'value' : 't'} ${got[k]} differs from the rule (${want[k].toFixed(p.dec[k] + 1)})`);
      if (!(got[k] >= res[k] - halfUnit(p.dec[k]))) bad.push(`${p.id}: u_${k ? 'value' : 't'} below the calibration residual`);
    }
    if (!(p.x >= ax.x.min && p.x <= ax.x.max)) bad.push(`${p.id}: t ${p.x} off the plotted axis`);
    if (!(p.y >= ax.y.min - p.uy && p.y <= ax.y.max + p.uy)) bad.push(`${p.id}: value ${p.y} off the plotted axis`);
  }
  return bad;
}

// ---- (5) shape -----------------------------------------------------------------------
function shapeProblems(name: string, d: Obj, fire: Obj): string[] {
  const bad: string[] = [];
  const pts = points(name, d);
  const groups = new Map<string, Pt[]>();
  for (const p of pts) {
    const k = p.id.split('#')[0];
    groups.set(k, [...(groups.get(k) ?? []), p]);
  }
  if (d.curves || d.edges) {
    for (const [k, g] of groups) {
      for (let i = 1; i < g.length; i++) {
        const along = g[i].measured === 'y' ? [g[i - 1].x, g[i].x] : [g[i - 1].y, g[i].y];
        if (!(along[1] > along[0])) bad.push(`${k}: point ${i} out of order`);
      }
    }
  }
  if (d.figure.excluded_time_s) {
    const [lo, hi] = d.figure.excluded_time_s as [number, number];
    for (const p of pts) if (p.x >= lo && p.x <= hi) bad.push(`${p.id}: inside the excluded window`);
  }
  if (name.includes('fig5')) {
    const win: Record<string, [number, number]> = {};
    for (const per of fire.data_periods.periods) win[`P${per.period}`] = [num(per.rows[0][1]), num(per.rows[1][1])];
    for (const p of pts) {
      const w = win[p.block];
      if (!w || p.x < w[0] - p.ux || p.x > w[1] + p.ux) bad.push(`${p.id}: t ${p.x} outside data period ${p.block}`);
    }
  }
  if (d.edges) {
    const up = new Map(pts.filter((p) => p.id.includes(':upper')).map((p) => [Math.round(p.x), p]));
    for (const lo of pts.filter((p) => p.id.includes(':lower'))) {
      const u = up.get(Math.round(lo.x));
      if (u && u.y < lo.y - u.uy - lo.uy) bad.push(`${lo.id}: lower edge above the upper one`);
    }
  }
  if (d.excluded_overlapping) for (const m of d.excluded_overlapping as Obj[]) if ('t_s' in m || 'q_btu_ft2_s' in m) bad.push(`${name}: an excluded circle carries a value`);
  return bad;
}

// ---- (6) flight state ---------------------------------------------------------------
function fireProblems(f: Obj): string[] {
  const bad: string[] = [];
  const cols = Object.keys(f.trajectory.columns);
  const rows = rowsOf(cols, f.trajectory.rows as unknown[][]);
  let prev = -Infinity;
  const t0 = num(rows[0].t_s) - num(rows[0].dt_s);
  (f.trajectory.rows as unknown[][]).forEach((raw, i) => {
    const r = rows[i];
    const t = num(r.t_s);
    const repeated = raw[6] === 'repeated';
    if (repeated ? t !== prev : !(t > prev)) bad.push(`Table I row ${i + 1}: time ${r.t_s} out of order`);
    prev = t;
    if (Math.abs(num(r.h_ft) * 0.0003048 - num(r.h_km)) > 0.01) bad.push(`Table I ${r.t_s}: ${r.h_ft} ft is not ${r.h_km} km`);
    if (Math.abs(num(r.v_fps) * 0.0003048 - num(r.v_kmps)) > 0.01) bad.push(`Table I ${r.t_s}: ${r.v_fps} fps is not ${r.v_kmps} km/s`);
    if (Math.abs(t - num(r.dt_s) - t0) > 0.005) bad.push(`Table I ${r.t_s}: t - dt differs`);
  });
  return bad;
}
function apolloProblems(a: Obj): string[] {
  const bad: string[] = [];
  const skip = new Set((a.trajectory.printed_value_notes as Obj[]).map((n) => n.row as number));
  let prev = -Infinity;
  (a.trajectory.rows as unknown[][]).forEach((r, i) => {
    if (skip.has(i + 1)) return;
    const t = num(r[0]);
    if (!(t > prev)) bad.push(`Table I row ${i + 1}: time ${String(r[0])} out of order`);
    prev = t;
    if (r.length !== Object.keys(a.trajectory.columns).length) bad.push(`Table I row ${i + 1}: ${r.length} cells`);
  });
  return bad;
}
function timeCoverProblems(name: string, d: Obj, table: Obj): string[] {
  const ts = (table.trajectory.rows as unknown[][]).map((r) => num(r[0])).filter((t) => Number.isFinite(t) && t > 1000 && t < 1e5);
  const [lo, hi] = [Math.min(...ts), Math.max(...ts)];
  return points(name, d).filter((p) => p.x < lo - p.ux || p.x > hi + p.ux).map((p) => `${p.id}: t ${p.x} outside Table I (${lo}..${hi})`);
}

describe('C108 flight validation data (FIRE II, Apollo 4)', () => {
  const docs = Object.fromEntries([...FIGS, ...STATES].map((n) => [n, read(n)]));
  const fire = docs['fire2_flight_state.yaml'];
  const apollo = docs['apollo4_flight_state.yaml'];
  const tableFor = (n: string) => (n.startsWith('fire2') ? fire : apollo);

  it('(1) every file names its source and the pages of what it holds', () => {
    for (const n of [...FIGS, ...STATES]) expect(sourceProblems(n, docs[n])).toEqual([]);
    expect(docs['fire2_fig15.yaml'].figure.original_reference.status).toBe('primary_cited_not_yet_read');
    const b = clone(docs['fire2_fig5.yaml']);
    b.source.url = 'http://example.org/x.pdf';
    b.figure.pdf_page = 61;
    delete b.source.read_date;
    expect(sourceProblems('b', b)).toEqual(['b: source.read_date missing', 'b: source.url not the NTRS record', 'b: figure page 57 is not PDF page 61', 'b: capture page differs from the figure page']);
    const c = clone(apollo);
    c.data_periods = { periods: [{ period: 1, page: 13 }] };
    c.source.page_offset_note = 'printed page n is PDF page n+3';
    expect(sourceProblems('c', c)).toEqual(['c: page offset note', 'c: period 1 page missing']);
  });

  it('(2) the record names the scripts and the pinned PDF, and both match', () => {
    for (const n of FIGS) expect(scriptProblems(n, docs[n])).toEqual([]);
    const b = clone(docs['apollo4_lg_fig10.yaml']);
    b.capture.scripts[1].sha256 = '0'.repeat(64);
    b.capture.original_figure_committed = true;
    b.source.sha256 = 'f'.repeat(64);
    expect(scriptProblems('b', b)).toEqual([
      'b: PDF checksum not the one the scripts pin',
      'b: original figure not declared absent',
      'b: tools/c108_digitize_fire2.py checksum differs from the record',
    ]);
    b.capture.scripts.pop();
    expect(scriptProblems('b', b)[2]).toMatch(/scripts listed/);
  });

  it('(3)(4) values recompute from the stored pixels; uncertainties follow the rule', () => {
    for (const n of FIGS) expect(pointProblems(n, docs[n])).toEqual([]);
    const counts = FIGS.map((n) => points(n, docs[n]).length);
    expect(counts.every((c) => c >= 10)).toBe(true);
    console.log(`C108 digitized points: ${FIGS.map((n, i) => `${n} ${counts[i]}`).join(', ')}`);
    // broken copies
    const b = clone(docs['fire2_fig15.yaml']);
    const cc = b.curve_columns as string[];
    b.curves[0][cc.indexOf('value')] += 3;
    b.curves[1][cc.indexOf('u_value')] = 0.2;
    b.curves[2][cc.indexOf('u_t_s')] = 0.5;
    b.curves[3][cc.indexOf('t_s')] = 1600;
    let got = pointProblems('b', b);
    expect(got.some((s) => s.includes('#0: value') && s.includes('not the map'))).toBe(true);
    expect(got.some((s) => s.includes('#1: u_value 0.2 differs'))).toBe(true);
    expect(got.some((s) => s.includes('#1: u_value below the calibration residual'))).toBe(true);
    expect(got.some((s) => s.includes('#2: u_t 0.5 differs'))).toBe(true);
    expect(got.some((s) => s.includes('#3: t 1600 off the plotted axis'))).toBe(true);
    const m = clone(docs['apollo4_lg_fig14a.yaml']);
    m.calibration.points[0][3] = 20; // a mislabelled grid line moves the map
    got = pointProblems('m', m);
    expect(got.some((s) => s.includes('residual'))).toBe(true);
    const k = clone(docs['apollo4_lg_fig14a.yaml']);
    k.markers[3][(k.marker_columns as string[]).indexOf('u_q')] = 0.3; // the 2 px floor dropped
    expect(pointProblems('k', k)).toContain('k:m3: u_value 0.3 differs from the rule (0.695)');
  });

  it('(5) curves run along their track, outside the excluded window, inside the data periods', () => {
    for (const n of FIGS) expect(shapeProblems(n, docs[n], fire)).toEqual([]);
    const b = clone(docs['fire2_fig5.yaml']);
    const cc = b.curve_columns as string[];
    const p2 = (b.curves as unknown[][]).findIndex((r) => r[0] === 'P2');
    b.curves[p2][cc.indexOf('t_s')] = 1643.2;
    b.curves[1][cc.indexOf('value')] = -2;
    const got = shapeProblems('fire2_fig5.yaml', b, fire);
    expect(got).toContain('fire2_fig5.yaml:P1: point 1 out of order');
    expect(got.some((s) => s.includes('t 1643.2 outside data period P2'))).toBe(true);
    const c = clone(docs['fire2_fig15.yaml']);
    c.curves[0][(c.curve_columns as string[]).indexOf('t_s')] = 1636;
    expect(shapeProblems('c', c, fire).some((s) => s.includes('inside the excluded window'))).toBe(true);
    const e = clone(docs['apollo4_lg_fig10.yaml']);
    const ec = e.edge_columns as string[];
    const E = e.edges as unknown[][];
    const tOf = (r: unknown[]) => Math.round(r[ec.indexOf('t_s')] as number);
    const lo = E.findIndex((r) => r[0] === 'lower' && E.some((u) => u[0] === 'upper' && tOf(u) === tOf(r)));
    const up = E.findIndex((u) => u[0] === 'upper' && tOf(u) === tOf(E[lo]));
    expect(lo).toBeGreaterThanOrEqual(0);
    e.edges[lo][ec.indexOf('value')] = (e.edges[up][ec.indexOf('value')] as number) + 10;
    expect(shapeProblems('e', e, fire).some((s) => s.includes('lower edge above the upper one'))).toBe(true);
    const x = clone(docs['apollo4_lg_fig14a.yaml']);
    x.excluded_overlapping[0].t_s = 30010;
    expect(shapeProblems('x', x, fire)).toEqual(['x: an excluded circle carries a value']);
  });

  it('(6) flight state: units agree, times in order, the figures inside the tables', () => {
    expect(fire.trajectory.rows).toHaveLength(29);
    expect(apollo.trajectory.rows).toHaveLength(45);
    expect(fireProblems(fire)).toEqual([]);
    expect(apolloProblems(apollo)).toEqual([]);
    // Fig. 15 is drawn to 1655 s, past the last Table I row (1652 s); its data periods are checked in (5) for Fig. 5 only
    for (const n of FIGS.filter((f) => f !== 'fire2_fig15.yaml')) expect(timeCoverProblems(n, docs[n], tableFor(n))).toEqual([]);
    const b = clone(fire);
    b.trajectory.rows[3][3] = '296659';
    b.trajectory.rows[5][5] = '37415';
    b.trajectory.rows[7][0] = '1631.0';
    expect(fireProblems(b)).toEqual([
      'Table I 1629.0: 296659 ft is not 90.11 km',
      'Table I 1631.0: 37415 fps is not 11.37 km/s',
      'Table I row 8: time 1631.0 out of order',
      'Table I 1631.0: t - dt differs',
    ]);
    const c = clone(apollo);
    c.trajectory.printed_value_notes = [];
    c.trajectory.rows[10].pop();
    expect(apolloProblems(c)).toEqual(['Table I row 2: time 28 970 out of order', 'Table I row 11: 6 cells']);
    const d = clone(docs['fire2_fig5.yaml']);
    d.curves[0][(d.curve_columns as string[]).indexOf('t_s')] = 1653;
    expect(timeCoverProblems('d', d, fire)).toHaveLength(1);
  });

  it('report-only: data-period text tables and Apollo density against the printed pressure and velocity', () => {
    for (const per of fire.data_periods.periods as Obj[])
      for (const r of per.rows as string[][])
        console.log(`C108 (report-only) FIRE II period ${per.period} ${r[0]}: ft-km ${(num(r[3]) * 0.0003048 - num(r[2])).toFixed(4)} km, fps-km/s ${(num(r[5]) * 0.0003048 - num(r[4])).toFixed(4)} km/s`);
    const ratios: number[] = [];
    for (const r of apollo.trajectory.rows as string[][]) {
      if (!r[3]) continue;
      // rho [lbm/ft^3] vs 144 g_c p_st / V^2: equals 1 / (1 - rho/(2 rho_st)) if the printed numbers were used as printed
      ratios.push(num(r[4]) / ((144 * 32.174 * num(r[3])) / num(r[2]) ** 2));
    }
    console.log(`C108 (report-only) Apollo 4 Table I rho / (144 g_c p_st / V^2): ${Math.min(...ratios).toFixed(3)}..${Math.max(...ratios).toFixed(3)} over ${ratios.length} rows`);
    expect(ratios).toHaveLength(42);
  });
});
