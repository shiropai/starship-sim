// D-60 (C62 part 1): audit of data/reference/archive/source_archive.yaml, the
// Internet Archive snapshot record for every source in data/*.yaml.
// The source list is enumerated here independently of the tool
// (tools/c62_archive_lookup.mjs), straight from the `sources` map of each
// data/*.yaml.
// Pass: every (file, source id) has exactly one record and no record names a
// source that does not exist; each record's URL equals the source's URL; an
// `archived` record has a Wayback snapshot URL whose timestamp gives its
// snapshot date and whose tail is its original URL; an `unverified` record is
// 【找不到】 with a reason; `no_snapshot` appears only if the lookup ran; when
// the lookup could not run, the whole file is marked 【找不到】 with the result
// and the next step; the counts match the records.
// Each audit has a counterexample that it must reject.
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const archive = parse(readFileSync(root('data/reference/archive/source_archive.yaml'), 'utf8'));

type Src = { file: string; id: string; url: string | null };
const sources: Src[] = [];
for (const f of readdirSync(root('data')).filter((x) => x.endsWith('.yaml')).sort()) {
  const v = parse(readFileSync(root(`data/${f}`), 'utf8'));
  if (!v?.sources || typeof v.sources !== 'object') continue;
  for (const [id, e] of Object.entries<any>(v.sources)) sources.push({ file: `data/${f}`, id, url: e?.url ?? null });
}

const WAYBACK = /^https:\/\/web\.archive\.org\/web\/(\d{4,14})\/(.+)$/;
const STATUSES = ['archived', 'no_snapshot', 'unverified'];

function auditCoverage(a: any, srcs: Src[]): string[] {
  const errs: string[] = [];
  const key = (r: { file: string; id: string }) => `${r.file}#${r.id}`;
  const seen = new Map<string, number>();
  for (const r of a.records ?? []) seen.set(key(r), (seen.get(key(r)) ?? 0) + 1);
  const known = new Set(srcs.map(key));
  for (const s of srcs) {
    const n = seen.get(key(s)) ?? 0;
    if (n !== 1) errs.push(`${key(s)}: ${n} records`);
  }
  for (const r of a.records ?? []) {
    if (!known.has(key(r))) errs.push(`${key(r)}: no such source`);
    const s = srcs.find((x) => key(x) === key(r));
    if (s && s.url !== r.url) errs.push(`${key(r)}: url differs from the source`);
  }
  return errs;
}

function auditRecords(a: any): string[] {
  const errs: string[] = [];
  const ran = a.lookup?.status === 'ran';
  for (const r of a.records ?? []) {
    const k = `${r.file}#${r.id}`;
    if (!STATUSES.includes(r.status)) { errs.push(`${k}: unknown status ${r.status}`); continue; }
    if (r.status === 'archived') {
      const m = WAYBACK.exec(String(r.snapshot_url));
      if (!m) { errs.push(`${k}: archived without a Wayback snapshot URL`); continue; }
      const ts = m[1];
      const want = ts.length >= 8 ? `${ts.slice(0, 4)}-${ts.slice(4, 6)}-${ts.slice(6, 8)}` : ts;
      if (String(r.snapshot_date) !== want) errs.push(`${k}: snapshot date ${r.snapshot_date} is not the URL timestamp ${want}`);
      if (r.original_url !== m[2]) errs.push(`${k}: original URL is not the snapshot tail`);
      if (!ran && r.snapshot_url !== r.url) errs.push(`${k}: archived without a lookup and the source URL is not itself the snapshot`);
      if (ts.length < 8 && !r.note) errs.push(`${k}: partial timestamp without note`);
    } else if (r.status === 'unverified') {
      if (r.label !== '【找不到】' || !r.reason) errs.push(`${k}: unverified not marked 【找不到】 with a reason`);
    } else if (r.status === 'no_snapshot') {
      if (!ran) errs.push(`${k}: no_snapshot but the lookup did not run`);
    }
  }
  return errs;
}

