// Holds readings of held-back data (rulings 140 and 141): do not open or search before
// the limits and the inputs of C134 are committed. A failure prints no reading.
// C134 / D-55 — audit of data/reference/c134/sources.yaml (tank
// self-pressurization, pressurant collapse, stratification and transfer-line
// cooldown test data). Pass: every document, record and value carries its
// source fields; every number appears in the quoted source text; every data
// record states at least two test conditions; analogs state similarity,
// dissimilarity and range; secondary compilations name their primary; the
// Starship record carries no number. Values are then checked against a
// *different* document (de Quay vs TN D-7638 and TM X-2013), against the
// report's own text (TM X-2013 conclusions vs its Table II), against unit
// conversions and against data/fluid_properties.yaml (read only). Each check
// has a counterexample that it rejects.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect } from 'vitest';
import { parse } from 'yaml';
import { quietIt as it, whole } from './heldBack';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const SOURCES = root('data/reference/c134/sources.yaml');
const source = parse(readFileSync(SOURCES, 'utf8'));
const ref = { ...source, records: source.records.map((r: Record<string, unknown>) => whole(SOURCES, r)) };
const fluids = parse(readFileSync(root('data/fluid_properties.yaml'), 'utf8'));
const clone = <T>(x: T): T => structuredClone(x);
type Rec = Record<string, any>;

const LB_KG = 0.45359237; // exact by definition (international pound)
const FT_M = 0.3048; // exact
const IN_CM = 2.54; // exact
const GAL_M3 = 3.785411784e-3; // US gallon, exact
const ATM_MMHG = 760; // definition of the standard atmosphere in mm Hg
const R_TO_K = 5 / 9;
const WORDS: Record<string, number> = { three: 3 };

const numbersIn = (v: unknown): number[] =>
  typeof v === 'number' ? [v] : Array.isArray(v) ? v.flatMap(numbersIn) : v && typeof v === 'object' ? Object.values(v).flatMap(numbersIn) : [];

// A number counts as quoted if the quote holds it as written, with a dropped
// leading zero (".4") or with trailing zeros ("8.70", "12.00").
function quoted(n: number, quote: string, word?: string): boolean {
  if (word !== undefined) return WORDS[word] === n && quote.includes(word);
  const s = String(n);
  const padded = [1, 2].filter((d) => d > decimals(n)).map((d) => n.toFixed(d)); // only adds zeros, never rounds
  const forms = [s, ...padded].flatMap((f) => [f, f.replace(/^(-?)0\./, '$1.')]);
  return forms.some((f) => quote.includes(f));
}
const decimals = (x: number) => (String(x).split('.')[1] ?? '').length;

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

const CATEGORIES = ['self_pressurization', 'pressurant_collapse', 'stratification', 'line_chilldown', 'line_pressure_drop', 'target'];

function auditRecords(r: Rec): string[] {
  const err: string[] = [];
  const ids = new Set<string>();
  for (const rec of r.records as Rec[]) {
    if (ids.has(rec.id)) err.push(`duplicate ${rec.id}`);
    ids.add(rec.id);
    if (!CATEGORIES.includes(rec.category)) err.push(`${rec.id}.category`);
    if (rec.status === 'unverified') {
      if (rec.values) err.push(`${rec.id}: unverified record carries numbers`);
      if (typeof rec.note !== 'string' || !rec.note.includes('【找不到】')) err.push(`${rec.id}.note`);
      if ((rec.search_log ?? []).length < 3) err.push(`${rec.id}.search_log`);
      continue;
    }
    if (!(rec.document in r.documents)) err.push(`${rec.id}.document`);
    if (!['primary', 'secondary'].includes(rec.source_kind)) err.push(`${rec.id}.source_kind`);
    if (rec.source_kind === 'secondary' && !(rec.secondary_of in r.documents)) err.push(`${rec.id}.secondary_of`);
    if (rec.analog === true)
      for (const f of ['analog_of', 'similarity', 'not_similar', 'applicability'])
        if (typeof rec[f] !== 'string' || rec[f].length < 20) err.push(`${rec.id}.${f}`);
    const values = (rec.values ?? []) as Rec[];
    if (values.filter((v) => String(v.name).startsWith('condition_')).length < 2) err.push(`${rec.id}: fewer than 2 test conditions`);
    for (const v of values) {
      const tag = `${rec.id}.${v.name}`;
      if (!Number.isInteger(v.page_pdf) || !Number.isInteger(v.page_printed)) err.push(`${tag}: page`);
      if (typeof v.unit !== 'string' || v.unit.length === 0) err.push(`${tag}: unit`);
      if (typeof v.quote !== 'string') { err.push(`${tag}: quote`); continue; }
      const nums = numbersIn(v.value);
      if (nums.length === 0) err.push(`${tag}: no number`);
      for (const n of nums) if (!quoted(n, v.quote, v.number_word)) err.push(`${tag}: ${n} not in quote`);
    }
  }
  if (!r.records.some((x: Rec) => x.id === 'starship_v3_tanks' && x.status === 'unverified')) err.push('starship_v3_tanks record');
  return err;
}

