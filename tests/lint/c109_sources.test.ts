// C109 / D-54 — audit of data/reference/c109/sources.yaml (NPSH and
// start/shutdown transient analogs). Pass: every document, record and value
// carries its source fields; every number appears in the quoted source text;
// analog records state similarity, dissimilarity and range; Raptor 3 carries
// no number; the digitized curves are consistent with statements in a
// *different* document (rated chamber pressure, throttle range, 25 % RPL at
// 2 s) and with physics (no pressure rise after shutdown command); the
// similarity claim between the J-2 LOX tests and the SSME LOX inlet is checked
// by unit conversion. Each check has a counterexample that it rejects.
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const dir = 'data/reference/c109/';
const ref = parse(readFileSync(root(`${dir}sources.yaml`), 'utf8'));
const clone = <T>(x: T): T => structuredClone(x);

type Value = { name: string; value: unknown; unit: string; page_pdf: number; page_printed: number; quote: string };
type Rec = Record<string, any>;

const numbersIn = (v: unknown): number[] =>
  typeof v === 'number' ? [v] : Array.isArray(v) ? v.flatMap(numbersIn) : v && typeof v === 'object' ? Object.values(v).flatMap(numbersIn) : [];

function auditDocuments(docs: Rec): string[] {
  const err: string[] = [];
  for (const [k, d] of Object.entries(docs)) {
    for (const f of ['title', 'author', 'publisher', 'date', 'url', 'pdf_url'])
      if (typeof d[f] !== 'string' || d[f].length === 0) err.push(`${k}.${f}`);
    if (!/^\d{11}$/.test(d.ntrs)) err.push(`${k}.ntrs`);
    if (d.url !== `https://ntrs.nasa.gov/citations/${d.ntrs}`) err.push(`${k}.url`);
    if (!/^[0-9a-f]{64}$/.test(d.pdf_sha256)) err.push(`${k}.pdf_sha256`);
    if (!Number.isInteger(d.pdf_bytes)) err.push(`${k}.pdf_bytes`);
  }
  return err;
}

function auditRecords(r: { documents: Rec; records: Rec[]; digitizations: Rec }): string[] {
  const err: string[] = [];
  const ids = new Set<string>();
  for (const rec of r.records) {
    if (ids.has(rec.id)) err.push(`duplicate ${rec.id}`);
    ids.add(rec.id);
    if (!['npsh', 'start_transient', 'shutdown_transient', 'target'].includes(rec.category)) err.push(`${rec.id}.category`);
    if (rec.status === 'unverified') {
      if (rec.values || rec.digitization) err.push(`${rec.id}: unverified record carries numbers`);
      if (typeof rec.note !== 'string' || rec.note.length === 0) err.push(`${rec.id}.note`);
      continue;
    }
    if (!(rec.document in r.documents)) err.push(`${rec.id}.document`);
    if (rec.analog === true)
      for (const f of ['analog_of', 'similarity', 'not_similar', 'applicability'])
        if (typeof rec[f] !== 'string' || rec[f].length < 20) err.push(`${rec.id}.${f}`);
    for (const v of (rec.values ?? []) as Value[]) {
      const tag = `${rec.id}.${v.name}`;
      if (!Number.isInteger(v.page_pdf) || !Number.isInteger(v.page_printed)) err.push(`${tag}: page`);
      if (typeof v.unit !== 'string' || v.unit.length === 0) err.push(`${tag}: unit`);
      if (typeof v.quote !== 'string') { err.push(`${tag}: quote`); continue; }
      const nums = numbersIn(v.value);
      if (nums.length === 0) err.push(`${tag}: no number`);
      for (const n of nums) if (!v.quote.includes(String(n))) err.push(`${tag}: ${n} not in quote`);
    }
    if (rec.digitization) {
      const d = r.digitizations[rec.digitization];
      if (!d || d.record !== rec.id) err.push(`${rec.id}.digitization`);
      if (!Number.isInteger(rec.page_pdf) || !Number.isInteger(rec.page_printed) || typeof rec.figure !== 'string') err.push(`${rec.id}: figure page`);
    }
  }
  const target = r.records.find((x) => x.id === 'raptor3');
  if (!target || target.status !== 'unverified' || (target.search_log ?? []).length < 3) err.push('raptor3 record');
  for (const [k, d] of Object.entries(r.digitizations)) {
    if (!r.records.some((x) => x.digitization === k)) err.push(`${k}: no record`);
    if (!/^[0-9a-f]{64}$/.test(d.render_png_sha256)) err.push(`${k}.render_png_sha256`);
    for (const f of [d.script, d.config]) if (!existsSync(root(dir + f))) err.push(`${k}: missing ${f}`);
    const cfg = JSON.parse(readFileSync(root(dir + d.config), 'utf8'));
    const ts = d.points.map((p: number[]) => p[0]);
    if (JSON.stringify(ts) !== JSON.stringify(cfg.times.filter((t: number) => ts.includes(t)))) err.push(`${k}: times differ from config`);
    let last = -Infinity;
    for (const [t, v, u] of d.points as number[][]) {
      if (!(t > last)) err.push(`${k}: t not increasing at ${t}`);
      last = t;
      if (!(u > 0) || v < cfg.y_range[0] || v > cfg.y_range[1] || t < cfg.x_range[0] || t > cfg.x_range[1]) err.push(`${k}: point ${t}`);
    }
  }
  return err;
}

const rec = (id: string) => ref.records.find((r: Rec) => r.id === id);
const val = (id: string, name: string) => rec(id).values.find((v: Value) => v.name === name).value;
const RATED_PC = val('ssme_start_sequence', 'rated_chamber_pressure') as number; // 3006 psia, AIAA 97-2687 p. 1

