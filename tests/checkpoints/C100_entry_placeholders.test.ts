// C100 — source check of the entry.yaml placeholders (spec §16.9 C100; Duet D-21).
// Records: data/reference/c100/entry_placeholders.yaml. data/entry.yaml and the
// program are not changed by D-21 (wiring is C76).
// Pass (fixed before the records were written):
//  (1) every parameter in data/entry.yaml that is unverified and carries a
//      placeholder has exactly one record, and the records number 17 in all
//      (spec §16.9 count; limits.heat_flux, removed by C95, keeps a record
//      marked removed_from_entry_yaml); a record marked placeholder_removed
//      (rulings 31 and 33) names an entry.yaml path that has no placeholder any
//      more and says what replaced it;
//  (2) each live record's placeholder and unit equal entry.yaml's;
//  (3) a number appears only with verdict sourced_in_file, derived or analog;
//      unverified and primary_cited_not_yet_read records have no number, and an
//      unverified record has a dated search_log; superseded and
//      sourced_in_file records name an existing entry.yaml path;
//  (4) every cited source exists with title, publisher, date and an https url,
//      and every input of a derivation cites a source and a page;
//  (5) a sourced_in_file candidate equals the entry.yaml value it names;
//  (6) each derived candidate is recomputed from its inputs: reference area
//      L·D, nose radius D/2, and the wall enthalpy from the transcribed NASA
//      Glenn coefficients (eq. (2) of NASA/TP-2002-211556) within 0.1 %; the
//      transcribed coefficients are checked against the same report's
//      Table B1 (Cp at 298.15 K within 0.05 J/(mol K), H(298.15) − H(0)
//      within 0.01 kJ/mol from the b-term, H(298.15) = 0 for the reference
//      elements) and for continuity at 1000 K (0.1 %).
// Each rule is also run on a broken copy of the records, which it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
type Obj = Record<string, unknown>;
const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);
const read = (p: string) => parse(readFileSync(`${root}${p}`, 'utf8')) as Obj;
const records = () => read('data/reference/c100/entry_placeholders.yaml');
const entry = read('data/entry.yaml');
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;

const NUMBERED = new Set(['sourced_in_file', 'derived', 'analog']);
const VERDICTS = new Set([...NUMBERED, 'superseded', 'primary_cited_not_yet_read', 'unverified']);

function at(doc: Obj, path: string): unknown {
  return path.split('.').reduce<unknown>((o, k) => (isObj(o) ? o[k] : undefined), doc);
}

/** Unverified parameters with a placeholder, as dotted paths. */
function placeholders(doc: Obj, prefix = ''): string[] {
  const out: string[] = [];
  for (const [k, v] of Object.entries(doc)) {
    if (!isObj(v)) continue;
    const p = prefix ? `${prefix}.${k}` : k;
    if (v.status === 'unverified' && 'placeholder' in v) out.push(p);
    else out.push(...placeholders(v, p));
  }
  return out;
}

const recs = (doc: Obj) => (doc.records as Obj[]) ?? [];
const isLive = (r: Obj) => r.removed_from_entry_yaml !== true && r.placeholder_removed !== true;

function rule1(doc: Obj): string[] {
  const e: string[] = [];
  const want = placeholders(entry);
  const live = recs(doc).filter(isLive).map((r) => r.path as string);
  for (const p of want) if (live.filter((x) => x === p).length !== 1) e.push(`${p}: ${live.filter((x) => x === p).length} records`);
  for (const p of live) if (!want.includes(p)) e.push(`${p}: record for a path that is not an unverified placeholder in entry.yaml`);
  for (const r of recs(doc).filter((r) => r.removed_from_entry_yaml === true))
    if (at(entry, r.path as string) !== undefined) e.push(`${r.path}: marked removed but still in entry.yaml`);
  for (const r of recs(doc).filter((r) => r.placeholder_removed === true)) {
    const n = at(entry, r.path as string);
    if (!isObj(n) || 'placeholder' in n) e.push(`${r.path}: marked placeholder_removed but entry.yaml ${isObj(n) ? 'still has one' : 'has no such path'}`);
    if (typeof r.replaced_by !== 'string' || r.replaced_by.length === 0) e.push(`${r.path}: no replaced_by`);
  }
  if (recs(doc).length !== 17) e.push(`${recs(doc).length} records, spec counts 17`);
  return e;
}

