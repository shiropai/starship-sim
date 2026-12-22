// C101 — aerodynamic analog data (spec §16.9; Duet D-12).
// Pass (fixed before the data were written):
//  (1) data/aero_analogs.yaml passes the data audit with every other data
//      file as context (no errors, violations or repeated search logs);
//  (2) every analog entry names its sources, reference system, figure,
//      pages, similarity rationale and applicability, and is marked analog;
//  (3) every value has a kind and at least one known source id, and a value
//      resting only on sources not yet read carries no number;
//  (4) an entry that repeats a G-05 item points to the existing data
//      (the path exists and cites one of the entry's source ids) instead of
//      copying it;
//  (5) every digitized point carries a measurement uncertainty on each axis,
//      no smaller than the axis calibration residual, and lies on the
//      plotted axes; the capture record names the source PDF and the rule;
//  (6) nothing the C107 model or its tests read points to this data.
// Each rule is also run on a broken copy of the data, which it must reject.
// Report-only (printed, not asserted): the traced Fig. 11 model curve against
// the values C107 holds for eqs. (15)-(16).
import { auditDataFile } from '../support/data_audit';
import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { lookup } from '../../web/src/data/audit';

const root = fileURLToPath(new URL('../../', import.meta.url));
type Obj = Record<string, unknown>;
const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);
const read = (p: string) => parse(readFileSync(`${root}${p}`, 'utf8')) as Obj;
const doc = () => read('data/aero_analogs.yaml');
const UNREAD = 'primary_cited_not_yet_read';
const ENTRY_TEXT = ['reference_system', 'figure', 'pages', 'similarity', 'applicability'];

/** The analog entries: the children of `rarefied` and `ascent`. */
function entries(d: Obj): [string, Obj][] {
  return ['rarefied', 'ascent'].flatMap((g) => Object.entries((d[g] ?? {}) as Obj).map(([k, v]) => [`${g}.${k}`, v as Obj] as [string, Obj]));
}

/** Every parameter object (an object with a `value` key) under a node. */
function values(n: unknown, path: string, out: [string, Obj][] = []): [string, Obj][] {
  if (isObj(n)) {
    if ('value' in n) out.push([path, n]);
    else for (const [k, v] of Object.entries(n)) values(v, `${path}.${k}`, out);
  }
  return out;
}

function entryProblems(d: Obj): string[] {
  const src = (d.sources ?? {}) as Obj;
  const bad: string[] = [];
  for (const [p, e] of entries(d)) {
    if (e.status !== 'analog') bad.push(`${p}: not marked analog`);
    const s = e.sources;
    if (!Array.isArray(s) || s.length === 0) bad.push(`${p}: no sources`);
    else for (const id of s) if (!(String(id) in src)) bad.push(`${p}: unknown source ${String(id)}`);
    for (const f of ENTRY_TEXT) if (typeof e[f] !== 'string' || (e[f] as string).trim().length === 0) bad.push(`${p}: no ${f}`);
  }
  return bad;
}

function valueProblems(d: Obj): string[] {
  const src = (d.sources ?? {}) as Obj;
  const bad: string[] = [];
  for (const [p, e] of entries(d)) {
    for (const [vp, v] of values(e, p)) {
      if (v.kind !== 'physical' && v.kind !== 'numerical') bad.push(`${vp}: no kind`);
      const s = v.sources;
      if (!Array.isArray(s) || s.length === 0) { bad.push(`${vp}: no source id`); continue; }
      for (const id of s) if (!(String(id) in src)) bad.push(`${vp}: unknown source ${String(id)}`);
      const unread = s.every((id) => isObj(src[String(id)]) && (src[String(id)] as Obj).kind === UNREAD);
      if (unread && v.value !== null) bad.push(`${vp}: a number from a source not yet read`);
    }
  }
  return bad;
}

