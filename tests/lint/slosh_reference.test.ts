// C110 — slosh reference data from NASA SP-106 (spec §16.9; Duet D-45).
// Pass conditions. Written after the digitized values had been seen; the two
// comparison tolerances in (6) were fixed in the working notes before those
// comparisons were run, and are not changed. The form of (6), a recorded list
// of the points outside that must equal the recomputed one, was chosen after
// the first run found points outside (1 marker, 14 curve points; see the
// `findings` of sp106_fig4_2.yaml).
// Conditions:
//  (1) every file names its source (id, title, publisher, date, URL, read
//      date) and the book and PDF page of what it holds; the original
//      experiment a figure or table reproduces is cited, marked not yet read;
//  (2) record and scripts agree: each digitized file names the SP-106 PDF
//      checksum and the SHA-256 of every script in tools/c110_digitize_*,
//      which must equal the files in the repo;
//  (3) recomputation: the affine map is refitted here from the stored
//      calibration points; its largest residual and scale equal the stored
//      ones, and every digitized value equals the map applied to its stored
//      fit-B pixel centre (to the stored rounding);
//  (4) every point carries an uncertainty on each axis equal to the stated
//      rule (calibration residual + max(2 px, |A - B|) / scale, + size/4 px in
//      gamma for triangles), never below the calibration residual, and lies
//      on the plotted axes;
//  (5) Fig. 2.22 against theory: lambda_1 <= sqrt(eps_1) + u at every point
//      with h/a >= 1 (eps_1 = 1.841, SP-106 p. 56; the deep flat-bottomed
//      cylinder bounds any bottom with the same free surface, see
//      sp106_cylinder_theory.yaml; below h = a the free surface is a smaller
//      circle and the bound does not hold, review 2026-12-29-b section 4),
//      and at all points lambda_1 does not fall with depth beyond the two
//      uncertainties;
//  (6) Fig. 4.2 against Table 4.1 (p. 108, the same data printed): within
//      u + half a unit of the printed last digit on both axes; the traced
//      Miles curves against c sqrt(z/R) with the printed label c: within
//      u_gamma. The points outside are listed in the file; the list must equal
//      the recomputed one (a changed value cannot drop out of the list);
//  (7) eq. (4.16) (p. 123) with C1 = 0.235 rounds to the printed label of the
//      0.10 (ds/R 0.253) and 0.032 (ds/R 0.505) curves, and not to 0.080:
//      exactly M080 is the label that eq. (4.16) does not give;
//  (8) the Table 4.1 transcription: three ds/R groups, five methods each,
//      every entry a pair of printed decimals.
// Each rule is also run on a broken copy, which it must reject.
// Report-only (printed): Fig. 2.22 against eq. (2.58c) with the
// volume-equivalent flat depth h - a/3 [推導]; fitted Miles coefficients.
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
type Obj = Record<string, any>;
const DIR = 'data/reference/slosh';
const read = (n: string) => parse(readFileSync(`${root}${DIR}/${n}`, 'utf8')) as Obj;
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;
const PDF_SHA = 'ac8a780f9faf95b89f5a36a2e657b0e6f0b3554ad1b9b2a897ca5b6132c9bd88';
const FILES = ['sp106_fig2_22.yaml', 'sp106_fig4_2.yaml', 'sp106_table4_1.yaml', 'sp106_cylinder_theory.yaml'];
const col = (cols: string[], row: unknown[], name: string) => row[cols.indexOf(name)];