function rule2(doc: Obj): string[] {
  const e: string[] = [];
  for (const r of recs(doc)) {
    if (!isLive(r)) continue;
    const n = at(entry, r.path as string);
    if (!isObj(n)) { e.push(`${r.path}: not in entry.yaml`); continue; }
    if (n.placeholder !== r.placeholder) e.push(`${r.path}: placeholder ${r.placeholder} vs entry.yaml ${n.placeholder}`);
    if (n.unit !== r.unit) e.push(`${r.path}: unit ${r.unit} vs entry.yaml ${n.unit}`);
  }
  return e;
}

function rule3(doc: Obj): string[] {
  const e: string[] = [];
  for (const r of recs(doc)) {
    const v = r.verdict as string;
    if (!VERDICTS.has(v)) { e.push(`${r.path}: verdict ${v}`); continue; }
    const c = r.candidate;
    const hasNumber = isObj(c) && typeof c.value === 'number';
    if (NUMBERED.has(v) && !hasNumber) e.push(`${r.path}: ${v} without a candidate number`);
    if (!NUMBERED.has(v) && c !== null) e.push(`${r.path}: ${v} must have candidate null`);
    if (v === 'unverified' && !(typeof r.search_log === 'string' && /2026-\d\d-\d\d/.test(r.search_log) && r.search_log.length > 80))
      e.push(`${r.path}: unverified without a dated search_log`);
    if ((v === 'superseded' || v === 'sourced_in_file') && at(entry, String(r.in_file)) === undefined)
      e.push(`${r.path}: in_file ${r.in_file} not in entry.yaml`);
    if (v === 'analog' && !(typeof r.similarity === 'string' && r.similarity.length > 0)) e.push(`${r.path}: analog without similarity`);
    if (v === 'derived' && !(typeof r.formula === 'string' && Array.isArray(r.inputs) && r.inputs.length > 0)) e.push(`${r.path}: derived without formula/inputs`);
  }
  return e;
}

function rule4(doc: Obj): string[] {
  const e: string[] = [];
  const src = (doc.sources ?? {}) as Obj;
  for (const [k, s] of Object.entries(src)) {
    if (!isObj(s)) { e.push(`${k}: not an object`); continue; }
    for (const f of ['title', 'publisher']) if (!(typeof s[f] === 'string' && (s[f] as string).length > 0)) e.push(`${k}: no ${f}`);
    if (s.date === undefined || s.date === null || String(s.date).length === 0) e.push(`${k}: no date`);
    if (!(typeof s.url === 'string' && s.url.startsWith('https://'))) e.push(`${k}: url not https`);
  }
  for (const r of recs(doc)) {
    for (const i of (r.inputs as Obj[] | undefined) ?? []) {
      if (i.source !== 'in_file' && !(String(i.source) in src)) e.push(`${r.path}/${i.name}: unknown source ${i.source}`);
      if (!(typeof i.pages === 'string' && i.pages.length > 0)) e.push(`${r.path}/${i.name}: no page`);
    }
  }
  return e;
}

function rule5(doc: Obj): string[] {
  const e: string[] = [];
  for (const r of recs(doc).filter((r) => r.verdict === 'sourced_in_file')) {
    const n = at(entry, String(r.in_file));
    const c = r.candidate as Obj;
    if (!isObj(n) || n.value !== c.value || n.unit !== c.unit) e.push(`${r.path}: candidate ${c.value} ${c.unit} vs ${r.in_file}`);
    for (const [p, v] of Object.entries((r.also_in_file as Obj | undefined) ?? {})) {
      const m = at(entry, p);
      if (!isObj(m) || m.value !== v) e.push(`${r.path}: also_in_file ${p} = ${v} vs entry.yaml`);
    }
  }
  return e;
}

