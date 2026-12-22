// C127 — NASA TR R-6 supersonic-nozzle Riemann-wave (Mach disk) locations, Figs.
// 8(b)–(e), digitized (spec §16.9; Duet D-89), as the reference for the D-36
// Mach-disk correlation beyond the sonic nozzle.
// Pass conditions. Fixed before the files were written, from the dispatch and the
// D-47 rules: (1)–(5). Chosen after the digitized values had been seen, and
// disclosed as such: the three checks in (6) against the report's own statements
// (p. 6): l/d_j rises with p_j/p_inf, rises with M_j (compared at p_j/p_inf = 4.5,
// the one value all four faired curves reach), and tends to fall as theta_N rises
// (the mean offset of the theta_N = 20 deg markers from the faired curve is below
// that of the theta_N = 0 deg markers).
// Conditions:
//  (1) every file names its source (title, author, publisher, report, date, NTRS
//      URL, PDF SHA-256 and size, read date), the page offset, the printed and PDF
//      page of the figure and of every statement, the test conditions (M_j, gamma_j,
//      gas, nozzle accuracy), the report's scatter statement as a quote, and the
//      search for data with gamma_j other than 1.4 (【找不到】, with the pages read);
//  (2) each file names the SHA-256 of every tools/c127_digitize_* script, equal to
//      the files in the repo, and the PDF SHA-256 equals the one the scripts pin;
//  (3) recomputation: the affine map is refitted here from the stored grid
//      crossings; its largest residual and scale equal the stored ones, every marker
//      value is the map of its fit-A pixel and every curve sample the map of its
//      pixel; every uncertainty follows the stated rule from those numbers;
//  (4) every value lies on the plotted axes within its uncertainty;
//  (5) marker kinds give theta_N by the legend; ids are unique; excluded markers
//      carry no value and a known reason; a marker inside a stacked-symbol box is
//      noted "in stack"; no curve sample lies inside a box or within the stated
//      disc of a marker;
//  (6) the report statements above.
// Each rule is also run on a broken copy, which it must reject.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
type Obj = Record<string, any>;
const DIR = 'data/reference/c127_tr_r6';
const FILES: Record<string, { mj: number; page: number; xmax: number }> = {
  'fig8b_mj150.yaml': { mj: 1.5, page: 83, xmax: 38 },
  'fig8c_mj200.yaml': { mj: 2.0, page: 84, xmax: 38 },
  'fig8d_mj250.yaml': { mj: 2.5, page: 85, xmax: 16 },
  'fig8e_mj300.yaml': { mj: 3.0, page: 85, xmax: 16 },
};
const NAMES = Object.keys(FILES);
const read = (n: string) => parse(readFileSync(`${root}${DIR}/${n}`, 'utf8')) as Obj;
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;
const SCRIPTS = ['c127_digitize_common.py', 'c127_digitize_tr_r6.py', 'c127_digitize_yaml.py'];
const OFFSET = 6;
const THETA: Record<string, number> = { circle: 0, square: 5, diamond: 10, tri: 15, rtri: 20 };
const REASONS = new Set(['ambiguous_shape', 'overlap']);
const STROKE_PX = 2;
const half = (n: number) => 0.5 * 10 ** -n + 1e-9;