const DATA = new Set(['vehicle', 'entry', 'ascent', 'tower', 'sensors', 'fluid_properties']);
function existingProblems(d: Obj): string[] {
  const bad: string[] = [];
  for (const [p, e] of entries(d)) {
    if (e.existing === undefined) continue;
    if (!Array.isArray(e.existing) || e.existing.length === 0) { bad.push(`${p}: existing is not a list`); continue; }
    const own = new Set((e.sources as unknown[]).map(String));
    for (const ref of e.existing.map(String)) {
      const m = /^(\w+)\.yaml:(.+)$/.exec(ref);
      if (m && DATA.has(m[1])) {
        const target = lookup(read(`data/${m[1]}.yaml`), m[2]);
        const vs = values(target, ref);
        if (vs.length === 0) { bad.push(`${p}: ${ref} holds no value`); continue; }
        for (const [vp, v] of vs) if (!(Array.isArray(v.sources) && v.sources.some((id) => own.has(String(id))))) bad.push(`${p}: ${vp} does not cite the entry's source id`);
      } else if (!(ref.startsWith('data/reference/') && existsSync(`${root}${ref}`))) bad.push(`${p}: ${ref} not found`);
    }
  }
  return bad;
}

type Table = { source: string; capture: Obj; columns: string[]; rows: unknown[][] };
const table = (p: string) => read(p) as unknown as Table;
const col = (t: Table, r: unknown[], name: string) => r[t.columns.indexOf(name)] as number;

function fig11Problems(t: Table): string[] {
  const bad: string[] = [];
  const cal = t.capture.calibration_max_abs_residual as { log10_kn: number; cn_over_ca: number };
  if (!/^[0-9a-f]{64}$/.test(String(t.capture.pdf_sha256))) bad.push('capture: no PDF checksum');
  if (typeof t.capture.uncertainty_rule !== 'string') bad.push('capture: no uncertainty rule');
  for (const r of t.rows) {
    const [x, y, ux, uy] = ['log10_kn', 'cn_over_ca', 'u_log10_kn', 'u_cn_over_ca'].map((c) => col(t, r, c));
    if (!(Number.isFinite(ux) && ux >= cal.log10_kn)) bad.push(`${String(r[0])}: u_log10_kn ${ux} below the calibration residual`);
    if (!(Number.isFinite(uy) && uy >= cal.cn_over_ca)) bad.push(`${String(r[0])}: u_cn_over_ca ${uy} below the calibration residual`);
    if (!(x >= -5 && x <= 1)) bad.push(`${String(r[0])}: log10 Kn ${x} off the plotted axis (-5..1)`);
    if (!(y >= 0 && y <= 25)) bad.push(`${String(r[0])}: C_N/C_A ${y} off the plotted axis (0..25)`);
  }
  return bad;
}

function aixProblems(t: Table): string[] {
  const bad: string[] = [];
  if (typeof t.capture.uncertainty_rule !== 'string') bad.push('capture: no uncertainty rule');
  for (const r of t.rows) {
    const m = col(t, r, 'mach_at_peak');
    const u = col(t, r, 'u_mach');
    const [lo, hi] = r[t.columns.indexOf('plateau_mach')] as number[];
    if (!(Number.isFinite(u) && u > 0)) bad.push(`${String(r[0])}: no uncertainty`);
    if (!(lo >= m - u && hi <= m + u)) bad.push(`${String(r[0])}: the plateau is wider than the stated uncertainty`);
    if (!(m >= 0 && m <= 5)) bad.push(`${String(r[0])}: Mach ${m} off the plotted axis (0..5)`);
  }
  return bad;
}

const FIG11 = 'data/reference/aero_analogs/blm1994_fig11.yaml';
const AIX = 'data/reference/aero_analogs/aresix_fig15.yaml';
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;