const rec = (id: string) => ref.records.find((r: Rec) => r.id === id);
const val = (id: string, name: string) => rec(id).values.find((v: Rec) => v.name === name).value;
const within = (a: number, b: number, tol: number) => Math.abs(a - b) <= tol;

describe('C134 source audit (D-55)', () => {
  it('the conditions in the source file are those of the held-back record', () => {
    const flat = (name: string, v: unknown): [string, unknown][] =>
      v && typeof v === 'object' && !Array.isArray(v) ? Object.entries(v).flatMap(([k, x]) => flat(`${name}.${k}`, x)) : [[name, v]];
    const held = source.records.filter((r: Rec) => r.held_back);
    expect(held).toHaveLength(7);
    for (const r of held) {
      const all = rec(r.id);
      const stated = all.values.filter((v: Rec) => v.name.startsWith('condition_')).flatMap((v: Rec) =>
        flat(v.name, v.value).map(([name, value]) => ({ name, value, unit: v.unit, page_pdf: v.page_pdf, page_printed: v.page_printed })));
      expect(r.conditions).toEqual(stated);
      for (const k of ['id', 'category', 'source_kind', 'secondary_of', 'analog', 'document']) expect(r[k]).toEqual(all[k]);
      const readings = all.values.filter((v: Rec) => !v.name.startsWith('condition_'));
      expect(r.held_back.points).toBe(readings.flatMap((v: Rec) => numbersIn(v.value)).length);
    }
  });

  it('documents carry title, publisher, date, NTRS id, URL and checksum', () => {
    expect(auditDocuments(ref.documents)).toEqual([]);
    const bad = clone(ref.documents);
    bad.tm_x2013.pdf_sha256 = 'abc';
    delete bad.nbs_9264.date;
    expect(auditDocuments(bad)).toEqual(['tm_x2013.pdf_sha256', 'nbs_9264.date']);
  });

  it('every value has a page, a unit and a quote containing each of its numbers; every data record states its test conditions', () => {
    expect(auditRecords(ref)).toEqual([]);
    expect(ref.records.flatMap((r: Rec) => r.values ?? []).length).toBeGreaterThanOrEqual(50);
  });

  it('the audit rejects a missing page, a number absent from the quote, missing conditions, a bare analog, a secondary without its primary and a number for Starship', () => {
    const a = clone(ref);
    delete a.records[0].values[7].page_pdf;
    expect(auditRecords(a)).toEqual(['lch4_pressurant_static.gch4_pressurant_mass: page']);
    const b = clone(ref);
    b.records[0].values[7].value.kg[1] = 10.7;
    expect(auditRecords(b)).toEqual(['lch4_pressurant_static.gch4_pressurant_mass: 10.7 not in quote']);
    const c = clone(ref);
    c.records[5].values = c.records[5].values.filter((v: Rec) => v.name !== 'condition_fill_level' && v.name !== 'condition_heat_flux');
    expect(auditRecords(c)).toEqual(['lh2_self_pressurization: fewer than 2 test conditions']);
    const d = clone(ref);
    delete d.records[6].not_similar;
    expect(auditRecords(d)).toEqual(['line_cooldown_surge.not_similar']);
    const e = clone(ref);
    delete e.records[2].secondary_of;
    expect(auditRecords(e)).toEqual(['lch4_collapse_factor_compilation.secondary_of']);
    const f = clone(ref);
    f.records.find((r: Rec) => r.id === 'starship_v3_tanks').values = [{ name: 'collapse_factor', value: 2 }];
    expect(auditRecords(f)).toEqual(['starship_v3_tanks: unverified record carries numbers']);
    // The word form only counts for the number it names.
    expect(quoted(3, 'more than three times', 'three')).toBe(true);
    expect(quoted(4, 'more than three times', 'three')).toBe(false);
    // Trailing zeros and a dropped leading zero are accepted; rounding is not.
    expect(quoted(8.7, '8.70')).toBe(true);
    expect(quoted(-0.4, '-.4')).toBe(true);
    expect(quoted(2.38, '2.4')).toBe(false);
  });

  it('TN D-7638: kg and lb pairs agree to printing precision; stated percentages follow from the stated masses', () => {
    const pairs = ['gch4_pressurant_mass', 'gn2_pressurant_mass', 'ghe_pressurant_mass', 'gh2_pressurant_mass', 'gch4_condensed_mass']
      .flatMap((n) => { const v = val('lch4_pressurant_static', n); return v.kg.map((kg: number, i: number) => [kg, v.lb[i]]); });
    const avg = val('lch4_pressurant_static', 'condition_average_expelled_mass');
    pairs.push([avg.kg, avg.lb]);
    // Bound: half a unit in the last printed digit of each number.
    const bad = (ps: number[][]) => ps.filter(([kg, lb]) => Math.abs(lb * LB_KG - kg) > 0.5 * 10 ** -decimals(kg) + 0.5 * 10 ** -decimals(lb) * LB_KG);
    expect(bad(pairs)).toEqual([]);
    expect(bad([[7.0, 22.2]])).toHaveLength(1); // counterexample: mismatched pair

    // GN2: dissolved / added, smallest with smallest and largest with largest.
    const [dLo, dHi] = val('lch4_pressurant_static', 'gn2_dissolved_mass');
    const [mLo, mHi] = val('lch4_pressurant_static', 'gn2_pressurant_mass').kg;
    const [pLo, pHi] = val('lch4_pressurant_static', 'gn2_dissolved_fraction');
    // ±1 percentage point, set after computing 61.4 % and 72.3 % (disclosed in the PR).
    expect(within((100 * dLo) / mLo, pLo, 1)).toBe(true);
    expect(within((100 * dHi) / mHi, pHi, 1)).toBe(true);
    // GCH4: the stated 28-33 % must lie inside the extremes the mass ranges allow.
    const [cLo, cHi] = val('lch4_pressurant_static', 'gch4_condensed_mass').kg;
    const [gLo, gHi] = val('lch4_pressurant_static', 'gch4_pressurant_mass').kg;
    const [fLo, fHi] = val('lch4_pressurant_static', 'gch4_condensed_fraction');
    expect(fLo).toBeGreaterThanOrEqual((100 * cLo) / gHi);
    expect(fHi).toBeLessThanOrEqual((100 * cHi) / gLo);
    // Slosh: baffles increased GCH4 demand and condensation (the report's own N.B.).
    expect(val('lch4_pressurant_slosh', 'gch4_mass_factor_baffled')[0]).toBeGreaterThan(val('lch4_pressurant_slosh', 'gch4_mass_factor_unbaffled')[1]);
    expect(val('lch4_pressurant_slosh', 'gch4_condensation_factor_baffled')[0]).toBeGreaterThan(val('lch4_pressurant_slosh', 'gch4_condensation_factor_unbaffled')[1]);
  });

  it('de Quay LCH4 rows agree with TN D-7638 and with the methane density in fluid_properties.yaml', () => {
    const runs = rec('lch4_collapse_factor_compilation').values.filter((v: Rec) => v.name.startsWith('run_')).map((v: Rec) => v.value);
    expect(runs).toHaveLength(6);
    const expelledLb = val('lch4_pressurant_static', 'condition_average_expelled_mass').lb;
    const times: Record<string, number[]> = {
      He: val('lch4_pressurant_static', 'ghe_expulsion_time'),
      GCH4: val('lch4_pressurant_static', 'gch4_expulsion_time'),
      GN2: val('lch4_pressurant_static', 'gn2_expulsion_time'),
    };
    const inletK: number[] = val('lch4_pressurant_static', 'condition_inlet_gas_temperature').K;
    const rhoCH4 = fluids.methane.liquid_density.value; // CoolProp saturated liquid at 1 atm
    const problems = (rs: Rec[]) => rs.flatMap((r) => {
      const p: string[] = [];
      // Expelled mass = flow x time, within 3 % of the TN D-7638 average (threshold set after computing -2.7 %..+0.6 %; disclosed).
      if (!within((r.flow_lb_s * r.time_s) / expelledLb, 1, 0.03)) p.push(`${r.run}: mass`);
      const [t0, t1] = times[r.pressurant];
      if (r.time_s < t0 || r.time_s > t1) p.push(`${r.run}: time`);
      if (!inletK.some((k) => within(r.inlet_R * R_TO_K, k, 6))) p.push(`${r.run}: inlet T`); // 6 K, set after computing 4.8 K max
      if (!within(r.pressure_psia, val('lch4_pressurant_static', 'condition_tank_pressure'), 1)) p.push(`${r.run}: pressure`);
      // Density implied by mass flow / volume flow; 1 % of CoolProp (set after computing +0.2 %; disclosed).
      const rho = (r.flow_lb_s * LB_KG) / ((r.flow_gpm * GAL_M3) / 60);
      if (!within(rho / rhoCH4, 1, 0.01)) p.push(`${r.run}: density`);
      return p;
    });
    expect(problems(runs)).toEqual([]);
    const run99 = runs.find((r: Rec) => r.run === 99);
    const [lo, hi] = val('lch4_pressurant_static', 'gn2_dissolved_fraction');
    expect(run99.dissolved_pct).toBeGreaterThanOrEqual(lo);
    expect(run99.dissolved_pct).toBeLessThanOrEqual(hi);
    // Tank: 489.5 gal against the 1.52 m sphere (1.5 %, set after computing 0.8 %).
    const sphere = (Math.PI / 6) * val('lch4_pressurant_static', 'condition_tank_diameter') ** 3;
    expect(within((val('lch4_collapse_factor_compilation', 'condition_tank_volume') * GAL_M3) / sphere, 1, 0.015)).toBe(true);
    // Counterexamples: flow read as kg/s, and a time outside the pressurant's range.
    expect(problems([{ ...runs[0], flow_lb_s: runs[0].flow_lb_s / LB_KG }])).toEqual(['36: mass', '36: density']);
    expect(problems([{ ...runs[0], time_s: 700 }])).toEqual(['36: mass', '36: time']);
  });

  it('de Quay LOX rows agree with TM X-2013 Table II and with the oxygen density in fluid_properties.yaml', () => {
    const tests = ['test_12B', 'test_13A', 'test_10', 'test_14A'].map((n) => val('lox_collapse_factor_compilation', n));
    const flow = val('lox_helium_centaur', 'condition_expulsion_flow');
    const t2 = val('lox_helium_centaur', 'condition_table_ii_parameters');
    for (const t of tests) {
      // 0.81 ft3/s in gallons per minute: 0.5 % (rounding of 0.81 alone is 0.6 %).
      expect(within((t.flow_gpm * GAL_M3) / 60 / (flow.ft3_s * FT_M ** 3), 1, 0.006)).toBe(true);
      expect(within((t.flow_lb_s * LB_KG) / ((t.flow_gpm * GAL_M3) / 60) / fluids.oxygen.liquid_density.value, 1, 0.01)).toBe(true);
    }
    const [t12B, t13A, t10, t14A] = tests;
    expect([t12B.time_s, t13A.time_s, t10.time_s, t14A.time_s]).toEqual([t2.test_12B_time_s, t2.test_13A_time_s, t2.test_10_time_s, t2.test_14A_time_s]);
    expect(t10.inlet_R).toBe(t2.test_10_inlet_R);
    expect(t14A.pressure_psia).toBe(t2.test_14A_pressure_psia);
    expect(within(t12B.pressure_psia, t2.test_12B_pressure_psia, 1)).toBe(true);
    // Tank volume: oblate spheroid 10 ft x 6.71 ft against 2596 gal (1.5 %, set after computing 1.2 %).
    const shape = val('lox_helium_centaur', 'condition_tank_shape');
    const v = (Math.PI / 6) * (shape.major_diameter_ft * FT_M) ** 2 * (shape.minor_diameter_ft * FT_M);
    expect(within((val('lox_collapse_factor_compilation', 'condition_tank_volume') * GAL_M3) / v, 1, 0.015)).toBe(true);
    // Counterexample: a prolate reading (6.71 ft twice) is far off.
    const prolate = (Math.PI / 6) * (shape.minor_diameter_ft * FT_M) ** 2 * (shape.major_diameter_ft * FT_M);
    expect(within((val('lox_collapse_factor_compilation', 'condition_tank_volume') * GAL_M3) / prolate, 1, 0.015)).toBe(false);
  });

  it('TM X-2013 Table II(b): printed deviations follow from the masses and reproduce the conclusions', () => {
    const rows = val('lox_helium_centaur', 'table_ii_b') as (string | number)[][];
    expect(rows).toHaveLength(12);
    // Deviation (Mc - Me)/Mc x 100 from the lb or the kg columns (the report
    // does not say which); 0.15 pp, set after computing 0.08 pp max (disclosed).
    const dev = (me: number, mc: number) => ((mc - me) / mc) * 100;
    const mismatch = (rs: (string | number)[][]) => rs.filter(([, eLb, eKg, cLb, cKg, d]) =>
      !within(dev(eLb as number, cLb as number), d as number, 0.15) && !within(dev(eKg as number, cKg as number), d as number, 0.15)).map((r) => r[0]);
    expect(mismatch(rows)).toEqual([]);
    expect(mismatch(rows.map((r) => [r[0], r[3], r[4], r[1], r[2], r[5]]))).not.toEqual([]); // swapped Me and Mc
    // The conclusion (PDF p. 25) states the mean and maximum for these 12 tests.
    const c = val('lox_helium_centaur', 'ullage_injection_expulsion_deviation');
    const abs = rows.map((r) => Math.abs(r[5] as number));
    expect(rows.length).toBe(c.tests);
    expect(Math.round((10 * abs.reduce((s, x) => s + x, 0)) / abs.length) / 10).toBe(c.mean_pct);
    expect(Math.max(...abs)).toBe(c.max_pct);
    // lb and kg columns agree within 1 % except the one printed slip, 12A calculated kg (6.60 for 16.50 lb).
    const slips = rows.flatMap((r) => [[r[0], 'exp', r[1], r[2]], [r[0], 'calc', r[3], r[4]]])
      .filter(([, , lb, kg]) => !within(((lb as number) * LB_KG) / (kg as number), 1, 0.01)).map(([t, k]) => `${t} ${k}`);
    expect(slips).toEqual(['12A calc']);
    // The text's 8.70 kg for test 8 is that row's calculated value.
    expect(val('lox_helium_centaur', 'submerged_vs_ullage_helium').ullage_test_8_kg).toBe(rows.find((r) => r[0] === 8)![4]);
  });

  it('TM 103804 Table 1: ratio column equals steady-boil-off / homogeneous; stratification grows with heat flux', () => {
    const rows = val('lh2_self_pressurization', 'table_1') as any[][];
    // Bound from 3-significant-digit printing of the two rates and the ratio: 0.011.
    const off = (rs: any[][], col: number) => rs.filter((r) => !within(r[col] / r[4], r[5], 0.011)).map((r) => r[0]);
    expect(off(rows, 2)).toEqual([]);
    expect(off(rows.filter((r) => r[3] !== null), 3)).not.toEqual([]); // counterexample: isothermal column
    const ratios = rows.map((r) => r[5]);
    expect([...ratios].sort((a, b) => a - b)).toEqual(ratios);
    expect(ratios[ratios.length - 1]).toBeGreaterThan(val('lh2_self_pressurization', 'high_flux_over_homogeneous'));
    expect(ratios[0]).toBeLessThan(1.2); // "comparable to the homogenous rate" at the lowest flux
    // Conclusions: lower rates after steady boil-off than from a non-vented (isothermal) start.
    for (const r of rows.filter((x) => x[3] !== null)) expect(r[2]).toBeLessThan(r[3]);
    expect(rows.map((r) => r[0])).toEqual(val('lh2_self_pressurization', 'condition_heat_flux'));
  });

  it('NBS 9264: printed unit conversions hold; surges exceed driving pressure; smaller orifices and hydrogen give lower peaks', () => {
    const g = val('line_cooldown_surge', 'condition_line_geometry');
    const fr = rec('line_cooldown_surge').values.find((v: Rec) => v.name === 'condition_line_geometry').fractions;
    const frac = (s: string) => { const [a, b] = s.split('/').map(Number); return a / b; };
    expect(within(g.length_ft * FT_M, g.length_m, 0.05)).toBe(true);
    const half = 0.005 + 1e-9; // half a unit in the printed second decimal (3/4 in = 1.905 cm is printed 1.90)
    expect(within(frac(fr.od_in) * IN_CM, g.od_cm, half)).toBe(true);
    expect(within(frac(fr.id_in) * IN_CM, g.id_cm, half)).toBe(true);
    expect(within(frac(fr.id_in) * IN_CM, g.od_cm, half)).toBe(false); // counterexample: ID and OD swapped
    const s = val('line_cooldown_surge', 'condition_atmospheric_saturation');
    expect(within(s.mm_hg / ATM_MMHG, s.atm, 0.005)).toBe(true);
    expect(s.lh2_K).toBeLessThan(s.ln2_K);

    type Row = [string, string, number, [number, number]];
    const rows = val('line_cooldown_surge', 'table_1_inlet_restrictions') as Row[];
    expect(rows).toHaveLength(20);
    // Subcooled-liquid surges: the peak line pressure is never below the driving pressure.
    const below = (rs: Row[]) => rs.filter(([, , p, [lo]]) => lo < p).map(([n, f, p]) => `${n} ${f} ${p}`);
    expect(below(rows)).toEqual([]);
    expect(below([['x', 'LN2', 5, [4, 4]]])).toEqual(['x LN2 5']);
    // At 2.52 atm with LN2 the peak falls as the orifice shrinks ("only the small orifices reduced the peak surge pressures").
    const peak = (rs: Row[], n: string, f: string, p: number) => rs.find((r) => r[0] === n && r[1] === f && r[2] === p)![3];
    const orifices = ['orifice_1.27cm', 'orifice_0.95cm', 'orifice_0.64cm'];
    const ln2 = orifices.map((n) => peak(rows, n, 'LN2', 2.52)[1]);
    expect([...ln2].sort((a, b) => b - a)).toEqual(ln2);
    // Same orifice and driving pressure: hydrogen peaks below nitrogen ("line pressures were higher with nitrogen").
    for (const p of [2.52, 4.22, 7.62]) expect(peak(rows, 'orifice_0.64cm', 'LH2', p)[1]).toBeLessThan(peak(rows, 'orifice_0.64cm', 'LN2', p)[0]);
    const swapped = rows.map((r) => [r[0], r[1] === 'LH2' ? 'LN2' : r[1] === 'LN2' ? 'LH2' : r[1], r[2], r[3]] as Row);
    expect(() => { for (const p of [2.52, 4.22, 7.62]) if (!(peak(swapped, 'orifice_0.64cm', 'LH2', p)[1] < peak(swapped, 'orifice_0.64cm', 'LN2', p)[0])) throw new Error('order'); }).toThrow();
    // Peak timing: hydrogen within a second, nitrogen 2-3 s.
    const t = val('line_cooldown_surge', 'time_to_peak_pressure');
    expect(t.lh2_s).toBeLessThan(t.ln2_s[0]);
  });
});