// ---- (1) source, pages, conditions --------------------------------------------------
function sourceProblems(name: string, d: Obj): string[] {
  const bad: string[] = [];
  const s = d.source ?? {};
  for (const k of ['title', 'author', 'publisher', 'report', 'date', 'url', 'ntrs_id', 'sha256', 'read_date', 'page_offset_note'])
    if (typeof s[k] !== 'string' || !s[k].trim()) bad.push(`${name}: source.${k} missing`);
  if (typeof s.url === 'string' && !(s.url.startsWith('https://ntrs.nasa.gov/') && s.url.includes(s.ntrs_id))) bad.push(`${name}: source.url not the NTRS record`);
  if (!Number.isInteger(s.bytes) || s.bytes <= 0) bad.push(`${name}: source.bytes missing`);
  if (s.page_offset_note !== `printed page n is PDF page n+${OFFSET}`) bad.push(`${name}: page offset note`);
  const f = d.figure ?? {};
  const want = FILES[name];
  if (f.page !== want?.page) bad.push(`${name}: figure page ${f.page}`);
  if (!f.caption?.includes(`M_j = ${want?.mj.toFixed(2)}`)) bad.push(`${name}: caption does not name M_j`);
  if (Number(d.test_conditions?.M_j_design) !== want?.mj) bad.push(`${name}: M_j_design`);
  const items: [string, Obj][] = [['figure', f]];
  (d.report_statements ?? []).forEach((x: Obj, i: number) => items.push([`report statement ${i + 1}`, x]));
  (d.test_conditions?.statements ?? []).forEach((x: Obj, i: number) => items.push([`condition ${i + 1}`, x]));
  items.push(['scatter statement', d.test_conditions?.scatter_statement ?? {}]);
  (d.gamma_not_1_4?.pages_checked ?? []).forEach((x: Obj, i: number) => items.push([`gamma page ${i + 1}`, x]));
  for (const [what, it] of items) {
    if (!Number.isInteger(it.page) || !Number.isInteger(it.pdf_page)) bad.push(`${name}: ${what} page missing`);
    else if (it.pdf_page - it.page !== OFFSET) bad.push(`${name}: ${what} page ${it.page} is not PDF page ${it.pdf_page}`);
  }
  if ((d.report_statements ?? []).length < 2) bad.push(`${name}: report statements missing`);
  const cond = (d.test_conditions?.statements ?? []).map((x: Obj) => x.text).join(' ');
  for (const w of ['gamma_j = 1.400', 'dry-air', '0.001 inch', '-0.04'])
    if (!cond.includes(w)) bad.push(`${name}: test conditions do not state ${w}`);
  const q = d.test_conditions?.scatter_statement?.quote;
  if (typeof q !== 'string' || !q.startsWith('Within the accuracy of the measurements')) bad.push(`${name}: scatter statement not quoted`);
  const g = d.gamma_not_1_4 ?? {};
  if (g.status !== '【找不到】' || (g.pages_checked ?? []).length < 3) bad.push(`${name}: gamma search record`);
  if (d.capture?.pdf_page !== f.pdf_page) bad.push(`${name}: capture page differs from the figure page`);
  if (!(d.labels ?? []).every((l: string) => /^【(推導|非正規|類比|找不到)】/.test(l)) || (d.labels ?? []).length === 0) bad.push(`${name}: labels missing or unmarked`);
  return bad;
}

