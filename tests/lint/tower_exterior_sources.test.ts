// D-78 (C123, C124 data): audit of data/reference/tower_exterior/sources.yaml,
// the exterior dimensions of the Starbase Pad 1 and Pad 2 towers, launch
// mounts, quick-disconnect arm, catch arms and carriage.
// Pass: every document has an https URL, title, publisher, date, location and
// how it was read (PDFs also bytes and sha256); every sourced number names a
// read document, a location and a quote that contains the number; every item
// the dispatch asks for is either sourced or unverified with a search log and
// an estimation method, and unverified items carry no number; the OE/AAA
// heights add up (469 + 10 = 479 AGL, 479 + 9 = 488 AMSL); the derived height
// spread and the ft-to-m factor are recomputed; the Pad 2 naming is marked as
// an inference; the KSC tower is marked as an analogy.
// Each audit has a counterexample that it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const src = parse(readFileSync(root('data/reference/tower_exterior/sources.yaml'), 'utf8'));

// Every dimension the dispatch row names, by path.
const REQUIRED = [
  'pads.pad1.tower.height_ft',
  'pads.pad1.tower.truss_cross_section',
  'pads.pad1.launch_mount.height_ft',
  'pads.pad2.tower.proposal_height_ft',
  'pads.pad2.tower.as_built_height',
  'pads.pad2.launch_mount.height_ft',
  'mechanisms.quick_disconnect_arm',
  'mechanisms.catch_arms',
  'mechanisms.carriage',
];
const get = (o: any, path: string) => path.split('.').reduce((a, k) => a?.[k], o);

