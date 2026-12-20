// D-92 (C123, C124 data): audit of data/reference/pad2_arms/search_log.yaml,
// the search for the length of the Starbase Pad 2 catch arms.
// Pass (supervisor review of G-11, round 1): the item is either sourced from a
// document of its own or [找不到] with a search log and an estimation method;
// it never carries the Pad 1 value (36.8 m, data/models/dimensions.yaml
// tower.arm_reach_projected) or a number derived from it.
//  (1) [找不到] carries no number: value null, status unverified, label
//      【找不到】, a search date, searches listed, an estimation method with a
//      scale basis and an uncertainty, and the reason it was not done;
//  (2) every document has an https URL, title, publisher, date, read date,
//      how it was read and a finding; a primary PDF also bytes and sha256;
//  (3) no Pad 1 number: the file contains neither the Pad 1 reach nor any
//      length it would give with the relative statement (Pad 1 minus 10 m),
//      read from dimensions.yaml rather than typed here, and a relative-only
//      statement is marked relative_only;
//  (4) a sourced length, if one is ever entered, must name one of the listed
//      documents and have a status other than unverified.
// Each rule has a counterexample that it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const TEXT = readFileSync(root('data/reference/pad2_arms/search_log.yaml'), 'utf8');
type Obj = Record<string, any>;
const log = (): Obj => parse(TEXT);
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;

function pad1Reach(): number {
  const d = parse(readFileSync(root('data/models/dimensions.yaml'), 'utf8')) as Obj;
  const v = d.dimensions?.['tower.arm_reach_projected']?.value ?? findReach(d);
  return Number(v);
}
function findReach(o: any): unknown {
  if (o && typeof o === 'object') {
    if ('tower.arm_reach_projected' in o) return o['tower.arm_reach_projected'].value;
    for (const v of Object.values(o)) {
      const r = findReach(v);
      if (r !== undefined) return r;
    }
  }
  return undefined;
}

function notFoundProblems(l: Obj): string[] {
  const bad: string[] = [];
  if (l.status === 'unverified') {
    if (l.value !== null) bad.push('unverified item has a number');
    if (l.label !== '【找不到】') bad.push('no 【找不到】 label');
    if (!/^\d{4}-\d{2}-\d{2}$/.test(String(l.searched))) bad.push('no search date');
    if (!Array.isArray(l.searches) || l.searches.length === 0) bad.push('no searches listed');
    const e = l.estimation_method ?? {};
    if (typeof e.how !== 'string' || !/scale/i.test(e.how) || !/uncertainty/i.test(e.how)) bad.push('estimation method lacks a scale basis or an uncertainty');
    if (e.status !== 'done' && typeof e.why_not_here !== 'string') bad.push('estimation not done and no reason given');
  }
  return bad;
}

function documentProblems(docs: Obj): string[] {
  const bad: string[] = [];
  if (!docs || Object.keys(docs).length === 0) return ['no documents'];
  for (const [id, d] of Object.entries<Obj>(docs)) {
    if (!/^https:\/\//.test(String(d.url))) bad.push(`${id}: url not https`);
    for (const f of ['title', 'publisher', 'date', 'read', 'read_how', 'finding']) if (!d[f]) bad.push(`${id}: missing ${f}`);
    if (d.kind === 'primary' && /faa\.gov\/media/.test(String(d.url))) {
      if (!(Number.isInteger(d.bytes) && d.bytes > 0)) bad.push(`${id}: no size`);
      if (!/^[0-9a-f]{64}$/.test(String(d.sha256))) bad.push(`${id}: no sha256`);
    }
  }
  return bad;
}

/** Numbers in the text that equal the Pad 1 reach or Pad 1 minus 10 m (within 0.05). */
function pad1Problems(text: string, l: Obj, reach: number): string[] {
  const bad: string[] = [];
  const forbidden = [reach, reach - 10];
  const nums = (text.match(/\d+(?:\.\d+)?/g) ?? []).map(Number);
  for (const f of forbidden) if (nums.some((n) => Math.abs(n - f) < 0.05)) bad.push(`contains ${f.toFixed(1)} (Pad 1 or derived from it)`);
  for (const [id, d] of Object.entries<Obj>(l.documents ?? {})) {
    if (/shorter than Pad 1|than Pad 1's/i.test(String(d.finding)) && d.relative_only !== true) bad.push(`${id}: relative statement not marked relative_only`);
  }
  return bad;
}

function sourcedProblems(l: Obj): string[] {
  if (l.status === 'unverified') return [];
  const bad: string[] = [];
  if (!(typeof l.value === 'number' && l.value > 0)) bad.push('sourced item without a positive number');
  if (!l.source || !(l.source in (l.documents ?? {}))) bad.push('sourced item does not name a listed document');
  return bad;
}

describe('D-92 Pad 2 catch-arm length', () => {
  it('[找不到] carries no number and has a search log and an estimation method', () => {
    expect(notFoundProblems(log())).toEqual([]);
    const b = log();
    b.value = 30;
    delete b.estimation_method.why_not_here;
    b.searches = [];
    expect(notFoundProblems(b)).toEqual(['unverified item has a number', 'no searches listed', 'estimation not done and no reason given']);
  });

  it('every document is complete; FAA PDFs carry size and checksum', () => {
    const l = log();
    expect(documentProblems(l.documents)).toEqual([]);
    const b = clone(l);
    delete b.documents.faa_tiered_ea_2025.sha256;
    b.documents.nsf_pad2_2025.url = 'http://example.org';
    expect(documentProblems(b.documents)).toEqual(['faa_tiered_ea_2025: no sha256', 'nsf_pad2_2025: url not https']);
  });

  it('holds no Pad 1 number nor one derived from it', () => {
    const reach = pad1Reach();
    expect(Number.isFinite(reach) && reach > 10).toBe(true);
    expect(pad1Problems(TEXT, log(), reach)).toEqual([]);
    const b = log();
    delete b.documents.nsf_pad2_2025.relative_only;
    const bad = pad1Problems(`${TEXT}\nvalue_guess: ${(reach - 10).toFixed(1)}\n`, b, reach);
    expect(bad).toEqual([`contains ${(reach - 10).toFixed(1)} (Pad 1 or derived from it)`, 'nsf_pad2_2025: relative statement not marked relative_only']);
  });

  it('a sourced length would have to name a listed document', () => {
    expect(sourcedProblems(log())).toEqual([]);
    const b = log();
    b.status = 'sourced';
    b.value = 30;
    b.source = 'somewhere';
    expect(sourcedProblems(b)).toEqual(['sourced item does not name a listed document']);
  });
});
