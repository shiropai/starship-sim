// C97 supplement (Duet D-40): audit of data/reference/mass_properties/mass_properties.yaml,
// the verification records for the four vehicle.yaml parameters (Raptor excluded)
// that are still unverified. vehicle.yaml itself is not changed by D-40.
// Rules (fixed before the records were written):
//  (1) exactly one record for each of the four paths, and no other record; each path
//      exists in data/vehicle.yaml with status unverified, and the unit matches;
//  (2) a number appears only with verdict sourced or unofficial (candidate.value plus
//      candidate.source and candidate.locator); unverified and
//      primary_cited_not_yet_read records have candidate null; nothing else in a
//      record is a bare number (every numeric leaf sits in an object that names a
//      source);
//  (3) every record has a search_log dated 2026-12-13 (the D-40 check) of real
//      length; primary_cited_not_yet_read names its primary, and that source is
//      marked as not read;
//  (4) every source has title, publisher, date, an https url and a read status;
//      every source a record cites exists;
//  (5) any quote taken from a secondary or informal source carries 【非正規】 and a
//      locator, and an unofficial candidate carries 【非正規】 too;
//  (6) the post time derived from the X post id (Snowflake: ms = (id >> 22) +
//      1288834974657) is recomputed and must equal the recorded time.
// Each rule is also run on a broken copy of the records, which it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
type Obj = Record<string, unknown>;
const isObj = (x: unknown): x is Obj => typeof x === 'object' && x !== null && !Array.isArray(x);
const read = (p: string) => parse(readFileSync(`${root}${p}`, 'utf8')) as Obj;
const records = () => read('data/reference/mass_properties/mass_properties.yaml');
const vehicle = read('data/vehicle.yaml');
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;

const PATHS = ['super_heavy.propellant_mass_block2', 'ship.height_v4', 'ship.dry_mass_block2', 'ship.dry_mass_block3'];
const NUMBERED = new Set(['sourced', 'unofficial']);
const VERDICTS = new Set([...NUMBERED, 'primary_cited_not_yet_read', 'unverified']);
const OFFICIAL_KINDS = new Set(['primary']);
const MARK = '【非正規】';

const at = (doc: Obj, path: string): unknown =>
  path.split('.').reduce<unknown>((o, k) => (isObj(o) ? o[k] : undefined), doc);
const recs = (doc: Obj) => (doc.records as Obj[]) ?? [];
const srcs = (doc: Obj) => (doc.sources ?? {}) as Obj;

function rule1(doc: Obj): string[] {
  const e: string[] = [];
  const paths = recs(doc).map((r) => r.path as string);
  for (const p of PATHS) if (paths.filter((x) => x === p).length !== 1) e.push(`${p}: ${paths.filter((x) => x === p).length} records`);
  for (const p of paths) if (!PATHS.includes(p)) e.push(`${p}: not one of the four D-40 paths`);
  for (const r of recs(doc)) {
    const n = at(vehicle, r.path as string);
    if (!isObj(n)) { e.push(`${r.path}: not in vehicle.yaml`); continue; }
    const c = r.candidate;
    const agrees = r.verdict === 'sourced' && n.status === 'sourced' && isObj(c) && c.value === n.value;
    if (n.status !== 'unverified' && !agrees) e.push(`${r.path}: vehicle.yaml status is ${n.status}`);
    if (n.unit !== r.unit) e.push(`${r.path}: unit ${r.unit} vs vehicle.yaml ${n.unit}`);
  }
  return e;
}

/** Numeric leaves whose nearest enclosing object has no `source`. */
function bareNumbers(x: unknown, where: string, inSourced: boolean, out: string[]) {
  if (typeof x === 'number') { if (!inSourced) out.push(where); return; }
  if (Array.isArray(x)) { x.forEach((v, i) => bareNumbers(v, `${where}[${i}]`, inSourced, out)); return; }
  if (isObj(x)) {
    const here = typeof x.source === 'string';
    for (const [k, v] of Object.entries(x)) bareNumbers(v, `${where}.${k}`, here, out);
  }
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
  for (const r of recs(doc)) {
    const log = r.search_log;
    if (!(typeof log === 'string' && log.includes('2026-12-13') && log.length > 200)) e.push(`${r.path}: no D-40 search_log dated 2026-12-13`);
    if (r.verdict === 'primary_cited_not_yet_read') {
      const s = srcs(doc)[String(r.primary)];
      if (!isObj(s)) e.push(`${r.path}: primary ${r.primary} unknown`);
      else if (!(typeof s.read === 'string' && s.read.startsWith('not read'))) e.push(`${r.path}: primary ${r.primary} is not marked as not read`);
    }
  }
  return e;
}

/** Every value under a key named `source` (or `primary`), anywhere in a record. */
function cited(x: unknown, out: string[]) {
  if (Array.isArray(x)) x.forEach((v) => cited(v, out));
  else if (isObj(x)) for (const [k, v] of Object.entries(x)) {
    if ((k === 'source' || k === 'primary') && typeof v === 'string') out.push(v);
    else cited(v, out);
  }
}

