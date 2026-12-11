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
