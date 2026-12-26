// D-80 (C125 data): audit of data/reference/raptor_cutaway/sources.yaml, the
// public references for the Raptor 3 quarter cutaway.
// Pass: every document has an https URL, title, publisher, date, location and
// how it was read, and every PDF has its byte count and sha256; every cycle
// statement is either sourced (known document, location, quote) or 【推導】
// with a reason, and "Raptor 3 is full-flow staged combustion" is 【推導】
// because no official text says it; every component the cutaway needs is
// present; each component's existence is sourced or 【推導】 with bases that
// resolve inside the file, and any other-engine reference is 【類比】 with its
// reference system and quote; each component's geometry is either 未公開
// (display "示意，非真實幾何", a search log, no numbers) or a simulator value
// whose path, value and status match data/vehicle.yaml, labelled 【類比】
// when the repo calls it analog; the preburners and turbopumps are 未公開
// (SPEC C125); the exit diameter derived from the throat radius and area
// ratio is recomputed and lies within the tolerance (fixed at 0.05 m before
// the result was seen) of the official outer diameter; the envelope matches
// data/vehicle.yaml; not-found items are 【找不到】 with a search log.
// Each audit has a counterexample that it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const src = parse(readFileSync(root('data/reference/raptor_cutaway/sources.yaml'), 'utf8'));
const vehicle = parse(readFileSync(root('data/vehicle.yaml'), 'utf8'));

const REQUIRED = [
  'main_combustion_chamber', 'main_injector', 'throat', 'nozzle_exit', 'nozzle_contour',
  'cooling_jacket', 'oxidizer_rich_preburner', 'fuel_rich_preburner',
  'oxidizer_turbopump', 'fuel_turbopump', 'hot_gas_ducts',
  'integrated_sensors_controllers', 'ignition_system',
];
// SPEC C125: turbopump and preburner position and shape are schematic.
const MUST_BE_UNDISCLOSED = ['oxidizer_rich_preburner', 'fuel_rich_preburner', 'oxidizer_turbopump', 'fuel_turbopump'];
const DISPLAY = '示意，非真實幾何';
const TOLERANCE_M = 0.05; // fixed before the derived diameter was computed
const DATE = /^\d{4}(-\d\d-\d\d)?$/;

const at = (obj: any, path: string) => path.split('.').reduce((o, k) => (o == null ? undefined : o[k]), obj);

function hasNumber(v: unknown): boolean {
  if (typeof v === 'number') return true;
  if (Array.isArray(v)) return v.some(hasNumber);
  if (v && typeof v === 'object') return Object.values(v).some(hasNumber);
  return false;
}