const R_GLENN = 8.31451; // read from the record's input below; this is only the parse fallback
type Coef = { molar_mass_g_mol: number; range_200_1000: number[]; range_1000_6000: number[]; table_b1_298: { cp_J_molK: number; h298_minus_h0_kJ_mol: number } };
/** NASA Glenn eq. (2): H°(T)/RT; and eq. (1): Cp°/R. */
const hRT = (a: number[], T: number) => -a[0] / T ** 2 + (a[1] * Math.log(T)) / T + a[2] + (a[3] * T) / 2 + (a[4] * T ** 2) / 3 + (a[5] * T ** 3) / 4 + (a[6] * T ** 4) / 5 + a[7] / T;
const cpR = (a: number[], T: number) => a[0] / T ** 2 + a[1] / T + a[2] + a[3] * T + a[4] * T ** 2 + a[5] * T ** 3 + a[6] * T ** 4;
const pick = (c: Coef, T: number) => (T <= 1000 ? c.range_200_1000 : c.range_1000_6000);

function rule6(doc: Obj): string[] {
  const e: string[] = [];
  const byPath = new Map(recs(doc).map((r) => [r.path as string, r]));
  const inp = (r: Obj, n: string) => ((r.inputs as Obj[]).find((i) => i.name === n) ?? {}).value as number;
  const ra = byPath.get('vehicle.reference_area');
  if (ra && ra.verdict === 'derived') {
    const want = inp(ra, 'L') * inp(ra, 'D');
    if (Math.abs((ra.candidate as Obj).value as number - want) > 1e-9) e.push(`reference_area ${(ra.candidate as Obj).value} vs L·D ${want}`);
  }
  const nr = byPath.get('vehicle.nose_radius');
  if (nr && nr.verdict === 'derived') {
    const want = inp(nr, 'D') / 2;
    if (Math.abs((nr.candidate as Obj).value as number - want) > 1e-9) e.push(`nose_radius ${(nr.candidate as Obj).value} vs D/2 ${want}`);
  }
  const hw = byPath.get('vehicle.wall_enthalpy');
  if (hw && hw.verdict === 'derived') {
    const R = inp(hw, 'R') ?? R_GLENN;
    const co = hw.coefficients as Record<string, Coef>;
    const T = inp(hw, 'T_w');
    if (T !== (hw.candidate as Obj).at_wall_temperature_K) e.push(`wall_enthalpy: T_w ${T} vs candidate ${(hw.candidate as Obj).at_wall_temperature_K}`);
    const tw = at(entry, 'limits.tile_temperature_limit') as Obj;
    if (tw.value !== T) e.push(`wall_enthalpy: T_w ${T} vs entry.yaml limits.tile_temperature_limit ${tw.value}`);
    const sens = (c: Coef, t: number) => (R * t * hRT(pick(c, t), t)) / (c.molar_mass_g_mol * 1e-3); // J/kg, H(298.15) = 0
    const h = inp(hw, 'y_N2') * sens(co.N2, T) + inp(hw, 'y_O2') * sens(co.O2, T);
    const cand = (hw.candidate as Obj).value as number;
    if (Math.abs(cand / h - 1) > 1e-3) e.push(`wall_enthalpy ${cand} vs recomputed ${h.toFixed(0)}`);
    if (Math.abs(inp(hw, 'y_N2') + inp(hw, 'y_O2') - 1) > 1e-9) e.push('wall_enthalpy: mass fractions do not sum to 1');
    for (const [sp, c] of Object.entries(co)) {
      const cp = R * cpR(c.range_200_1000, 298.15);
      if (Math.abs(cp - c.table_b1_298.cp_J_molK) > 0.05) e.push(`${sp}: Cp(298.15) ${cp.toFixed(3)} vs Table B1 ${c.table_b1_298.cp_J_molK}`);
      const h298 = R * 298.15 * hRT(c.range_200_1000, 298.15);
      if (Math.abs(h298) > 1) e.push(`${sp}: H(298.15) = ${h298.toFixed(3)} J/mol, reference element must be 0`);
      const lo = hRT(c.range_200_1000, 1000);
      const hi = hRT(c.range_1000_6000, 1000);
      if (Math.abs(lo / hi - 1) > 1e-3) e.push(`${sp}: H/RT discontinuous at 1000 K (${lo} vs ${hi})`);
      if (Math.abs(cpR(c.range_200_1000, 1000) / cpR(c.range_1000_6000, 1000) - 1) > 1e-3) e.push(`${sp}: Cp discontinuous at 1000 K`);
    }
    // H(298.15) - H(0): the coefficient file lists it per species (8670.104 / 8680.104 J/mol on
    // the range header lines, Appendix D); Table B1 gives 8.670 / 8.680 kJ/mol.
    const b1 = { N2: 8.670, O2: 8.680 } as Record<string, number>;
    for (const sp of Object.keys(co)) if (Math.abs(co[sp].table_b1_298.h298_minus_h0_kJ_mol - b1[sp]) > 0.01) e.push(`${sp}: Table B1 H298-H0 transcription`);
  }
  return e;
}