// ---- (2) record and scripts ---------------------------------------------------------
const PINNED = readFileSync(`${root}tools/c127_digitize_common.py`, 'utf8');
function scriptProblems(name: string, d: Obj): string[] {
  const bad: string[] = [];
  const c = d.capture ?? {};
  if (!PINNED.includes(d.source?.sha256) || !PINNED.includes(`bytes=${d.source?.bytes}`)) bad.push(`${name}: PDF checksum not the one the scripts pin`);
  if (c.original_figure_committed !== false) bad.push(`${name}: original figure not declared absent`);
  const scripts = (c.scripts ?? []) as { path: string; sha256: string }[];
  const named = scripts.map((s) => s.path).sort();
  if (JSON.stringify(named) !== JSON.stringify(SCRIPTS.map((s) => `tools/${s}`).sort())) bad.push(`${name}: scripts listed ${named.join(', ')}`);
  for (const s of scripts) {
    if (!/^tools\/c127_digitize_[a-z0-9_]+\.py$/.test(s.path) || !existsSync(`${root}${s.path}`)) {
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
const fitCache = new WeakMap<object, Affine>();
function affineOf(d: Obj): Affine {
  const pts = d.calibration?.points ?? [];
  let a = fitCache.get(pts);
  if (!a) {
    a = fitAffine(pts);
    fitCache.set(pts, a);
  }
  return a;
}
function recomputeProblems(name: string, d: Obj): string[] {
  const bad: string[] = [];
  const cal = d.calibration ?? {};
  if (!Array.isArray(cal.points) || cal.points.length < 100) return [`${name}: calibration points missing`];
  const a = affineOf(d);
  const keys = ['pj_over_pinf', 'l_over_dj'] as const;
  keys.forEach((k, i) => {
    if (Math.abs(a.resid[i] - cal.max_abs_residual?.[k]) > half(5) + 1e-6) bad.push(`${name}: residual ${k} ${a.resid[i]} vs ${cal.max_abs_residual?.[k]}`);
    if (Math.abs(a.scale[i] - cal.px_per_unit?.[k]) > half(4) + 1e-6) bad.push(`${name}: scale ${k} ${a.scale[i]} vs ${cal.px_per_unit?.[k]}`);
  });
  for (const m of d.markers ?? []) {
    const v = apply(a, m.px[0], m.px[1]);
    if (Math.abs(v[0] - m.pj_over_pinf) > half(3) + 1e-6 || Math.abs(v[1] - m.l_over_dj) > half(3) + 1e-6)
      bad.push(`${name}: marker ${m.id} is not the map of its pixel`);
    const u = [0, 1].map((i) => cal.max_abs_residual[keys[i]] + Math.max(STROKE_PX, Math.abs(m.px[i] - m.px_B[i])) / cal.px_per_unit[keys[i]]);
    if (Math.abs(u[0] - m.u_pj_over_pinf) > half(3) + 1e-6 || Math.abs(u[1] - m.u_l_over_dj) > half(3) + 1e-6)
      bad.push(`${name}: marker ${m.id} uncertainty not by the rule`);
  }
  const cu = d.curve ?? {};
  const uc = [0, 1].map((i) => cal.max_abs_residual[keys[i]] + STROKE_PX / cal.px_per_unit[keys[i]]);
  if (Math.abs(uc[0] - cu.uncertainty?.pj_over_pinf) > half(4) + 1e-6 || Math.abs(uc[1] - cu.uncertainty?.l_over_dj) > half(4) + 1e-6)
    bad.push(`${name}: curve uncertainty not by the rule`);
  if (!Array.isArray(cu.samples) || cu.samples.length !== cu.samples_n || cu.samples.length < 40) bad.push(`${name}: curve samples missing`);
  for (const [x, y, cc, rr] of cu.samples ?? []) {
    const v = apply(a, cc, rr);
    if (Math.abs(v[0] - x) > half(4) + 1e-6 || Math.abs(v[1] - y) > half(4) + 1e-6) {
      bad.push(`${name}: curve sample at ${x} is not the map of its pixel`);
      break;
    }
  }
  return bad;
}

// ---- (4) on the axes ------------------------------------------------------------------
function axisProblems(name: string, d: Obj): string[] {
  const bad: string[] = [];
  const xmax = FILES[name]?.xmax ?? 0;
  if (d.figure?.axes?.x?.max !== xmax || d.figure?.axes?.y?.max !== 12) bad.push(`${name}: axes`);
  const on = (x: number, y: number, ux: number, uy: number) => x >= -ux && x <= xmax + ux && y >= -uy && y <= 12 + uy;
  for (const m of d.markers ?? []) {
    if (!(m.u_pj_over_pinf > 0 && m.u_l_over_dj > 0)) bad.push(`${name}: marker ${m.id} without uncertainty`);
    if (!on(m.pj_over_pinf, m.l_over_dj, m.u_pj_over_pinf, m.u_l_over_dj)) bad.push(`${name}: marker ${m.id} off the axes`);
  }
  const u = d.curve?.uncertainty ?? {};
  if (!(u.pj_over_pinf > 0 && u.l_over_dj > 0)) bad.push(`${name}: curve without uncertainty`);
  for (const [x, y] of d.curve?.samples ?? []) if (!on(x, y, u.pj_over_pinf, u.l_over_dj)) bad.push(`${name}: curve sample ${x} off the axes`);
  return bad;
}

// ---- (5) kinds, exclusions, stacks, curve clearance -------------------------------------
function structureProblems(name: string, d: Obj): string[] {
  const bad: string[] = [];
  const ids = new Set<string>();
  for (const m of [...(d.markers ?? []), ...(d.excluded ?? [])]) {
    if (ids.has(m.id)) bad.push(`${name}: id ${m.id} repeated`);
    ids.add(m.id);
  }
  for (const m of d.markers ?? []) {
    if (!(m.kind in THETA) || m.theta_N_deg !== THETA[m.kind]) bad.push(`${name}: marker ${m.id} theta_N does not match its kind`);
    if (d.figure?.legend_theta_N_deg?.[m.kind] !== THETA[m.kind]) bad.push(`${name}: legend for ${m.kind}`);
  }
  for (const x of d.excluded ?? []) {
    if (!REASONS.has(x.reason)) bad.push(`${name}: excluded ${x.id} reason ${x.reason}`);
    if ('pj_over_pinf' in x || 'l_over_dj' in x) bad.push(`${name}: excluded ${x.id} carries a value`);
    if (typeof x.note !== 'string' || x.note.length < 10) bad.push(`${name}: excluded ${x.id} without a note`);
  }
  const boxes = (d.clusters ?? []) as Obj[];
  const inBox = (x: number, y: number) => boxes.some((b) => x >= b.pj_over_pinf[0] && x <= b.pj_over_pinf[1] && y >= b.l_over_dj[0] && y <= b.l_over_dj[1]);
  for (const m of d.markers ?? []) if (inBox(m.pj_over_pinf, m.l_over_dj) && !String(m.note).startsWith('in stack')) bad.push(`${name}: marker ${m.id} inside a stack but not noted`);
  const r = d.curve?.disc_px ?? 0;
  if (!(r > 0)) bad.push(`${name}: disc_px missing`);
  const centres = [...(d.markers ?? []).map((m: Obj) => m.px), ...(d.excluded ?? []).map((x: Obj) => x.seed_px)];
  for (const [x, y, cc, rr] of d.curve?.samples ?? []) {
    if (inBox(x, y)) {
      bad.push(`${name}: curve sample ${x} inside a stack`);
      break;
    }
    if (centres.some((p: number[]) => Math.hypot(cc - p[0], rr - p[1]) < r)) {
      bad.push(`${name}: curve sample ${x} on a marker`);
      break;
    }
  }
  return bad;
}

// ---- (6) report statements (p. 6) -----------------------------------------------------
function curveAt(d: Obj, x: number): number {
  const s = d.curve.samples as number[][];
  for (let i = 0; i + 1 < s.length; i++)
    if (s[i][0] <= x && x <= s[i + 1][0]) return s[i][1] + ((x - s[i][0]) / (s[i + 1][0] - s[i][0])) * (s[i + 1][1] - s[i][1]);
  return Number.NaN;
}
function risesWithPressure(name: string, d: Obj): string[] {
  const s = (d.curve?.samples ?? []) as number[][];
  const u = d.curve?.uncertainty?.l_over_dj ?? 0;
  for (let i = 1; i < s.length; i++) if (s[i][0] < s[i - 1][0] || s[i][1] < s[i - 1][1] - u) return [`${name}: curve falls at p_j/p_inf ${s[i][0]}`];
  return [];
}
const X_COMMON = 4.5;
function risesWithMach(ds: Obj[]): string[] {
  const v = ds.map((d) => curveAt(d, X_COMMON));
  if (v.some((x) => !Number.isFinite(x))) return [`not every curve reaches p_j/p_inf ${X_COMMON}`];
  for (let i = 1; i < v.length; i++) if (!(v[i] > v[i - 1] + ds[i].curve.uncertainty.l_over_dj + ds[i - 1].curve.uncertainty.l_over_dj)) return [`l/d_j at ${X_COMMON} does not rise with M_j: ${v.join(', ')}`];
  return [];
}
function fallsWithAngle(ds: Obj[]): string[] {
  const off: Record<number, number[]> = {};
  for (const d of ds)
    for (const m of d.markers) {
      const c = curveAt(d, m.pj_over_pinf);
      if (Number.isFinite(c)) (off[m.theta_N_deg] ??= []).push(m.l_over_dj - c);
    }
  const mean = (a: number[] = []) => (a.length ? a.reduce((x, y) => x + y, 0) / a.length : Number.NaN);
  const m0 = mean(off[0]);
  const m20 = mean(off[20]);
  return m20 < m0 ? [] : [`theta_N = 20 markers (${m20}) not below theta_N = 0 (${m0})`];
}

// ---- tests ----------------------------------------------------------------------------
const DATA = Object.fromEntries(NAMES.map((n) => [n, read(n)]));
const RULES: [string, (n: string, d: Obj) => string[]][] = [
  ['(1) source, pages and conditions', sourceProblems],
  ['(2) record and scripts', scriptProblems],
  ['(3) recomputation', recomputeProblems],
  ['(4) on the axes', axisProblems],
  ['(5) kinds, exclusions, stacks and curve clearance', structureProblems],
  ['(6a) l/d_j rises with p_j/p_inf', risesWithPressure],
];

describe('C127 TR R-6 Figs. 8(b)–(e) (D-89)', () => {
  it('has the four figure files', () => {
    for (const n of NAMES) expect(existsSync(`${root}${DIR}/${n}`), n).toBe(true);
    expect(existsSync(`${root}${DIR}/README.md`)).toBe(true);
  });
  for (const [title, rule] of RULES)
    it(title, () => {
      for (const n of NAMES) expect(rule(n, DATA[n]), n).toEqual([]);
    });
  it('(6b) l/d_j rises with M_j at a common pressure ratio', () => {
    expect(risesWithMach(NAMES.map((n) => DATA[n]))).toEqual([]);
  });
  it('(6c) l/d_j tends to fall as theta_N rises', () => {
    expect(fallsWithAngle(NAMES.map((n) => DATA[n]))).toEqual([]);
  });

  describe('each rule rejects a broken copy', () => {
    const n = 'fig8d_mj250.yaml';
    const broken = (f: (d: Obj) => void) => {
      const d = clone(DATA[n]);
      f(d);
      return d;
    };
    it('(1) wrong page offset, unquoted scatter, gamma record gone', () => {
      expect(sourceProblems(n, broken((d) => (d.figure.pdf_page = 90)))).not.toEqual([]);
      expect(sourceProblems(n, broken((d) => (d.test_conditions.scatter_statement.quote = 'about 5 %')))).not.toEqual([]);
      expect(sourceProblems(n, broken((d) => (d.gamma_not_1_4.status = 'found')))).not.toEqual([]);
      expect(sourceProblems(n, broken((d) => (d.test_conditions.M_j_design = 2.0)))).not.toEqual([]);
    });
    it('(2) script checksum changed', () => {
      expect(scriptProblems(n, broken((d) => (d.capture.scripts[0].sha256 = '0'.repeat(64))))).not.toEqual([]);
      expect(scriptProblems(n, broken((d) => (d.source.sha256 = 'f'.repeat(64))))).not.toEqual([]);
    });
    it('(3) a moved marker, a moved sample, a residual or an uncertainty off the rule', () => {
      expect(recomputeProblems(n, broken((d) => (d.markers[3].l_over_dj += 0.05)))).not.toEqual([]);
      expect(recomputeProblems(n, broken((d) => (d.curve.samples[10][1] += 0.01)))).not.toEqual([]);
      expect(recomputeProblems(n, broken((d) => (d.calibration.max_abs_residual.l_over_dj = 0)))).not.toEqual([]);
      expect(recomputeProblems(n, broken((d) => (d.markers[0].u_pj_over_pinf = 0.01)))).not.toEqual([]);
      expect(recomputeProblems(n, broken((d) => (d.curve.uncertainty.l_over_dj = 0.001)))).not.toEqual([]);
    });
    it('(4) a value off the axes', () => {
      expect(axisProblems(n, broken((d) => (d.markers[0].l_over_dj = 13)))).not.toEqual([]);
      expect(axisProblems(n, broken((d) => (d.curve.samples[0][0] = -1)))).not.toEqual([]);
    });
    it('(5) wrong theta, valued exclusion, unnoted stack member, sample on a marker', () => {
      expect(structureProblems(n, broken((d) => (d.markers[2].theta_N_deg = 5)))).not.toEqual([]);
      expect(structureProblems(n, broken((d) => (d.excluded[0].l_over_dj = 4)))).not.toEqual([]);
      expect(structureProblems(n, broken((d) => (d.markers[0].note = '')))).not.toEqual([]);
      expect(structureProblems(n, broken((d) => d.curve.samples.push([4.1, 4.3, d.markers[2].px[0] + 3, d.markers[2].px[1]])))).not.toEqual([]);
    });
    it('(6) a falling curve, swapped Mach order, reversed angle trend', () => {
      expect(risesWithPressure(n, broken((d) => (d.curve.samples[50][1] -= 1)))).not.toEqual([]);
      const ds = NAMES.map((x) => clone(DATA[x]));
      [ds[1], ds[2]] = [ds[2], ds[1]];
      expect(risesWithMach(ds)).not.toEqual([]);
      const flip = NAMES.map((x) => clone(DATA[x]));
      for (const d of flip) for (const m of d.markers) if (m.theta_N_deg === 20) m.l_over_dj += 1;
      expect(fallsWithAngle(flip)).not.toEqual([]);
    });
  });
});
