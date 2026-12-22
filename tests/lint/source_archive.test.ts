// D-60 (C62 part 1): audit of data/reference/archive/source_archive.yaml, the
// Internet Archive snapshot record for every source in data/*.yaml.
// The source list is enumerated here independently of the tool
// (tools/c62_archive_lookup.mjs), straight from the `sources` map of each
// data/*.yaml.
// Pass: every (file, source id) has exactly one record and no record names a
// source that does not exist; each record's URL equals the source's URL; an
// `archived` record has a Wayback snapshot URL whose timestamp gives its
// snapshot date and whose tail is its original URL; a snapshot found by the
// lookup (not the source URL itself) needs a lookup that ran, a 2xx capture
// status, the queried URL and date, and its original URL must be the queried
// page (up to scheme, "www.", a trailing slash and a #fragment, which the
// Wayback API normalises or drops); `no_snapshot` needs a lookup that ran and the queried URL;
// an `unverified` record is 【找不到】 with a reason; a lookup that ran
// states its method and limits, one that could not run is marked 【找不到】
// with the result and the next step; the counts match the records.
// Each audit has a counterexample that it must reject.
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
// @ts-expect-error untyped tool module
import { record } from '../../tools/c62_archive_lookup.mjs';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const archive = parse(readFileSync(root('data/reference/archive/source_archive.yaml'), 'utf8'));

type Src = { file: string; id: string; url: string | null };
const sources: Src[] = [];
for (const f of readdirSync(root('data')).filter((x) => x.endsWith('.yaml')).sort()) {
  const v = parse(readFileSync(root(`data/${f}`), 'utf8'));
  if (!v?.sources || typeof v.sources !== 'object') continue;
  for (const [id, e] of Object.entries<any>(v.sources)) sources.push({ file: `data/${f}`, id, url: e?.url ?? null });
}

const WAYBACK = /^https?:\/\/web\.archive\.org\/web\/(\d{4,14})\/(.+)$/;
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