describe('C101 aerodynamic analog data', () => {
  it('passes the data audit with the other data files as context', () => {
    const r = auditDataFile('aero_analogs', doc());
    expect(r.errors).toEqual([]);
    expect(r.violations).toEqual([]);
    expect(r.warnings).toEqual([]);
    expect(r.secondaryOnly).toEqual([]);
    expect(r.flagged).toEqual([]);
    console.log(`C101: ${JSON.stringify(r.counts)}`);
  });

  it('every analog entry states sources, pages, figure, similarity and applicability', () => {
    const d = doc();
    expect(entries(d).length).toBeGreaterThan(0);
    expect(entryProblems(d)).toEqual([]);
    const broken = clone(d);
    delete ((broken.rarefied as Obj).shuttle_blm1994 as Obj).pages;
    ((broken.ascent as Obj).sls_pinier2014 as Obj).similarity = ' ';
    expect(entryProblems(broken)).toEqual(['rarefied.shuttle_blm1994: no pages', 'ascent.sls_pinier2014: no similarity']);
  });

  it('every value has a kind and a source id; unread sources give no number', () => {
    const d = doc();
    expect(valueProblems(d)).toEqual([]);
    const broken = clone(d);
    (((broken.rarefied as Obj).shuttle_sin2 as Obj).a1 as Obj).value = 0.375;
    delete (((broken.ascent as Obj).ares_ix_databook as Obj).mach_at_caf_peak_flight as Obj).kind;
    (((broken.rarefied as Obj).shuttle_blm1994 as Obj).alpha as Obj).sources = [];
    expect(valueProblems(broken)).toEqual([
      'rarefied.shuttle_blm1994.alpha: no source id',
      'rarefied.shuttle_sin2.a1: a number from a source not yet read',
      'ascent.ares_ix_databook.mach_at_caf_peak_flight: no kind',
    ]);
  });

  it('repeated G-05 items point to the existing data under the same source id', () => {
    const d = doc();
    expect(existingProblems(d)).toEqual([]);
    const broken = clone(d);
    ((broken.rarefied as Obj).wilmoth_erf_log as Obj).sources = ['MBG2006'];
    ((broken.rarefied as Obj).orion_moss2006 as Obj).existing = ['data/reference/aero/orion_moss2007.yaml'];
    expect(existingProblems(broken)).toEqual([
      'rarefied.wilmoth_erf_log: vehicle.yaml:aerothermo.bridge_delta_kn does not cite the entry\'s source id',
      'rarefied.wilmoth_erf_log: vehicle.yaml:aerothermo.bridge_kn_m does not cite the entry\'s source id',
      'rarefied.orion_moss2006: data/reference/aero/orion_moss2007.yaml not found',
    ]);
  });

  it('digitized points carry measurement uncertainty and a capture record', () => {
    const d = doc();
    const digitized = entries(d).filter(([, e]) => e.digitized !== undefined);
    expect(digitized.map(([, e]) => e.digitized).sort()).toEqual([FIG11, AIX].sort());
    for (const [p, e] of digitized) {
      const t = table(String(e.digitized));
      const urls = (e.sources as string[]).map((id) => ((d.sources as Obj)[id] as Obj).url);
      expect(urls, p).toContain(t.source);
      for (const r of t.rows) expect(r.length, `${p} ${String(r[0])}`).toBe(t.columns.length);
    }
    const f = table(FIG11);
    expect(fig11Problems(f)).toEqual([]);
    expect(new Set(f.rows.map((r) => r[1]))).toEqual(new Set(['wind_tunnel', 'dsmc_flat_plate']));
    const a = table(AIX);
    expect(aixProblems(a)).toEqual([]);
    const fb = clone(f);
    fb.rows[0][f.columns.indexOf('u_cn_over_ca')] = 0;
    fb.rows[1][f.columns.indexOf('log10_kn')] = 1.5;
    fb.capture.pdf_sha256 = 'unknown';
    expect(fig11Problems(fb)).toEqual(['capture: no PDF checksum', 'WT1: u_cn_over_ca 0 below the calibration residual', 'WT2: log10 Kn 1.5 off the plotted axis (-5..1)']);
    const ab = clone(a);
    ab.rows[0][a.columns.indexOf('u_mach')] = 0.01;
    expect(aixProblems(ab)).toEqual(['flight_reconstruction: the plateau is wider than the stated uncertainty']);
  });

  it('nothing the C107 model or its tests read points to this data', () => {
    const walk = (p: string): string[] => (statSync(p).isDirectory() ? readdirSync(p).flatMap((n) => walk(`${p}/${n}`)) : [p]);
    const files = [...walk(`${root}core/src/aero`), ...readdirSync(`${root}tests/checkpoints`).filter((n) => n.startsWith('C107')).map((n) => `${root}tests/checkpoints/${n}`)];
    expect(files.length).toBeGreaterThan(1);
    for (const f of files) expect(readFileSync(f, 'utf8'), f).not.toMatch(/aero_analogs/);
  });

  it('report-only: traced Fig. 11 model curve against the C107 values of eqs. (15)-(16)', () => {
    // C107 (tests/checkpoints/C107_shuttle_bridge.rs) holds these at Kn = 1e-4, 1e-3, 1e-1, 1, 10.
    const c107 = new Map([[-4, 16.13], [-3, 9.35], [-1, 1.86], [0, 1.11], [1, 0.9]]);
    const trace = (read(FIG11).model_curve_trace as { rows: number[][] }).rows;
    for (const [l, y] of trace) console.log(`C101 (report-only): Kn 1e${l}: traced ${y}, eqs. ${c107.get(l)}, difference ${(y - (c107.get(l) ?? NaN)).toFixed(2)}`);
    expect(trace.map((r) => r[0])).toEqual([...c107.keys()]);
  });
});

