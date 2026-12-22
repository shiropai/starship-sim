// C77 data (Duet D-41): audit of data/reference/tower/arm_parameter_sources.yaml, the
// non-video source check of the unverified parameters in data/tower.yaml. tower.yaml
// itself is not changed by D-41 (video measurement stays with C77).
// Rules (fixed before the records were written):
//  (1) one record for every parameter that data/tower.yaml marks unverified, and no
//      other record; there are 13; each unit equals tower.yaml's;
//  (2) a number appears only with verdict sourced or unofficial (candidate.value plus
//      candidate.source and candidate.locator); other verdicts have candidate null;
//      nothing else in a record is a bare number;
//  (3) every record has a search_log dated 2026-12-13 of real length; a log that says
//      "same documents as <path>" points to an existing record;
//  (4) every source has title, publisher, date, an https url and a read status; a
//      primary document read in this session carries its SHA-256 (64 hex digits)
//      unless it is a single web page; every source key a search_log names exists;
//  (5) the base log (the record the others refer to) names every FAA document in the
//      source table, so "same documents" really covers all of them;
//  (6) an unofficial candidate is marked 【非正規】.
// Each rule is also run on a broken copy of the records, which it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
type Obj = Record<string, unknown>;
const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);
const read = (p: string) => parse(readFileSync(`${root}${p}`, 'utf8')) as Obj;
const records = () => read('data/reference/tower/arm_parameter_sources.yaml');
const tower = read('data/tower.yaml');
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;

const NUMBERED = new Set(['sourced', 'unofficial']);
const VERDICTS = new Set([...NUMBERED, 'primary_cited_not_yet_read', 'unverified']);
const recs = (doc: Obj) => (doc.records as Obj[]) ?? [];
const srcs = (doc: Obj) => (doc.sources ?? {}) as Obj;
const at = (doc: Obj, path: string): unknown =>
  path.split('.').reduce<unknown>((o, k) => (isObj(o) ? o[k] : undefined), doc);

/** Parameters marked unverified in tower.yaml, as dotted paths. */
function unverified(doc: Obj, prefix = ''): string[] {
  const out: string[] = [];
  for (const [k, v] of Object.entries(doc)) {
    if (!isObj(v)) continue;
    const p = prefix ? `${prefix}.${k}` : k;
    if (v.status === 'unverified') out.push(p);
    else out.push(...unverified(v, p));
  }
  return out;
}

function rule1(doc: Obj): string[] {
  const e: string[] = [];
  const want = unverified(tower);
  const have = recs(doc).map((r) => r.path as string);
  for (const p of want) if (have.filter((x) => x === p).length !== 1) e.push(`${p}: ${have.filter((x) => x === p).length} records`);
  for (const p of have) if (!want.includes(p)) e.push(`${p}: not an unverified tower.yaml parameter`);
  if (want.length !== 13) e.push(`tower.yaml has ${want.length} unverified parameters, the dispatch counts 13`);
  for (const r of recs(doc)) {
    const n = at(tower, r.path as string);
    if (isObj(n) && n.unit !== r.unit) e.push(`${r.path}: unit ${r.unit} vs tower.yaml ${n.unit}`);
  }
  return e;
}

function bareNumbers(x: unknown, where: string, inSourced: boolean, out: string[]) {
  if (typeof x === 'number') { if (!inSourced) out.push(where); return; }
  if (Array.isArray(x)) { x.forEach((v, i) => bareNumbers(v, `${where}[${i}]`, inSourced, out)); return; }
  if (isObj(x)) for (const [k, v] of Object.entries(x)) bareNumbers(v, `${where}.${k}`, typeof x.source === 'string', out);
}

function rule2(doc: Obj): string[] {
  const e: string[] = [];
  for (const r of recs(doc)) {
    const v = r.verdict as string;
    if (!VERDICTS.has(v)) { e.push(`${r.path}: verdict ${v}`); continue; }
    const c = r.candidate;
    if (NUMBERED.has(v)) {
      if (!(isObj(c) && typeof c.value === 'number' && typeof c.source === 'string' && typeof c.locator === 'string' && c.locator.length > 0))
        e.push(`${r.path}: ${v} needs candidate value, source and locator`);
    } else if (c !== null) e.push(`${r.path}: ${v} must have candidate null`);
    const bare: string[] = [];
    for (const [k, val] of Object.entries(r)) if (k !== 'candidate') bareNumbers(val, `${r.path}.${k}`, false, bare);
    e.push(...bare.map((w) => `${w}: number without a source`));
  }
  return e;
}