function rule4(doc: Obj): string[] {
  const e: string[] = [];
  for (const [k, s] of Object.entries(srcs(doc))) {
    if (!isObj(s)) { e.push(`${k}: not an object`); continue; }
    for (const f of ['title', 'publisher', 'kind']) if (!(typeof s[f] === 'string' && (s[f] as string).length > 0)) e.push(`${k}: no ${f}`);
    if (s.date === undefined || s.date === null || String(s.date).length === 0) e.push(`${k}: no date`);
    if (!(typeof s.url === 'string' && s.url.startsWith('https://'))) e.push(`${k}: url not https`);
    if (!(typeof s.read === 'string' && (/^\d{4}-\d\d-\d\d/.test(s.read) || s.read.startsWith('not read')))) e.push(`${k}: no read date or reason`);
  }
  for (const r of recs(doc)) {
    const used: string[] = [];
    cited(r, used);
    for (const u of used) if (!(u in srcs(doc))) e.push(`${r.path}: cites unknown source ${u}`);
  }
  return e;
}

function rule5(doc: Obj): string[] {
  const e: string[] = [];
  const kind = (k: string) => (srcs(doc)[k] as Obj | undefined)?.kind as string | undefined;
  for (const r of recs(doc)) {
    for (const q of (r.secondary_quotes as Obj[] | undefined) ?? []) {
      if (!(typeof q.text === 'string' && q.text.includes(MARK))) e.push(`${r.path}: quote without ${MARK}`);
      if (!(typeof q.locator === 'string' && q.locator.length > 0)) e.push(`${r.path}: quote without locator`);
      if (OFFICIAL_KINDS.has(String(kind(String(q.source))))) e.push(`${r.path}: secondary_quotes cites an official source ${q.source}`);
    }
    const c = r.candidate;
    if (isObj(c)) {
      const official = OFFICIAL_KINDS.has(String(kind(String(c.source))));
      if (r.verdict === 'sourced' && !official) e.push(`${r.path}: sourced from non-official ${c.source}`);
      if (r.verdict === 'unofficial' && !(typeof r.note === 'string' && r.note.includes(MARK))) e.push(`${r.path}: unofficial without ${MARK}`);
    }
  }
  return e;
}

const snowflakeIso = (id: string) => new Date(Number((BigInt(id) >> 22n) + 1288834974657n)).toISOString().replace(/\.\d{3}Z$/, 'Z');

function rule6(doc: Obj): string[] {
  const e: string[] = [];
  for (const r of recs(doc)) {
    const pt = r.post_time as Obj | undefined;
    if (!pt) continue;
    const s = srcs(doc)[String(pt.source)] as Obj | undefined;
    const id = typeof s?.url === 'string' ? /status\/(\d+)/.exec(s.url)?.[1] : undefined;
    if (!id) { e.push(`${r.path}: post_time source has no post id`); continue; }
    if (snowflakeIso(id) !== pt.value) e.push(`${r.path}: post_time ${pt.value} vs id ${snowflakeIso(id)}`);
    if (!(typeof pt.method === 'string' && pt.method.includes('【推導】'))) e.push(`${r.path}: post_time not marked 【推導】`);
  }
  return e;
}

const RULES: [string, (d: Obj) => string[], (d: Obj) => void][] = [
  ['(1) the four paths, unverified in vehicle.yaml or sourced with the same value, units match', rule1, (d) => { recs(d)[3].path = 'ship.height_block2'; }],
  ['(2) numbers only with a sourced or unofficial verdict, nothing bare', rule2, (d) => { recs(d)[0].candidate = { value: 3400000, unit: 'kg' }; }],
  ['(3) dated D-40 search_log; unread primary marked not read', rule3, (d) => { (srcs(d).MUSK_X_V4 as Obj).read = '2026-12-13'; }],
  ['(4) source fields complete; cited sources exist', rule4, (d) => { (srcs(d).SPACECOM_V4 as Obj).url = 'http://www.space.com/'; }],
  ['(5) secondary quotes carry 【非正規】 and a locator', rule5, (d) => { ((recs(d)[1].secondary_quotes as Obj[])[0]).text = 'Starship V4 will be ~70m long'; }],
  ['(6) post time recomputed from the post id', rule6, (d) => { (recs(d)[1].post_time as Obj).value = '2026-11-15T01:33:41Z'; }],
];

describe('C97 / D-40 mass and dimension verification records', () => {
  for (const [name, rule] of RULES) it(name, () => expect(rule(records())).toEqual([]));
});

describe('C97 / D-40 counterexamples: each rule rejects a broken copy', () => {
  for (const [name, rule, breakIt] of RULES)
    it(name, () => {
      const d = clone(records());
      breakIt(d);
      expect(rule(d).length).toBeGreaterThan(0);
    });
  it('(1) a sourced candidate that differs from vehicle.yaml is rejected', () => {
    const d = clone(records());
    (recs(d)[0].candidate as Obj).value = 3650000;
    expect(rule1(d).length).toBeGreaterThan(0);
  });
  it('(2) a bare number in a quote object without a source is rejected', () => {
    const d = clone(records());
    (recs(d)[1].secondary_quotes as Obj[]).push({ text: `${MARK} x`, locator: 'p', value: 70 });
    expect(rule2(d).length).toBeGreaterThan(0);
  });
  it('(4) a record citing an unknown source is rejected', () => {
    const d = clone(records());
    ((recs(d)[1].secondary_quotes as Obj[])[0]).source = 'WIKIPEDIA';
    expect(rule4(d).length).toBeGreaterThan(0);
  });
  it('(5) a secondary quote attributed to an official source is rejected', () => {
    const d = clone(records());
    ((recs(d)[1].secondary_quotes as Obj[])[0]).source = 'SPACEX_STARSHIP_PAGE_20261213';
    expect(rule5(d).length).toBeGreaterThan(0);
  });
});