function auditLookup(a: any): string[] {
  const errs: string[] = [];
  const l = a.lookup ?? {};
  if (!/^\d{4}-\d\d-\d\d$/.test(String(l.date))) errs.push('lookup without date');
  if (l.status === 'unverified') {
    if (l.label !== '【找不到】' || !l.result || !l.next_step) errs.push('lookup not run but not marked 【找不到】 with result and next step');
  } else if (l.status !== 'ran') errs.push(`unknown lookup status ${l.status}`);
  const counts: Record<string, number> = {};
  for (const r of a.records ?? []) counts[r.status] = (counts[r.status] ?? 0) + 1;
  if (JSON.stringify(Object.entries(counts).sort()) !== JSON.stringify(Object.entries(a.counts ?? {}).sort())) errs.push('counts do not match the records');
  return errs;
}

describe('D-60 source archive record', () => {
  it('finds sources to check', () => expect(sources.length).toBeGreaterThan(0));
  it('covers every source exactly once', () => expect(auditCoverage(archive, sources)).toEqual([]));
  it('records are well formed', () => expect(auditRecords(archive)).toEqual([]));
  it('lookup status and counts are consistent', () => expect(auditLookup(archive)).toEqual([]));
});

describe('D-60 audits reject counterexamples', () => {
  const firstUnverified = (a: any) => a.records.find((r: any) => r.status === 'unverified');
  const firstArchived = (a: any) => a.records.find((r: any) => r.status === 'archived');
  const cases: [string, (a: any) => void, (a: any) => string[]][] = [
    ['source dropped', (a) => { a.records.shift(); }, (a) => auditCoverage(a, sources)],
    ['source duplicated', (a) => { a.records.push({ ...a.records[0] }); }, (a) => auditCoverage(a, sources)],
    ['unknown source', (a) => { a.records.push({ file: 'data/vehicle.yaml', id: 'NO_SUCH_ID', url: null, status: 'unverified', label: '【找不到】', reason: 'x' }); }, (a) => auditCoverage(a, sources)],
    ['url changed', (a) => { a.records[0].url = 'https://example.invalid/'; }, (a) => auditCoverage(a, sources)],
    ['unknown status', (a) => { firstUnverified(a).status = 'maybe'; }, auditRecords],
    ['unverified without label', (a) => { delete firstUnverified(a).label; }, auditRecords],
    ['unverified without reason', (a) => { delete firstUnverified(a).reason; }, auditRecords],
    ['no_snapshot without a lookup', (a) => { firstUnverified(a).status = 'no_snapshot'; }, auditRecords],
    ['archived invented for a plain URL', (a) => { const r = firstUnverified(a); r.status = 'archived'; r.snapshot_url = `https://web.archive.org/web/20250101000000/${r.url}`; r.snapshot_date = '2025-01-01'; r.original_url = r.url; }, auditRecords],
    ['snapshot date wrong', (a) => { firstArchived(a).snapshot_date = '1999-01-01'; }, auditRecords],
    ['original URL wrong', (a) => { firstArchived(a).original_url = 'https://example.invalid/'; }, auditRecords],
    ['archived without snapshot URL', (a) => { delete firstArchived(a).snapshot_url; }, auditRecords],
    ['partial timestamp without note', (a) => { const r = a.records.find((x: any) => x.status === 'archived' && String(x.snapshot_date).length < 10); delete r.note; }, auditRecords],
    ['lookup not run, label dropped', (a) => { delete a.lookup.label; }, auditLookup],
    ['lookup without next step', (a) => { delete a.lookup.next_step; }, auditLookup],
    ['lookup without date', (a) => { delete a.lookup.date; }, auditLookup],
    ['counts wrong', (a) => { a.counts.archived += 1; }, auditLookup],
  ];
  for (const [name, mutate, audit] of cases) {
    it(`rejects: ${name}`, () => {
      const a = structuredClone(archive);
      mutate(a);
      expect(audit(a).length).toBeGreaterThan(0);
    });
  }
});