function rule3(doc: Obj): string[] {
  const e: string[] = [];
  const paths = new Set(recs(doc).map((r) => r.path as string));
  for (const r of recs(doc)) {
    const log = r.search_log;
    if (!(typeof log === 'string' && log.includes('2026-12-13') && log.length > 100)) { e.push(`${r.path}: no search_log dated 2026-12-13`); continue; }
    for (const m of log.matchAll(/same documents as ([a-z_]+\.[a-z_]+)/g)) if (!paths.has(m[1])) e.push(`${r.path}: refers to missing record ${m[1]}`);
  }
  return e;
}

const KEY = /\b[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+\b/g;

function rule4(doc: Obj): string[] {
  const e: string[] = [];
  for (const [k, s] of Object.entries(srcs(doc))) {
    if (!isObj(s)) { e.push(`${k}: not an object`); continue; }
    for (const f of ['title', 'publisher', 'kind']) if (!(typeof s[f] === 'string' && (s[f] as string).length > 0)) e.push(`${k}: no ${f}`);
    if (s.date === undefined || s.date === null || String(s.date).length === 0) e.push(`${k}: no date`);
    if (!(typeof s.url === 'string' && s.url.startsWith('https://'))) e.push(`${k}: url not https`);
    const readDate = typeof s.read === 'string' && /^\d{4}-\d\d-\d\d/.test(s.read);
    if (!(readDate || (typeof s.read === 'string' && s.read.startsWith('not read')))) e.push(`${k}: no read date or reason`);
    if (readDate && s.kind === 'primary' && String(s.url).toLowerCase().endsWith('.pdf') && !/SHA-256 [0-9a-f]{64}\b/.test(String(s.title)))
      e.push(`${k}: PDF read without its SHA-256`);
  }
  for (const r of recs(doc)) {
    for (const m of String(r.search_log ?? '').matchAll(KEY)) if (!(m[0] in srcs(doc))) e.push(`${r.path}: search_log names unknown source ${m[0]}`);
  }
  return e;
}

function rule5(doc: Obj): string[] {
  const e: string[] = [];
  const bases = new Set<string>();
  for (const r of recs(doc)) for (const m of String(r.search_log ?? '').matchAll(/same documents as ([a-z_]+\.[a-z_]+)/g)) bases.add(m[1]);
  const faa = Object.keys(srcs(doc)).filter((k) => k.startsWith('FAA_'));
  if (faa.length === 0) e.push('no FAA document in the source table');
  for (const b of bases) {
    const log = String(recs(doc).find((r) => r.path === b)?.search_log ?? '');
    for (const k of faa) if (!new RegExp(`\\b${k}\\b`).test(log)) e.push(`${b}: base log does not name ${k}`);
  }
  return e;
}

function rule6(doc: Obj): string[] {
  return recs(doc)
    .filter((r) => r.verdict === 'unofficial' && !(typeof r.note === 'string' && r.note.includes('【非正規】')))
    .map((r) => `${r.path}: unofficial without 【非正規】`);
}

const RULES: [string, (d: Obj) => string[], (d: Obj) => void][] = [
  ['(1) one record per unverified tower.yaml parameter, units match', rule1, (d) => { recs(d).pop(); }],
  ['(2) numbers only with a sourced or unofficial verdict, nothing bare', rule2, (d) => { recs(d)[0].candidate = { value: 60, unit: 'deg' }; }],
  ['(3) dated search_log; "same documents" points to a record', rule3, (d) => { recs(d)[1].search_log = String(recs(d)[1].search_log).replace('arms.open_angle', 'arms.open_angles'); }],
  ['(4) source fields complete; PDFs read carry SHA-256; named sources exist', rule4, (d) => { (srcs(d).FAA_KSC_EIS as Obj).title = 'FAA, LC-39A Final EIS, Volume I'; }],
  ['(5) the base log names every FAA document', rule5, (d) => { recs(d)[0].search_log = String(recs(d)[0].search_log).replace('FAA_EA2026_TRAJ', 'the 2026 EA'); }],
  ['(6) unofficial candidates are marked', rule6, (d) => { Object.assign(recs(d)[0], { verdict: 'unofficial', note: 'from a forum post' }); }],
];

describe('C77 / D-41 tower parameter source records', () => {
  for (const [name, rule] of RULES) it(name, () => expect(rule(records())).toEqual([]));
});

describe('C77 / D-41 counterexamples: each rule rejects a broken copy', () => {
  for (const [name, rule, breakIt] of RULES)
    it(name, () => {
      const d = clone(records());
      breakIt(d);
      expect(rule(d).length).toBeGreaterThan(0);
    });
  it('(1) a unit that differs from tower.yaml is rejected', () => {
    const d = clone(records());
    recs(d)[2].unit = 'ms';
    expect(rule1(d).length).toBeGreaterThan(0);
  });
  it('(4) a search_log naming a source missing from the table is rejected', () => {
    const d = clone(records());
    recs(d)[0].search_log = `${recs(d)[0].search_log} Also FAA_PEA2019.`;
    expect(rule4(d).length).toBeGreaterThan(0);
  });
});