function auditDocuments(docs: any): string[] {
  const errs: string[] = [];
  if (!docs || Object.keys(docs).length === 0) errs.push('no documents');
  for (const [id, d] of Object.entries<any>(docs ?? {})) {
    if (!/^https:\/\//.test(String(d.url))) errs.push(`${id}: url not https`);
    for (const f of ['title', 'publisher', 'date', 'location', 'read_how']) if (!d[f]) errs.push(`${id}: missing ${f}`);
    if (d.date && !DATE.test(String(d.date))) errs.push(`${id}: bad date`);
    if (d.format === 'pdf') {
      if (!(Number.isInteger(d.bytes) && d.bytes > 0)) errs.push(`${id}: pdf without byte count`);
      if (!/^[0-9a-f]{64}$/.test(String(d.sha256))) errs.push(`${id}: pdf without sha256`);
    }
  }
  return errs;
}

function auditStatement(id: string, e: any, docs: any): string[] {
  const errs: string[] = [];
  if (!e) return [`${id}: missing`];
  if (e.status === 'sourced') {
    if (!docs[e.source]) errs.push(`${id}: unknown source ${e.source}`);
    if (!e.location || !e.quote) errs.push(`${id}: sourced without location or quote`);
  } else if (e.status === 'inferred') {
    if (e.label !== '【推導】') errs.push(`${id}: inferred not marked 【推導】`);
  } else errs.push(`${id}: unknown status ${e.status}`);
  return errs;
}

function auditCycle(s: any): string[] {
  const docs = s.documents ?? {};
  const c = s.cycle ?? {};
  const errs: string[] = [];
  for (const [id, e] of Object.entries<any>(c)) {
    errs.push(...auditStatement(`cycle.${id}`, e, docs));
    if (e?.status === 'inferred' && !e.reason) errs.push(`cycle.${id}: 【推導】 without reason`);
  }
  if (!/full flow staged combustion/i.test(String(c.raptor_is_ffsc?.quote))) errs.push('raptor_is_ffsc: quote does not say full flow staged combustion');
  if (c.raptor3_is_ffsc?.status !== 'inferred') errs.push('raptor3_is_ffsc: must be 【推導】, no official text says it');
  if (!/Two TPAs with Two PBs/.test(String(c.ffsc_topology?.quote))) errs.push('ffsc_topology: quote does not name two TPAs and two PBs');
  return errs;
}

function auditComponents(s: any, v: any): string[] {
  const docs = s.documents ?? {};
  const comps = s.components ?? {};
  const errs: string[] = [];
  for (const k of REQUIRED) if (!comps[k]) errs.push(`missing component ${k}`);
  for (const [id, c] of Object.entries<any>(comps)) {
    if (!c.name) errs.push(`${id}: missing name`);
    const e = c.existence;
    errs.push(...auditStatement(`${id}.existence`, e, docs));
    if (e?.status === 'inferred') {
      const basis = e.basis ?? [];
      if (!Array.isArray(basis) || basis.length === 0) errs.push(`${id}: 【推導】 without basis`);
      for (const b of basis) if (at(s, b) === undefined) errs.push(`${id}: basis ${b} not in the file`);
    }
    if (e?.analog) {
      const a = e.analog;
      if (a.label !== '【類比】' || !a.reference_system) errs.push(`${id}: analog not marked 【類比】 with a reference system`);
      if (!docs[a.source] || !a.location || !a.quote) errs.push(`${id}: analog without source, location or quote`);
    }
    const g = c.geometry ?? {};
    if (g.status === 'undisclosed') {
      if (g.label !== '未公開') errs.push(`${id}: undisclosed geometry not marked 未公開`);
      if (g.display !== DISPLAY) errs.push(`${id}: undisclosed geometry without the schematic display text`);
      if (!Array.isArray(g.search_log) || g.search_log.length === 0) errs.push(`${id}: undisclosed geometry without search log`);
      if (hasNumber(g) || g.unit !== undefined) errs.push(`${id}: undisclosed geometry carries a number`);
    } else if (g.status === 'simulator_value') {
      const r = at(v, String(g.repo_path));
      if (!r) errs.push(`${id}: repo path ${g.repo_path} not in data/vehicle.yaml`);
      else {
        if (r.value !== g.value) errs.push(`${id}: value ${g.value} differs from repo ${r.value}`);
        if (r.unit !== g.unit) errs.push(`${id}: unit ${g.unit} differs from repo ${r.unit}`);
        if (r.status !== g.repo_status) errs.push(`${id}: repo status ${g.repo_status} differs from repo ${r.status}`);
        if (r.status === 'analog' && (g.label !== '【類比】' || !g.reference_system)) errs.push(`${id}: analog repo value not marked 【類比】 with a reference system`);
      }
    } else errs.push(`${id}: unknown geometry status ${g.status}`);
  }
  for (const k of MUST_BE_UNDISCLOSED) if (comps[k] && comps[k].geometry?.status !== 'undisclosed') errs.push(`${k}: must be 未公開 (SPEC C125)`);
  return errs;
}

function auditExitDiameter(s: any, v: any): string[] {
  const errs: string[] = [];
  const comps = s.components ?? {};
  const chk = comps.nozzle_exit?.exit_diameter_check;
  if (!chk) return ['no exit diameter check'];
  if (chk.label !== '【推導】') errs.push('exit diameter check not marked 【推導】');
  if (chk.tolerance_m !== TOLERANCE_M || !chk.tolerance_reason) errs.push('tolerance is not the 0.05 m fixed beforehand');
  const rt = Number(comps.throat?.geometry?.value);
  const eps = Number(comps.nozzle_exit?.geometry?.value);
  const de = 2 * rt * Math.sqrt(eps);
  if (!(Math.abs(de - Number(chk.value)) < 1e-6)) errs.push(`stored diameter ${chk.value} differs from recomputed ${de}`);
  const ref = at(v, String(chk.compare_with))?.value;
  if (typeof ref !== 'number') errs.push(`compare_with ${chk.compare_with} not in data/vehicle.yaml`);
  else if (!(Math.abs(de - ref) <= TOLERANCE_M)) errs.push(`derived diameter ${de} not within ${TOLERANCE_M} m of ${ref}`);
  return errs;
}

function auditEnvelope(s: any, v: any): string[] {
  const errs: string[] = [];
  for (const k of ['diameter', 'height']) {
    const e = s.envelope?.[k];
    const r = e && at(v, String(e.repo_path));
    if (!r) { errs.push(`envelope.${k}: missing or bad repo path`); continue; }
    if (r.value !== e.value || r.unit !== e.unit || r.status !== e.repo_status) errs.push(`envelope.${k}: differs from data/vehicle.yaml`);
  }
  return errs;
}

function auditNotFound(s: any): string[] {
  const errs: string[] = [];
  for (const [id, n] of Object.entries<any>(s.not_found ?? {})) {
    if (n.status !== 'unverified' || n.label !== '【找不到】') errs.push(`${id}: not marked unverified 【找不到】`);
    if (!Array.isArray(n.search_log) || n.search_log.length === 0) errs.push(`${id}: no search log`);
    if (hasNumber(n)) errs.push(`${id}: not-found item carries a number`);
  }
  return errs;
}

describe('D-80 Raptor 3 cutaway references', () => {
  it('has a read date', () => expect(String(src.read_date)).toMatch(/^\d{4}-\d\d-\d\d$/));
  it('documents are complete', () => expect(auditDocuments(src.documents)).toEqual([]));
  it('cycle statements are sourced or 【推導】', () => expect(auditCycle(src)).toEqual([]));
  it('components are complete and labelled', () => expect(auditComponents(src, vehicle)).toEqual([]));
  it('derived exit diameter matches the official outer diameter', () => expect(auditExitDiameter(src, vehicle)).toEqual([]));
  it('envelope matches data/vehicle.yaml', () => expect(auditEnvelope(src, vehicle)).toEqual([]));
  it('not-found items are 【找不到】', () => expect(auditNotFound(src)).toEqual([]));
});

describe('D-80 audits reject counterexamples', () => {
  const cases: [string, (s: any) => void, (s: any) => string[]][] = [
    ['http url', (s) => { s.documents.spacex_v3_intro.url = 'http://example.invalid'; }, (s) => auditDocuments(s.documents)],
    ['document without location', (s) => { delete s.documents.nasa_klem_2017.location; }, (s) => auditDocuments(s.documents)],
    ['pdf without sha256', (s) => { delete s.documents.nasa_ballard_2014.sha256; }, (s) => auditDocuments(s.documents)],
    ['pdf without bytes', (s) => { s.documents.nasa_cook_iac2004.bytes = 0; }, (s) => auditDocuments(s.documents)],
    ['Raptor 3 FFSC called sourced', (s) => { s.cycle.raptor3_is_ffsc.status = 'sourced'; s.cycle.raptor3_is_ffsc.source = 'spacex_v3_intro'; s.cycle.raptor3_is_ffsc.location = 'x'; s.cycle.raptor3_is_ffsc.quote = 'x'; }, auditCycle],
    ['inferred cycle without reason', (s) => { delete s.cycle.raptor3_is_ffsc.reason; }, auditCycle],
    ['sourced cycle without quote', (s) => { delete s.cycle.staged_combustion_flow.quote; }, auditCycle],
    ['FFSC quote changed', (s) => { s.cycle.raptor_is_ffsc.quote = 'SpaceX – Raptor Development'; }, auditCycle],
    ['required component dropped', (s) => { delete s.components.fuel_turbopump; }, (s) => auditComponents(s, vehicle)],
    ['inferred existence without label', (s) => { delete s.components.main_injector.existence.label; }, (s) => auditComponents(s, vehicle)],
    ['basis not in file', (s) => { s.components.hot_gas_ducts.existence.basis = ['cycle.no_such_entry']; }, (s) => auditComponents(s, vehicle)],
    ['analog not marked', (s) => { s.components.main_injector.existence.analog.label = ''; }, (s) => auditComponents(s, vehicle)],
    ['sourced existence without quote', (s) => { delete s.components.ignition_system.existence.quote; }, (s) => auditComponents(s, vehicle)],
    ['undisclosed geometry with a size', (s) => { s.components.main_combustion_chamber.geometry.volume_m3 = 0.1; }, (s) => auditComponents(s, vehicle)],
    ['undisclosed geometry without display', (s) => { delete s.components.nozzle_contour.geometry.display; }, (s) => auditComponents(s, vehicle)],
    ['undisclosed geometry without search log', (s) => { s.components.cooling_jacket.geometry.search_log = []; }, (s) => auditComponents(s, vehicle)],
    ['simulator value changed', (s) => { s.components.throat.geometry.value = 0.12; }, (s) => auditComponents(s, vehicle)],
    ['simulator path wrong', (s) => { s.components.throat.geometry.repo_path = 'raptor.raptor3.l1.no_such'; }, (s) => auditComponents(s, vehicle)],
    ['analog value not labelled 【類比】', (s) => { s.components.nozzle_exit.geometry.label = '【推導】'; }, (s) => auditComponents(s, vehicle)],
    ['repo status misreported', (s) => { s.components.nozzle_exit.geometry.repo_status = 'sourced'; }, (s) => auditComponents(s, vehicle)],
    ['turbopump given a simulator value', (s) => { s.components.oxidizer_turbopump.geometry = { status: 'simulator_value', repo_path: 'raptor.raptor3.diameter', value: 1.3, unit: 'm', repo_status: 'sourced' }; }, (s) => auditComponents(s, vehicle)],
    ['stored diameter wrong', (s) => { s.components.nozzle_exit.exit_diameter_check.value = 1.31; }, (s) => auditExitDiameter(s, vehicle)],
    ['tolerance widened', (s) => { s.components.nozzle_exit.exit_diameter_check.tolerance_m = 0.2; }, (s) => auditExitDiameter(s, vehicle)],
    ['derived diameter outside tolerance', (s) => { s.components.throat.geometry.value = 0.2; s.components.nozzle_exit.exit_diameter_check.value = 2 * 0.2 * Math.sqrt(34.34); }, (s) => auditExitDiameter(s, vehicle)],
    ['envelope changed', (s) => { s.envelope.height.value = 3.1; }, (s) => auditEnvelope(s, vehicle)],
    ['not-found without label', (s) => { delete s.not_found.official_cutaway_image.label; }, auditNotFound],
    ['not-found without search log', (s) => { s.not_found.official_cutaway_image.search_log = []; }, auditNotFound],
  ];
  for (const [name, mutate, audit] of cases) {
    it(`rejects: ${name}`, () => {
      const s = structuredClone(src);
      mutate(s);
      expect(audit(s).length).toBeGreaterThan(0);
    });
  }
});