function auditDocuments(docs: any): string[] {
  const errs: string[] = [];
  if (!docs || Object.keys(docs).length === 0) errs.push('no documents');
  for (const [id, d] of Object.entries<any>(docs ?? {})) {
    if (!/^https:\/\//.test(String(d.url))) errs.push(`${id}: url not https`);
    for (const f of ['title', 'publisher', 'date', 'location', 'read_how']) if (!d[f]) errs.push(`${id}: missing ${f}`);
    if (d.format === 'pdf') {
      if (!/^[0-9a-f]{64}$/.test(String(d.sha256))) errs.push(`${id}: pdf without sha256`);
      if (!(Number(d.bytes) > 0)) errs.push(`${id}: pdf without bytes`);
    }
  }
  return errs;
}

// Walk every object; check sourced and unverified items wherever they are.
function walk(o: any, path: string, visit: (x: any, p: string) => void) {
  if (!o || typeof o !== 'object') return;
  visit(o, path);
  for (const [k, v] of Object.entries<any>(o)) walk(v, path ? `${path}.${k}` : k, visit);
}

function auditItems(s: any): string[] {
  const errs: string[] = [];
  const docs = s.documents ?? {};
  walk({ pads: s.pads, mechanisms: s.mechanisms }, '', (x, p) => {
    if (x.status === 'sourced') {
      if (!docs[x.source]) errs.push(`${p}: unknown source ${x.source}`);
      if (!x.quote || !x.location) errs.push(`${p}: missing quote or location`);
      if ('value' in x) {
        if (typeof x.value !== 'number') errs.push(`${p}: value not a number`);
        else if (!String(x.quote).includes(String(x.value))) errs.push(`${p}: ${x.value} not in quote`);
      }
    } else if (x.status === 'unverified') {
      if (x.label !== '【找不到】') errs.push(`${p}: missing 【找不到】`);
      if (!Array.isArray(x.search_log) || x.search_log.length === 0) errs.push(`${p}: no search_log`);
      for (const [k, v] of Object.entries<any>(x)) if (typeof v === 'number') errs.push(`${p}: unverified item carries number ${k}`);
    } else if (x.status !== undefined) errs.push(`${p}: unknown status ${x.status}`);
  });
  for (const r of REQUIRED) {
    const x = get(s, r);
    if (!x) { errs.push(`${r}: missing`); continue; }
    if (x.status === 'unverified' && !x.estimation_method && !/as_built/.test(r)) errs.push(`${r}: unverified without estimation_method`);
    if (x.status !== 'sourced' && x.status !== 'unverified') errs.push(`${r}: neither sourced nor unverified`);
  }
  return errs;
}

function auditArithmetic(s: any): string[] {
  const errs: string[] = [];
  const t = s.pads?.pad1?.tower ?? {};
  const agl = t.height_ft?.value + t.lightning_rod_ft?.value;
  if (agl !== t.structure_height_agl_ft?.value) errs.push(`pad1: ${t.height_ft?.value} + ${t.lightning_rod_ft?.value} is not AGL ${t.structure_height_agl_ft?.value}`);
  if (t.structure_height_agl_ft?.value + t.site_elevation_ft?.value !== t.overall_height_amsl_ft?.value) errs.push('pad1: AGL + site elevation is not AMSL');
  const f = Number(s.ft_to_m?.value);
  if (s.ft_to_m?.label !== '【推導】') errs.push('ft_to_m: missing 【推導】');
  const m = /(\d+) feet \((\d+) meters\)/.exec(String(s.ft_to_m?.check_quote));
  if (!m || Math.round(Number(m[1]) * f) !== Number(m[2])) errs.push('ft_to_m: check quote disagrees with factor');
  const sp = t.height_spread_m;
  if (sp?.label !== '【推導】') errs.push('pad1: height spread lacks 【推導】');
  const spread = (t.proposal_height_ft?.value - t.height_ft?.value) * f;
  if (!(Math.abs(spread - sp?.value) < 1e-9)) errs.push(`pad1: height spread ${sp?.value} is not ${spread}`);
  return errs;
}

function auditLabels(s: any): string[] {
  const errs: string[] = [];
  const p2 = s.pads?.pad2 ?? {};
  if (!/【推導】/.test(String(p2.naming_note))) errs.push('pad2: naming not marked 【推導】');
  if (!s.documents?.[p2.first_flight_quote?.source] || !/Pad 2/.test(String(p2.first_flight_quote?.quote))) errs.push('pad2: no quote naming Pad 2');
  for (const [id, a] of Object.entries<any>(s.analogs ?? {})) {
    if (a.label !== '【類比】') errs.push(`${id}: missing 【類比】`);
    if (!s.documents?.[a.source] || !a.location) errs.push(`${id}: unknown source or no location`);
    if (!String(a.quote).includes(`${a.height_ft} feet (${a.height_m} meters)`)) errs.push(`${id}: heights not in quote`);
    if (Math.round(a.height_ft * Number(s.ft_to_m?.value)) !== a.height_m) errs.push(`${id}: ft/m disagree`);
  }
  if (!/^\d{4}-\d\d-\d\d$/.test(String(s.read_date))) errs.push('bad read_date');
  return errs;
}

describe('D-78 tower exterior sources: audits pass on the data', () => {
  it('documents', () => expect(auditDocuments(src.documents)).toEqual([]));
  it('items sourced or unverified', () => expect(auditItems(src)).toEqual([]));
  it('arithmetic', () => expect(auditArithmetic(src)).toEqual([]));
  it('labels', () => expect(auditLabels(src)).toEqual([]));
});

type Case = [string, (s: any) => void, (s: any) => string[]];
const cases: Case[] = [
  ['pdf without sha256', (s) => delete s.documents.faa_pea_2022.sha256, (s) => auditDocuments(s.documents)],
  ['page without read_how', (s) => delete s.documents.faa_oeaaa_2021_asw_4185.read_how, (s) => auditDocuments(s.documents)],
  ['http url', (s) => (s.documents.faa_ea_2025.url = 'http://www.faa.gov/media/94346'), (s) => auditDocuments(s.documents)],
  ['number not in quote', (s) => (s.pads.pad2.launch_mount.height_ft.value = 56), auditItems],
  ['unknown source', (s) => (s.pads.pad1.tower.height_ft.source = 'wikipedia'), auditItems],
  ['sourced without location', (s) => delete s.pads.pad2.tower.proposal_height_ft.location, auditItems],
  ['unverified with a number', (s) => (s.mechanisms.catch_arms.length_m = 30), auditItems],
  ['unverified without search log', (s) => (s.mechanisms.carriage.search_log = []), auditItems],
  ['unverified without estimation method', (s) => delete s.mechanisms.quick_disconnect_arm.estimation_method, auditItems],
  ['required item dropped', (s) => delete s.pads.pad1.launch_mount, auditItems],
  ['unknown status', (s) => (s.pads.pad1.tower.truss_cross_section.status = 'estimated'), auditItems],
  ['AGL does not add up', (s) => (s.pads.pad1.tower.height_ft.value = 470), auditArithmetic],
  ['AMSL does not add up', (s) => (s.pads.pad1.tower.site_elevation_ft.value = 10), auditArithmetic],
  ['height spread wrong', (s) => (s.pads.pad1.tower.height_spread_m.value = 3.35), auditArithmetic],
  ['factor wrong', (s) => (s.ft_to_m.value = 0.32), auditArithmetic],
  ['Pad 2 naming unmarked', (s) => (s.pads.pad2.naming_note = 'Pad B is Pad 2'), auditLabels],
  ['analog unmarked', (s) => delete s.analogs.ksc_lc39a_catch_tower.label, auditLabels],
  ['analog metres wrong', (s) => (s.analogs.ksc_lc39a_catch_tower.height_m = 150), auditLabels],
];

describe('D-78 tower exterior sources: counterexamples are rejected', () => {
  for (const [name, mutate, audit] of cases) {
    it(name, () => {
      const s = structuredClone(src);
      mutate(s);
      expect(audit(s).length).toBeGreaterThan(0);
    });
  }
});