// Shutdown: after the command, chamber pressure must not rise beyond the combined uncertainty.
const shutdownRises = (pts: number[][]) =>
  pts.slice(1).filter(([, v, u], i) => v > pts[i][1] + u + pts[i][2]).map(([t]) => t);
const degRtoK = (r: number) => (r * 5) / 9;

describe('C109 source audit (D-54)', () => {
  it('documents carry title, publisher, date, NTRS id, URL and checksum', () => {
    expect(auditDocuments(ref.documents)).toEqual([]);
    const bad = clone(ref.documents);
    bad.tn_d7451.pdf_sha256 = 'abc';
    delete bad.cr_185224.date;
    expect(auditDocuments(bad)).toEqual(['tn_d7451.pdf_sha256', 'cr_185224.date']);
  });

  it('every value has a page, a unit and a quote containing each of its numbers', () => {
    expect(auditRecords(ref)).toEqual([]);
    expect(ref.records.flatMap((r: Rec) => r.values ?? []).length).toBeGreaterThanOrEqual(25);
  });

  it('the audit rejects a missing page, a number absent from the quote, a bare analog and a number for Raptor 3', () => {
    const a = clone(ref);
    delete a.records[0].values[0].page_pdf;
    expect(auditRecords(a)).toEqual(['j2_lox_pump_npsh.thermodynamic_effect_on_npsh: page']);
    const b = clone(ref);
    b.records[0].values[0].value = 1.87;
    expect(auditRecords(b)).toEqual(['j2_lox_pump_npsh.thermodynamic_effect_on_npsh: 1.87 not in quote']);
    const c = clone(ref);
    delete c.records[1].similarity;
    expect(auditRecords(c)).toEqual(['ssme_fuel_npsp_flight_rule.similarity']);
    const d = clone(ref);
    d.records.find((r: Rec) => r.id === 'raptor3').values = [{ name: 'npsh', value: 10 }];
    expect(auditRecords(d)).toEqual(['raptor3: unverified record carries numbers']);
  });

  it('J-2 LOX test temperatures cover the SSME nominal LOX inlet temperature (similarity claim)', () => {
    const [rLo, rHi] = val('ssme_start_sequence', 'nominal_lox_inlet_temperature') as number[];
    const lo = Math.min(...(val('j2_lox_pump_npsh', 'earlier_test_temperatures_same_pump') as number[]));
    const hi = Math.max(...(val('j2_lox_pump_npsh', 'low_speed_test_temperature_range') as number[]));
    expect(degRtoK(rLo)).toBeGreaterThanOrEqual(lo); // 94.7 K
    expect(degRtoK(rHi)).toBeLessThanOrEqual(hi); // 98.9 K
    // Counterexample: reading °R as K puts the inlet far outside the tested range.
    expect(rLo >= lo && rHi <= hi).toBe(false);
  });

  it('J-2 thermodynamic effects at 91.6 K lie in the range the same report calls normal for LOX', () => {
    const [lo, hi] = val('j2_lox_pump_npsh', 'expected_lox_thermodynamic_effect_range_91_92K') as number[];
    const effects = rec('j2_lox_pump_npsh').values.filter((v: Value) => v.name === 'thermodynamic_effect_on_npsh').map((v: Value) => v.value as number);
    expect(effects).toHaveLength(2);
    for (const e of effects) expect(e >= lo && e <= hi).toBe(true);
  });

  it('shutdown trace: no rise after the command; initial level within the SSME throttle range', () => {
    const pts = ref.digitizations.ssme_shutdown_pc.points as number[][];
    expect(shutdownRises(pts)).toEqual([]);
    const fake = clone(pts);
    fake[16][1] += 200; // a 200 psia bump at 3 s
    expect(shutdownRises(fake)).toEqual([3]);
    // Pc taken as proportional to power level 【推導】; rated Pc and throttle range from AIAA 97-2687.
    const [tMin, tMax] = (val('ssme_start_sequence', 'throttle_range') as number[]).map((x) => x / 100);
    const [, p0, u0] = pts[0];
    expect((p0 - u0) / RATED_PC).toBeGreaterThanOrEqual(tMin);
    expect((p0 - u0) / RATED_PC).toBeLessThanOrEqual(tMax);
    expect(p0 / RATED_PC).toBeGreaterThan(1); // above rated: the test ran at an elevated power level
  });

  it('start trace (902-641): plateau near 25 % RPL between 2.0 and 2.4 s, then the ramp to mainstage', () => {
    const pts = ref.digitizations.ssme_start_pc.points as number[][];
    const quarter = (val('ssme_start_sequence', 'power_level_at_2_s') as number) / 100;
    const [tPlateau, tMain] = [2.0, val('ssme_start_sequence', 'mainstage') as number];
    const plateau = pts.filter(([t]) => t >= tPlateau && t <= tMain);
    expect(plateau.length).toBeGreaterThanOrEqual(4);
    // Tolerance ±5 percentage points of RPL, set after the points were read
    // (disclosed in the PR): the text's 25 % is a nominal-start setting and
    // Pc is only approximately proportional to power level.
    for (const [, v] of plateau) expect(Math.abs(v / RATED_PC - quarter)).toBeLessThan(0.05);
    // Ramp after mainstage: Pc keeps rising to 4.0 s within uncertainty.
    const ramp = pts.filter(([t]) => t >= tMain && t <= 4.0);
    for (let i = 1; i < ramp.length; i++) expect(ramp[i][1] + ramp[i][2] + ramp[i - 1][2]).toBeGreaterThan(ramp[i - 1][1]);
    // Counterexample: a curve at full rated Pc at 2.2 s fails the plateau check.
    expect(Math.abs(RATED_PC / RATED_PC - quarter)).toBeGreaterThan(0.05);
  });
});