// ---------------------------------------------------------------------------
// D-29 (added): ARES_A106_UQ2010 Figs. 19-24, digitized from the vector
// drawing by tools/c101_ares_a106_extract.py.
// Pass (fixed before the data were written, except (11), see below):
//  (7) the ARES_A106_UQ2010 source links the digitized file; the file names
//      the same URL, a PDF checksum, and the SHA-256 of the extraction script,
//      which must equal the script in tools/ (record and script agree);
//  (8) the file is marked analog with a similarity rationale and an
//      applicability;
//  (9) six figures (19-24), four series of 16 points and 16 Total points
//      each; every point has an uncertainty on both axes, no smaller than the
//      calibration residual, lies on the plotted axes within it, and its
//      nominal Mach and the Mach of the other series agree within it;
// (10) statements of the paper: only the Reynolds-increment term depends on
//      angle of attack (p. 7, concluding remarks), so UDBMnet, UDBI and UEXP
//      of Fig. 19 equal those of Fig. 20 and Fig. 21 those of Fig. 22 within
//      the summed uncertainties; UDBMnet is zero at the lower Mach numbers in
//      Figs. 19-20 (p. 7): at Mach <= 0.9 it is within its uncertainty of 0.
// (11) Regression check, not validation (supervisor D-29-review-1, fix 1):
//      it guards the extracted values against change and validates nothing.
//      Chosen after the first run, disclosed: the check written first was
//      Eq. (14) as printed, Total = RSS of the four plotted components. It
//      fails at all 96 points (the plotted Total is 4-40 % higher), and the
//      remainder is the plotted UEXP to within the reading: the plotted Total
//      of Figs. 19, 21, 23, 24 equals sqrt(UDBMnet^2 + UDBI^2 + UDBM,Re^2 +
//      2 UEXP^2) within u_total + the propagated component uncertainties at
//      every point. [推導] one reading: the UEXP curve is 3 sigma_rep for a
//      single term while the Total uses Eq. (7) (n = 2); the paper does not
//      say. Report-only: Figs. 20 and 22 (AT 4 deg) fit neither form [找不到];
//      the remainder is printed. Eq. (14) as printed is asserted to fail, so a
//      change in either reading is seen.
const A106 = 'data/reference/aero_analogs/ares_a106_uq_figs19_24.yaml';
const A106_SERIES = ['UDBMnet', 'UDBI', 'UEXP', 'UDBM_Re_CFD'];
type A106Fig = {
  figure: number;
  axes: { mach: number[]; value: number[] };
  calibration_max_abs_residual: { mach: number; value: number };
  points: Record<string, number[][]>;
  total: (number | string)[][];
};
type A106File = { status: string; similarity: string; applicability: string; source: string; capture: Obj; series: string[]; figures: A106Fig[] };
// point_columns: [mach_nominal, mach, u_mach, value, u_value, vertex_pt, marker_pt]
// total_columns: [mach_nominal, mach, value, u_value, method]