const norm = (u: string) => String(u).replace(/#.*$/, '').replace(/^https?:\/\//, '').replace(/^www\./, '').replace(/\/$/, '').toLowerCase();

function auditRecords(a: any): string[] {
  const errs: string[] = [];
  const ran = a.lookup?.status === 'ran';
  for (const r of a.records ?? []) {
    const k = `${r.file}#${r.id}`;
    if (!STATUSES.includes(r.status)) { errs.push(`${k}: unknown status ${r.status}`); continue; }
    const src = WAYBACK.exec(String(r.url));
    const wantQuery = src ? src[2] : r.url;
    if (r.status === 'archived') {
      const m = WAYBACK.exec(String(r.snapshot_url));
      if (!m) { errs.push(`${k}: archived without a Wayback snapshot URL`); continue; }
      const ts = m[1];
      const want = ts.length >= 8 ? `${ts.slice(0, 4)}-${ts.slice(4, 6)}-${ts.slice(6, 8)}` : ts;
      if (String(r.snapshot_date) !== want) errs.push(`${k}: snapshot date ${r.snapshot_date} is not the URL timestamp ${want}`);
      if (r.original_url !== m[2]) errs.push(`${k}: original URL is not the snapshot tail`);
      if (ts.length < 8 && !r.note) errs.push(`${k}: partial timestamp without note`);
      if (r.snapshot_url !== r.url) {
        if (!ran) errs.push(`${k}: archived without a lookup and the source URL is not itself the snapshot`);
        if (!/^2\d\d$/.test(String(r.capture_status))) errs.push(`${k}: snapshot capture status ${r.capture_status} is not 2xx`);
        if (r.queried_url !== wantQuery) errs.push(`${k}: queried URL is not the source page`);
        if (src && String(r.queried_timestamp) !== src[1]) errs.push(`${k}: year-only source queried without its year`);
        if (!/^\d{4}-\d\d-\d\d$/.test(String(r.lookup_date))) errs.push(`${k}: lookup date missing`);
        if (norm(m[2]) !== norm(wantQuery)) errs.push(`${k}: snapshot is of another page`);
      }
    } else if (r.status === 'unverified') {
      if (r.label !== '【找不到】' || !r.reason) errs.push(`${k}: unverified not marked 【找不到】 with a reason`);
    } else if (r.status === 'no_snapshot') {
      if (!ran) errs.push(`${k}: no_snapshot but the lookup did not run`);
      if (!r.how || r.queried_url !== wantQuery || !/^\d{4}-\d\d-\d\d$/.test(String(r.lookup_date))) errs.push(`${k}: no_snapshot without how, queried URL and lookup date`);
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
  } else if (l.status === 'ran') {
    if (!l.method || !l.limits) errs.push('lookup ran but its method or limits are missing');
  } else errs.push(`unknown lookup status ${l.status}`);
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
  const byStatus = (a: any, st: string) => a.records.find((r: any) => r.status === st);
  const lookedUp = (a: any) => a.records.find((r: any) => r.status === 'archived' && r.snapshot_url !== r.url);
  const ownSnapshot = (a: any) => a.records.find((r: any) => r.status === 'archived' && r.snapshot_url === r.url);
  const toUnverified = (a: any) => { const r = a.records[0]; for (const f of Object.keys(r)) if (!['file', 'id', 'url'].includes(f)) delete r[f]; Object.assign(r, { status: 'unverified', label: '【找不到】', reason: 'x' }); return r; };
  const notRun = (a: any) => { a.lookup = { date: a.lookup.date, status: 'unverified', label: '【找不到】', result: 'x', next_step: 'y' }; };
  const cases: [string, (a: any) => void, (a: any) => string[]][] = [
    ['source dropped', (a) => { a.records.shift(); }, (a) => auditCoverage(a, sources)],
    ['source duplicated', (a) => { a.records.push({ ...a.records[0] }); }, (a) => auditCoverage(a, sources)],
    ['unknown source', (a) => { a.records.push({ file: 'data/vehicle.yaml', id: 'NO_SUCH_ID', url: null, status: 'unverified', label: '【找不到】', reason: 'x' }); }, (a) => auditCoverage(a, sources)],
    ['url changed', (a) => { a.records[0].url = 'https://example.invalid/'; }, (a) => auditCoverage(a, sources)],
    ['unknown status', (a) => { a.records[0].status = 'maybe'; }, auditRecords],
    ['unverified without label', (a) => { delete toUnverified(a).label; }, auditRecords],
    ['unverified without reason', (a) => { delete toUnverified(a).reason; }, auditRecords],
    ['no_snapshot without a lookup', notRun, auditRecords],
    ['no_snapshot without queried URL', (a) => { delete byStatus(a, 'no_snapshot').queried_url; }, auditRecords],
    ['no_snapshot without how', (a) => { delete byStatus(a, 'no_snapshot').how; }, auditRecords],
    ['archived invented for a plain URL', (a) => { const r = byStatus(a, 'no_snapshot'); r.status = 'archived'; r.snapshot_url = `https://web.archive.org/web/20250101000000/${r.url}`; r.snapshot_date = '2025-01-01'; r.original_url = r.url; delete r.how; }, auditRecords],
    ['looked-up snapshot without a lookup that ran', (a) => { notRun(a); a.records = [lookedUp(a)]; }, auditRecords],
    ['capture status not 2xx', (a) => { lookedUp(a).capture_status = '302'; }, auditRecords],
    ['looked-up snapshot without queried URL', (a) => { delete lookedUp(a).queried_url; }, auditRecords],
    ['looked-up snapshot without lookup date', (a) => { delete lookedUp(a).lookup_date; }, auditRecords],
    ['snapshot of another page', (a) => { const r = lookedUp(a); const m = WAYBACK.exec(r.snapshot_url)!; r.original_url = 'https://example.invalid/'; r.snapshot_url = `http://web.archive.org/web/${m[1]}/https://example.invalid/`; }, auditRecords],
    ['year-only source queried without its year', (a) => { const r = a.records.find((x: any) => x.queried_timestamp); delete r.queried_timestamp; }, auditRecords],
    ['snapshot date wrong', (a) => { byStatus(a, 'archived').snapshot_date = '1999-01-01'; }, auditRecords],
    ['original URL wrong', (a) => { byStatus(a, 'archived').original_url = 'https://example.invalid/'; }, auditRecords],
    ['archived without snapshot URL', (a) => { delete byStatus(a, 'archived').snapshot_url; }, auditRecords],
    ['partial timestamp without note', (a) => { const r = ownSnapshot(a); r.url = r.snapshot_url = 'https://web.archive.org/web/2016/https://example.org/'; r.original_url = 'https://example.org/'; r.snapshot_date = '2016'; delete r.note; }, auditRecords],
    ['lookup ran without method', (a) => { delete a.lookup.method; }, auditLookup],
    ['lookup ran without limits', (a) => { delete a.lookup.limits; }, auditLookup],
    ['lookup not run, label dropped', (a) => { notRun(a); delete a.lookup.label; }, auditLookup],
    ['lookup not run without next step', (a) => { notRun(a); delete a.lookup.next_step; }, auditLookup],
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

// The snapshot on record is closer to the date the source was read; a newer
// capture may no longer show the quoted figure, so --query must not replace it.
describe('archive lookup: --query keeps the snapshot on record', () => {
  const src = { file: 'data/x.yaml', id: 'A', url: 'https://example.org/a' };
  const newer = { archived_snapshots: { closest: { available: true, status: '200', timestamp: '20261221000000', url: 'http://web.archive.org/web/20261221000000/https://example.org/a' } } };
  const previous = { ...src, status: 'archived', snapshot_url: 'http://web.archive.org/web/20261214000000/https://example.org/a', snapshot_date: '2026-12-14' };
  const run = (prev: object | undefined) => {
    const asked: string[] = [];
    const r = record(src, prev, true, '2026-12-22', (url: string) => { asked.push(url); return { answer: newer }; }, 0);
    return { r, asked };
  };
  it('returns the stored archived record without asking', () => {
    const { r, asked } = run(previous);
    expect(r).toEqual(previous);
    expect(asked).toEqual([]);
  });
  it.each([
    ['a new source', undefined],
    ['a changed URL', { ...previous, url: 'https://example.org/old' }],
    ['no snapshot before', { ...src, status: 'no_snapshot' }],
    ['a failed lookup before', { ...src, status: 'unverified' }],
  ])('asks again for %s', (_name, prev) => {
    const { r, asked } = run(prev);
    expect(asked).toEqual([src.url]);
    expect(r.snapshot_date).toBe('2026-12-21');
  });
});