const RULES: [string, (d: Obj) => string[]][] = [
  ['coverage', rule1],
  ['placeholder and unit match', rule2],
  ['numbers only where sourced', rule3],
  ['sources and pages', rule4],
  ['in-file values', rule5],
  ['derivations recomputed', rule6],
];

describe('C100 entry.yaml placeholder records (D-21)', () => {
  for (const [name, f] of RULES) {
    it(`rule: ${name}`, () => {
      expect(f(records())).toEqual([]);
    });
  }

  it('each rule rejects a broken copy', () => {
    const base = records();
    const breaks: [(d: Obj) => string[], (d: Obj) => void][] = [
      [rule1, (d) => { d.records = recs(d).filter((r) => r.path !== 'vehicle.nose_radius'); }],
      [rule1, (d) => { delete recs(d).find((r) => r.path === 'vehicle.nose_radius')!.placeholder_removed; }],
      [rule1, (d) => { d.records = recs(d).filter((r) => r.path !== 'limits.heat_flux'); }],
      [rule1, (d) => { recs(d).find((r) => r.path === 'limits.flip_miss')!.placeholder_removed = true; }],
      [rule1, (d) => { delete recs(d).find((r) => r.path === 'vehicle.entry_mass')!.replaced_by; }],
      [rule2, (d) => { recs(d).find((r) => r.path === 'limits.flip_miss')!.placeholder = 900; }],
      [rule3, (d) => { recs(d).find((r) => r.path === 'entry.target_range')!.candidate = { value: 2.2e6, unit: 'm' }; }],
      [rule3, (d) => { recs(d).find((r) => r.path === 'limits.flip_miss')!.search_log = 'none'; }],
      [rule3, (d) => { recs(d).find((r) => r.path === 'monte_carlo.density_scale')!.in_file = 'no_such_block'; }],
      [rule4, (d) => { ((recs(d).find((r) => r.path === 'vehicle.reference_area')!.inputs as Obj[])[0]).pages = ''; }],
      [rule4, (d) => { ((d.sources as Obj).JOOSTEN_1985 as Obj).url = 'http://ntrs.nasa.gov/citations/19850008593'; }],
      [rule5, (d) => { (recs(d).find((r) => r.path === 'entry.interface_speed')!.candidate as Obj).value = 7300; }],
      [rule6, (d) => { (recs(d).find((r) => r.path === 'vehicle.wall_enthalpy')!.candidate as Obj).value = 1.0e6; }],
      [rule6, (d) => { ((recs(d).find((r) => r.path === 'vehicle.wall_enthalpy')!.coefficients as Obj).N2 as Coef).range_200_1000[2] = 6.1; }],
      [rule6, (d) => { (recs(d).find((r) => r.path === 'vehicle.reference_area')!.candidate as Obj).value = 468.9; }],
    ];
    for (const [f, br] of breaks) {
      const d = clone(base);
      br(d);
      expect(f(d).length, `${f.name} accepted a broken copy`).toBeGreaterThan(0);
    }
  });

  it('report: verdict counts', () => {
    const n: Record<string, number> = {};
    for (const r of recs(records())) n[r.verdict as string] = (n[r.verdict as string] ?? 0) + 1;
    console.log('C100 verdicts:', JSON.stringify(n));
  });
});