function a106Problems(t: A106File): string[] {
  const bad: string[] = [];
  if (!/^[0-9a-f]{64}$/.test(String(t.capture.pdf_sha256))) bad.push('capture: no PDF checksum');
  if (typeof t.capture.uncertainty_rule !== 'string') bad.push('capture: no uncertainty rule');
  if (t.status !== 'analog') bad.push('not marked analog');
  for (const f of ['similarity', 'applicability'] as const) if (typeof t[f] !== 'string' || t[f].trim().length < 40) bad.push(`no ${f}`);
  const figs = t.figures.map((g) => g.figure);
  if (JSON.stringify(figs) !== JSON.stringify([19, 20, 21, 22, 23, 24])) bad.push(`figures ${figs.join(',')}`);
  for (const g of t.figures) {
    const cal = g.calibration_max_abs_residual;
    const [m0, m1] = g.axes.mach;
    const [v0, v1] = g.axes.value;
    if (JSON.stringify(Object.keys(g.points)) !== JSON.stringify(A106_SERIES)) bad.push(`Fig. ${g.figure}: series ${Object.keys(g.points).join(',')}`);
    for (const s of A106_SERIES) {
      const rows = g.points[s] ?? [];
      if (rows.length !== 16) bad.push(`Fig. ${g.figure} ${s}: ${rows.length} points`);
      rows.forEach((r, i) => {
        const [nom, m, um, v, uv] = r;
        const id = `Fig. ${g.figure} ${s} #${i + 1}`;
        if (!(Number.isFinite(um) && um > 0 && um >= cal.mach)) bad.push(`${id}: u_mach ${um} below the calibration residual`);
        if (!(Number.isFinite(uv) && uv > 0 && uv >= cal.value)) bad.push(`${id}: u_value ${uv} below the calibration residual`);
        if (!(m >= m0 - um && m <= m1 + um)) bad.push(`${id}: Mach ${m} off the plotted axis`);
        if (!(v >= v0 - uv && v <= v1 + uv)) bad.push(`${id}: value ${v} off the plotted axis`);
        if (Math.abs(m - nom) > um) bad.push(`${id}: Mach ${m} is not the nominal ${nom}`);
        const other = g.points[A106_SERIES[0]][i];
        if (Math.abs(m - other[1]) > um + other[2]) bad.push(`${id}: Mach ${m} differs from ${A106_SERIES[0]}`);
      });
    }
    if (g.total.length !== 16) bad.push(`Fig. ${g.figure} total: ${g.total.length} points`);
    g.total.forEach((r, i) => {
      const [nom, m, v, uv] = r as number[];
      const id = `Fig. ${g.figure} total #${i + 1}`;
      if (!(Number.isFinite(uv) && uv > 0 && uv >= cal.value)) bad.push(`${id}: u_value ${uv} below the calibration residual`);
      if (!(v >= v0 - uv && v <= v1 + uv)) bad.push(`${id}: value ${v} off the plotted axis`);
      if (nom !== g.points[A106_SERIES[0]][i]?.[0]) bad.push(`${id}: nominal Mach ${nom} differs from the components`);
      if (!(m >= m0 && m <= m1)) bad.push(`${id}: Mach ${m} off the plotted axis`);
    });
  }
  return bad;
}

function a106AngleProblems(t: A106File): string[] {
  const bad: string[] = [];
  const fig = (n: number) => t.figures.find((g) => g.figure === n) as A106Fig;
  for (const [a, b] of [[19, 20], [21, 22]]) {
    for (const s of ['UDBMnet', 'UDBI', 'UEXP']) {
      fig(a).points[s].forEach((r, i) => {
        const q = fig(b).points[s][i];
        if (Math.abs(r[3] - q[3]) > r[4] + q[4]) bad.push(`${s} at Mach ${r[0]}: Fig. ${a} ${r[3]} vs Fig. ${b} ${q[3]}`);
      });
    }
  }
  for (const n of [19, 20]) for (const r of fig(n).points.UDBMnet) if (r[0] <= 0.9 && Math.abs(r[3]) > r[4]) bad.push(`Fig. ${n} UDBMnet at Mach ${r[0]} is ${r[3]}, not 0`);
  return bad;
}

/** Total against sqrt(sum w_k c_k^2): the differences beyond u_total + propagated u. */
function a106TotalProblems(g: A106Fig, wExp: number): string[] {
  const bad: string[] = [];
  const w = [1, 1, wExp, 1];
  for (let i = 0; i < 16; i++) {
    const c = A106_SERIES.map((s) => g.points[s][i][3]);
    const u = A106_SERIES.map((s) => g.points[s][i][4]);
    const r = Math.sqrt(c.reduce((a, x, k) => a + w[k] * x * x, 0));
    const prop = c.reduce((a, x, k) => a + w[k] * Math.abs(x) * u[k], 0) / r;
    const [nom, , tot, ut] = g.total[i] as number[];
    if (Math.abs(tot - r) > ut + prop) bad.push(`Fig. ${g.figure} Mach ${nom}: Total ${tot}, RSS ${r.toPrecision(4)}`);
  }
  return bad;
}