// ---- (1) sources -----------------------------------------------------------
function sourceProblems(name: string, d: Obj): string[] {
  const bad: string[] = [];
  const s = d.source ?? {};
  for (const k of ['id', 'title', 'publisher', 'date', 'url', 'read_date']) if (typeof s[k] !== 'string' || !s[k].trim()) bad.push(`${name}: source.${k} missing`);
  if (typeof s.url === 'string' && !/^https:\/\//.test(s.url)) bad.push(`${name}: source.url not https`);
  if (typeof s.read_date === 'string' && !/^\d{4}-\d{2}-\d{2}$/.test(s.read_date)) bad.push(`${name}: read_date not YYYY-MM-DD`);
  const item = d.figure ?? d.table ?? d.equation;
  if (!item) bad.push(`${name}: no figure, table or equation`);
  else {
    if (!Number.isInteger(item.book_page) || !Number.isInteger(item.pdf_page)) bad.push(`${name}: page missing`);
    if (d.figure || d.table) {
      const o = item.original_reference ?? {};
      if (typeof o.citation !== 'string' || !o.citation.trim()) bad.push(`${name}: original reference not cited`);
      if (o.status !== 'primary_cited_not_yet_read') bad.push(`${name}: original reference status ${o.status}`);
    }
  }
  return bad;
}

// ---- (2) record and scripts --------------------------------------------------
function scriptProblems(name: string, d: Obj): string[] {
  const bad: string[] = [];
  const c = d.capture ?? {};
  if (c.pdf_sha256 !== PDF_SHA) bad.push(`${name}: PDF checksum ${c.pdf_sha256}`);
  if (c.original_figure_committed !== false) bad.push(`${name}: original figure not declared absent`);
  const scripts = (c.scripts ?? []) as { path: string; sha256: string }[];
  if (scripts.length === 0) bad.push(`${name}: no scripts`);
  for (const s of scripts) {
    if (!/^tools\/c110_digitize_[a-z0-9_]+\.py$/.test(s.path) || !existsSync(`${root}${s.path}`)) {
      bad.push(`${name}: script ${s.path} missing`);
      continue;
    }
    const h = createHash('sha256').update(readFileSync(`${root}${s.path}`)).digest('hex');
    if (h !== s.sha256) bad.push(`${name}: ${s.path} checksum differs from the record`);
  }
  return bad;
}

// ---- (3) affine recomputation ---------------------------------------------------
type Affine = { c: number[][]; resid: [number, number]; scale: [number, number] };
function fitAffine(points: number[][]): Affine {
  // points: [x, y, col, row]; data = [col, row, 1] @ c  (c is 3 x 2)
  const A = [[0, 0, 0], [0, 0, 0], [0, 0, 0]];
  const b = [[0, 0], [0, 0], [0, 0]];
  for (const [x, y, cc, rr] of points) {
    const p = [cc, rr, 1];
    for (let i = 0; i < 3; i++) {
      for (let j = 0; j < 3; j++) A[i][j] += p[i] * p[j];
      b[i][0] += p[i] * x;
      b[i][1] += p[i] * y;
    }
  }
  const c = [0, 1].map((k) => solve3(A, b.map((r) => r[k])));
  const coef = [0, 1, 2].map((i) => [c[0][i], c[1][i]]);
  let rx = 0;
  let ry = 0;
  for (const [x, y, cc, rr] of points) {
    rx = Math.max(rx, Math.abs(cc * coef[0][0] + rr * coef[1][0] + coef[2][0] - x));
    ry = Math.max(ry, Math.abs(cc * coef[0][1] + rr * coef[1][1] + coef[2][1] - y));
  }
  const det = coef[0][0] * coef[1][1] - coef[0][1] * coef[1][0];
  const inv = [[coef[1][1] / det, -coef[0][1] / det], [-coef[1][0] / det, coef[0][0] / det]];
  return { c: coef, resid: [rx, ry], scale: [Math.hypot(inv[0][0], inv[0][1]), Math.hypot(inv[1][0], inv[1][1])] };
}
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
const apply = (a: Affine, cc: number, rr: number): [number, number] => [
  cc * a.c[0][0] + rr * a.c[1][0] + a.c[2][0],
  cc * a.c[0][1] + rr * a.c[1][1] + a.c[2][1],
];

/** Calibration of a digitized file: refit and compare with the stored residual and scale. */
function calibrationProblems(name: string, d: Obj, ax: [string, string]): { bad: string[]; aff: Affine } {
  const bad: string[] = [];
  const cal = d.calibration;
  const pts = (cal.points as unknown[][]).map((p) => [p[1], p[2], p[3], p[4]] as number[]);
  const aff = fitAffine(pts);
  for (const k of [0, 1]) {
    if (Math.abs(aff.resid[k] - cal.max_abs_residual[ax[k]]) > 1e-5) bad.push(`${name}: ${ax[k]} residual ${aff.resid[k].toPrecision(4)} vs stored ${cal.max_abs_residual[ax[k]]}`);
    if (Math.abs(aff.scale[k] - cal.px_per_unit[ax[k]]) > 0.01 + 1e-5 * aff.scale[k]) bad.push(`${name}: ${ax[k]} scale ${aff.scale[k].toFixed(2)} vs stored ${cal.px_per_unit[ax[k]]}`);
  }
  return { bad, aff };
}

// ---- (3)+(4) points -------------------------------------------------------------
type Pt = { id: string; x: number; y: number; ux: number; uy: number; a: number[]; b: number[]; extraPx: number; xOnly?: boolean };
function pointProblems(name: string, d: Obj, ax: [string, string], pts: Pt[], dec: [number, number]): string[] {
  const { bad, aff } = calibrationProblems(name, d, ax);
  const cal = d.calibration.max_abs_residual;
  const fig = d.figure.axes;
  // half a unit of the stored digit, plus what rounding the stored pixels to
  // 0.01 px can move a value (0.005 px on each pixel axis through the map)
  const pxRound = [0, 1].map((k) => 0.005 * (Math.abs(aff.c[0][k]) + Math.abs(aff.c[1][k])) * 2 + 1e-9);
  const tol = (n: number) => 0.5 * 10 ** -n + 1e-9;
  for (const p of pts) {
    const [x, y] = apply(aff, p.b[0], p.b[1]);
    if (Math.abs(x - p.x) > tol(dec[0]) + pxRound[0]) bad.push(`${p.id}: ${ax[0]} ${p.x} is not the map of its pixel (${x.toFixed(dec[0] + 1)})`);
    if (Math.abs(y - p.y) > tol(dec[1]) + pxRound[1]) bad.push(`${p.id}: ${ax[1]} ${p.y} is not the map of its pixel (${y.toFixed(dec[1] + 1)})`);
    const uy = cal[ax[1]] + (Math.max(2, Math.abs(p.a[1] - p.b[1])) + p.extraPx) / aff.scale[1];
    if (Math.abs(uy - p.uy) > tol(dec[1]) + 1e-5) bad.push(`${p.id}: u_${ax[1]} ${p.uy} differs from the rule (${uy.toFixed(dec[1] + 1)})`);
    if (!(p.uy >= cal[ax[1]])) bad.push(`${p.id}: u_${ax[1]} below the calibration residual`);
    if (!p.xOnly) {
      const ux = cal[ax[0]] + Math.max(2, Math.abs(p.a[0] - p.b[0])) / aff.scale[0];
      if (Math.abs(ux - p.ux) > tol(dec[0]) + 1e-5) bad.push(`${p.id}: u_${ax[0]} ${p.ux} differs from the rule (${ux.toFixed(dec[0] + 1)})`);
      if (!(p.ux >= cal[ax[0]])) bad.push(`${p.id}: u_${ax[0]} below the calibration residual`);
    }
    if (!(p.x >= fig.x.min && p.x <= fig.x.max)) bad.push(`${p.id}: ${ax[0]} ${p.x} off the plotted axis`);
    if (!(p.y >= fig.y.min && p.y <= fig.y.max)) bad.push(`${p.id}: ${ax[1]} ${p.y} off the plotted axis`);
  }
  return bad;
}

const fig222Points = (d: Obj): Pt[] =>
  (d.rows as unknown[][]).map((r) => {
    const g = (n: string) => col(d.columns, r, n) as any;
    return { id: g('id'), x: g('h_over_a'), y: g('lambda1'), ux: g('u_h_over_a'), uy: g('u_lambda1'), a: g('fit_a_px'), b: g('fit_b_px'), extraPx: 0 };
  });
const fig42Markers = (d: Obj): Pt[] =>
  (d.markers as unknown[][]).map((r) => {
    const g = (n: string) => col(d.marker_columns, r, n) as any;
    return { id: g('id'), x: g('z_over_R'), y: g('gamma'), ux: g('u_z_over_R'), uy: g('u_gamma'), a: g('fit_a_px'), b: g('fit_b_px'), extraPx: g('kind') === 'triangle' ? g('size_px') / 4 : 0 };
  });
const fig42Curves = (d: Obj): (Pt & { curve: string; coef: number })[] =>
  (d.curves as unknown[][]).map((r) => {
    const g = (n: string) => col(d.curve_columns, r, n) as any;
    const c = g('col_px') as number;
    return { id: `${g('curve')}@${c}`, curve: g('curve'), coef: g('printed_coefficient'), x: g('z_over_R'), y: g('gamma'), ux: 0, uy: g('u_gamma'), a: [c, g('row_a_px')], b: [c, g('row_b_px')], extraPx: 0, xOnly: true };
  });

// ---- (5) Fig. 2.22 against theory --------------------------------------------
function fig222TheoryProblems(d: Obj, eps1: number): string[] {
  // p.x = h/a: the bound needs h >= a, the order holds at every depth.
  const bad: string[] = [];
  const pts = fig222Points(d).sort((p, q) => p.x - q.x);
  const lim = Math.sqrt(eps1);
  for (const p of pts) if (p.x >= 1 && p.y > lim + p.uy) bad.push(`${p.id}: lambda_1 ${p.y} above the deep-cylinder limit ${lim.toFixed(4)} + u`);
  for (let i = 1; i < pts.length; i++) if (pts[i].y < pts[i - 1].y - pts[i].uy - pts[i - 1].uy) bad.push(`${pts[i].id}: lambda_1 falls with depth`);
  return bad;
}

// ---- (6) Fig. 4.2 against Table 4.1 and the curve labels ---------------------------
const halfUnit = (s: string) => 0.5 * 10 ** -(s.split('.')[1]?.length ?? 0);
function markersOutside(d: Obj, t: Obj): string[] {
  const out: string[] = [];
  for (const r of d.markers as unknown[][]) {
    const g = (n: string) => col(d.marker_columns, r, n) as any;
    const entry = t.groups[Number(g('ds_over_R')).toFixed(3)]?.[g('table41_method')]?.[g('table41_index')] as string[] | undefined;
    if (!entry) {
      out.push(`${g('id')} (no table entry)`);
      continue;
    }
    const [tz, tg] = entry;
    if (Math.abs(g('z_over_R') - Number(tz)) > g('u_z_over_R') + halfUnit(tz) + 1e-12 || Math.abs(g('gamma') - Number(tg)) > g('u_gamma') + halfUnit(tg) + 1e-12) out.push(g('id'));
  }
  return out;
}
const curvesOutside = (d: Obj) => fig42Curves(d).filter((p) => Math.abs(p.y - p.coef * Math.sqrt(p.x)) > p.uy + 1e-12).map((p) => p.id);

// ---- (7) eq. (4.16) against the labels ------------------------------------------
const eq416 = (dsR: number, c1: number) => 2.83 * Math.exp(-4.6 * dsR) * c1 ** 1.5;
function labelsNotGivenByEq416(d: Obj): string[] {
  const c1 = d.miles_equation.c1 as number;
  return (d.miles_labels.rows as string[][])
    .filter(([, c, ds]) => {
      const dec = c.split('.')[1].length;
      return eq416(Number(ds), c1).toFixed(dec) !== Number(c).toFixed(dec);
    })
    .map(([id]) => id);
}

// ---- (8) Table 4.1 ---------------------------------------------------------------
function tableProblems(t: Obj): string[] {
  const bad: string[] = [];
  const methods = t.table?.methods as string[];
  const groups = Object.keys(t.groups ?? {});
  if (JSON.stringify(groups) !== JSON.stringify(['0.168', '0.253', '0.505'])) bad.push(`groups ${groups.join(', ')}`);
  for (const g of groups) {
    for (const m of methods) {
      const list = t.groups[g][m] as unknown[];
      if (!Array.isArray(list) || list.length === 0) {
        bad.push(`${g}/${m}: empty`);
        continue;
      }
      list.forEach((e, i) => {
        if (!Array.isArray(e) || e.length !== 2 || !e.every((v) => typeof v === 'string' && /^\d+\.\d+$/.test(v) && Number(v) > 0)) bad.push(`${g}/${m}[${i}]: not a pair of printed decimals`);
      });
    }
    for (const m of Object.keys(t.groups[g])) if (!methods.includes(m)) bad.push(`${g}/${m}: unknown method`);
  }
  return bad;
}

describe('C110 slosh reference data (SP-106)', () => {
  const d222 = read('sp106_fig2_22.yaml');
  const d42 = read('sp106_fig4_2.yaml');
  const t41 = read('sp106_table4_1.yaml');
  const th = read('sp106_cylinder_theory.yaml');

  it('(1) every file names its source, pages and the original reference', () => {
    for (const f of FILES) expect(sourceProblems(f, read(f))).toEqual([]);
    const b = clone(d42);
    delete b.source.read_date;
    b.figure.original_reference.status = 'verified';
    const t = clone(t41);
    t.table.book_page = '108';
    expect([...sourceProblems('x', b), ...sourceProblems('t', t)]).toEqual(['x: source.read_date missing', 'x: original reference status verified', 't: page missing']);
  });

  it('(2) the record names the PDF and the scripts, and the scripts match', () => {
    for (const [n, d] of [['fig2_22', d222], ['fig4_2', d42]] as const) expect(scriptProblems(n, d)).toEqual([]);
    const b = clone(d222);
    b.capture.scripts[0].sha256 = '0'.repeat(64);
    b.capture.pdf_sha256 = 'unknown';
    expect(scriptProblems('b', b)).toEqual(['b: PDF checksum unknown', 'b: tools/c110_digitize_common.py checksum differs from the record']);
  });

  it('(3)(4) values recompute from the stored pixels; uncertainties follow the rule', () => {
    expect(fig222Points(d222)).toHaveLength(12);
    expect(fig42Markers(d42)).toHaveLength(20);
    expect(pointProblems('fig2_22', d222, ['h_over_a', 'lambda1'], fig222Points(d222), [4, 4])).toEqual([]);
    expect(pointProblems('fig4_2', d42, ['z_over_R', 'gamma'], fig42Markers(d42), [4, 5])).toEqual([]);
    expect(pointProblems('fig4_2', d42, ['z_over_R', 'gamma'], fig42Curves(d42), [4, 5])).toEqual([]);
    // broken copies
    const b = clone(d222);
    const cols = b.columns as string[];
    b.rows[0][cols.indexOf('lambda1')] += 0.002;
    b.rows[1][cols.indexOf('u_lambda1')] = 0.001;
    b.rows[2][cols.indexOf('h_over_a')] = 1.9;
    b.calibration.points[0][4] += 6;
    const got = pointProblems('b', b, ['h_over_a', 'lambda1'], fig222Points(b), [4, 4]);
    expect(got.some((s) => s.startsWith('b: h_over_a residual') || s.startsWith('b: lambda1 residual'))).toBe(true);
    expect(got.some((s) => s.startsWith('D01: lambda1 ') && s.includes('is not the map of its pixel'))).toBe(true);
    expect(got.some((s) => s.startsWith('D02: u_lambda1 0.001 differs from the rule'))).toBe(true);
    expect(got).toContain('D02: u_lambda1 below the calibration residual');
    expect(got).toContain('D03: h_over_a 1.9 off the plotted axis');
    const m = clone(d42);
    const mc = m.marker_columns as string[];
    const tri = (m.markers as unknown[][]).findIndex((r) => r[mc.indexOf('kind')] === 'triangle');
    m.markers[tri][mc.indexOf('u_gamma')] -= 0.00017; // drop the size/4 term
    expect(pointProblems('m', m, ['z_over_R', 'gamma'], fig42Markers(m), [4, 5]).filter((s) => s.includes('u_gamma'))).toHaveLength(1);
  });

  it('(5) Fig. 2.22: below the deep-cylinder limit sqrt(eps_1), rising with depth', () => {
    const eps1 = Number(th.roots.printed[0]);
    expect(eps1).toBe(1.841);
    expect(th.derived.lambda1_deep_limit.value).toBe(Number(Math.sqrt(eps1).toFixed(4)));
    expect(fig222TheoryProblems(d222, eps1)).toEqual([]);
    const b = clone(d222);
    const cols = b.columns as string[];
    b.rows[11][cols.indexOf('lambda1')] = 1.37;
    b.rows[5][cols.indexOf('lambda1')] = 1.05;
    const got = fig222TheoryProblems(b, eps1);
    expect(got).toContain('D12: lambda_1 1.37 above the deep-cylinder limit 1.3568 + u');
    expect(got).toContain('D06: lambda_1 falls with depth');
    // a point with h < a above the bound: the order with depth catches it
    const low = clone(d222);
    low.rows[3][cols.indexOf('lambda1')] = 1.4;
    expect(low.rows[3][cols.indexOf('h_over_a')]).toBeLessThan(1);
    expect(fig222TheoryProblems(low, eps1)).toEqual(['D05: lambda_1 falls with depth']);
  });

  it('(6) Fig. 4.2 against Table 4.1 and the printed curve labels: the recorded exceptions are exact', () => {
    expect(markersOutside(d42, t41)).toEqual(d42.findings.markers_outside_table_tolerance);
    expect(markersOutside(d42, t41).length).toBeLessThanOrEqual(1);
    expect(curvesOutside(d42)).toEqual(d42.findings.curve_points_outside_label_tolerance);
    // a moved marker enters the list; a corrected one leaves it
    const b = clone(d42);
    const mc = b.marker_columns as string[];
    b.markers[0][mc.indexOf('gamma')] += 0.002;
    const w = (b.markers as unknown[][]).findIndex((r) => r[0] === 'W253b');
    b.markers[w][mc.indexOf('gamma')] = 0.0403;
    expect(markersOutside(b, t41)).toEqual(['R253a']);
    const t = clone(t41);
    t.groups['0.505'].ring_force[4] = ['0.13', '0.0071'];
    expect(markersOutside(d42, t)).toEqual(['W253b', 'R505a']);
    const c = clone(d42);
    c.curves[0][(c.curve_columns as string[]).indexOf('gamma')] += 0.001;
    expect(curvesOutside(c)[0]).toBe(`M010@${c.curves[0][3]}`);
  });

  it('(7) eq. (4.16) gives the 0.10 and 0.032 labels, not the 0.080 one', () => {
    expect(labelsNotGivenByEq416(d42)).toEqual(['M080']);
    expect(eq416(0.253, 0.235)).toBeCloseTo(0.1007, 4);
    expect(eq416(0.505, 0.235)).toBeCloseTo(0.0316, 4);
    const b = clone(d42);
    b.miles_equation.c1 = 0.2;
    expect(labelsNotGivenByEq416(b)).toEqual(['M010', 'M080', 'M032']);
  });

  it('(8) the Table 4.1 transcription is complete and well formed', () => {
    expect(tableProblems(t41)).toEqual([]);
    const counts = Object.values(t41.groups as Obj).map((g) => Object.values(g as Obj).map((l) => (l as unknown[]).length));
    expect(counts).toEqual([[5, 5, 2, 11, 9], [3, 3, 2, 10, 9], [5, 5, 2, 8, 8]]);
    const b = clone(t41);
    b.groups['0.253'].ring_force[1] = ['0.12', 0.027];
    delete b.groups['0.505'].anchor_force_decay;
    b.groups['0.168'].other = [['0.1', '0.1']];
    expect(tableProblems(b)).toEqual(['0.168/other: unknown method', '0.253/ring_force[1]: not a pair of printed decimals', '0.505/anchor_force_decay: empty']);
  });

  it('report-only: Fig. 2.22 against eq. (2.58c) at the volume-equivalent flat depth; Miles coefficients', () => {
    const eps1 = Number(th.roots.printed[0]);
    for (const p of fig222Points(d222)) {
      const heq = p.x - 1 / 3;
      const lam = heq > 0 ? Math.sqrt(eps1 * Math.tanh(eps1 * heq)) : NaN;
      if (p.x >= 1) console.log(`C110 (report-only) Fig. 2.22 ${p.id}: h/a ${p.x}, lambda_1 ${p.y} +- ${p.uy}; flat cylinder at h - a/3: ${lam.toFixed(4)}`);
    }
    for (const r of d42.curve_fit.rows as unknown[][]) console.log(`C110 (report-only) Fig. 4.2 ${String(r[0])}: label ${String(r[1])}, least squares ${String(r[2])}`);
    expect((d42.curve_fit.rows as unknown[][]).length).toBe(3);
  });
});