describe('C101 ARES_A106_UQ2010 uncertainty figures (D-29)', () => {
  const a106 = () => read(A106) as unknown as A106File;

  it('the source links the digitized file, whose record matches the script in tools/', () => {
    const src = (doc().sources as Obj).ARES_A106_UQ2010 as Obj;
    expect(src.digitized).toBe(A106);
    expect(src.kind).toBe('primary');
    const t = a106();
    expect(t.source).toBe(src.url);
    const script = readFileSync(`${root}${String(t.capture.script)}`);
    const sha = (b: Buffer) => createHash('sha256').update(b).digest('hex');
    expect(sha(script)).toBe(t.capture.script_sha256);
    // A one-byte change to the script no longer matches the record.
    expect(sha(Buffer.concat([script, Buffer.from('\n')]))).not.toBe(t.capture.script_sha256);
  });

  it('every point has an uncertainty, lies on its axes and sits on the nominal Mach; analog with a rationale', () => {
    const t = a106();
    expect(a106Problems(t)).toEqual([]);
    const b = clone(t);
    b.figures[0].points.UEXP[0][4] = 0;
    b.figures[2].points.UDBI[3][3] = 2;
    b.figures[4].points.UEXP[5][1] = 1.2;
    b.figures[5].total[0][3] = 0;
    b.status = 'sourced';
    b.capture.pdf_sha256 = 'unknown';
    expect(a106Problems(b)).toEqual([
      'capture: no PDF checksum',
      'not marked analog',
      'Fig. 19 UEXP #1: u_value 0 below the calibration residual',
      'Fig. 21 UDBI #4: value 2 off the plotted axis',
      'Fig. 23 UEXP #6: Mach 1.2 is not the nominal 1.1',
      'Fig. 23 UEXP #6: Mach 1.2 differs from UDBMnet',
      'Fig. 24 total #1: u_value 0 below the calibration residual',
    ]);
  });

  it('only the Reynolds-increment term changes with angle of attack; UDBMnet is 0 at low Mach in Figs. 19-20', () => {
    const t = a106();
    expect(a106AngleProblems(t)).toEqual([]);
    const b = clone(t);
    b.figures[1].points.UDBI[8][3] += 0.001;
    b.figures[0].points.UDBMnet[1][3] = 0.002;
    expect(a106AngleProblems(b)).toEqual([
      `UDBMnet at Mach 0.8: Fig. 19 0.002 vs Fig. 20 ${t.figures[1].points.UDBMnet[1][3]}`,
      `UDBI at Mach 1.6: Fig. 19 ${t.figures[0].points.UDBI[8][3]} vs Fig. 20 ${b.figures[1].points.UDBI[8][3]}`,
      'Fig. 19 UDBMnet at Mach 0.8 is 0.002, not 0',
    ]);
  });

  it('(11) regression check, not validation: the extracted Total matches the RSS with UEXP counted twice (Figs. 19, 21, 23, 24) and not Eq. (14) as printed', () => {
    const t = a106();
    for (const g of t.figures) {
      const once = a106TotalProblems(g, 1);
      const twice = a106TotalProblems(g, 2);
      console.log(`C101 A106: Fig. ${g.figure}: Eq. (14) as printed misses at ${once.length}/16, with 2 UEXP^2 at ${twice.length}/16`);
      expect(once.length, `Fig. ${g.figure}`).toBe(16);
      if ([19, 21, 23, 24].includes(g.figure)) expect(twice, `Fig. ${g.figure}`).toEqual([]);
      else {
        // Report-only (AT 4 deg): the part of Total^2 left after 2 UEXP^2 + UDBMnet^2 + UDBI^2, against UDBM,Re^2.
        for (let i = 0; i < 16; i++) {
          const c = A106_SERIES.map((s) => g.points[s][i][3]);
          const tot = g.total[i][2] as number;
          const x = Math.sqrt(Math.max(0, tot * tot - 2 * c[2] ** 2 - c[0] ** 2 - c[1] ** 2));
          console.log(`C101 A106 (report-only): Fig. ${g.figure} Mach ${String(g.total[i][0])}: remainder ${x.toFixed(4)}, UDBM,Re ${c[3]}, ratio ${(x / c[3]).toFixed(3)}`);
        }
      }
    }
    const b = clone(t);
    b.figures[4].total[10][2] = (b.figures[4].total[10][2] as number) * 1.01;
    expect(a106TotalProblems(b.figures[4], 2)).toEqual([`Fig. 23 Mach 2: Total ${String(b.figures[4].total[10][2])}, RSS ${String(Math.sqrt([0, 1, 2, 3].reduce((a, k) => a + (k === 2 ? 2 : 1) * t.figures[4].points[A106_SERIES[k]][10][3] ** 2, 0)).toPrecision(4))}`]);
  });
});
