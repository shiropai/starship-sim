// C73 source-field completeness report (D-61): data/reports/source_fields.json
// is what tools/c73_source_fields.mjs computes from data/*.yaml now (a changed
// data file without a regenerated report fails), every source appears once,
// and the rules catch the omissions they exist for. Report only: nothing here
// requires a source to be complete.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
// @ts-expect-error -- plain .mjs tool without type declarations
import { REPORT, dataFiles, render, sourceFieldsReport, titleHints } from '../../tools/c73_source_fields.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));

type Row = { file: string; id: string; missing: string[]; fields: Record<string, { field: string | null; hint: string | null }> };

describe('C73 source fields report', () => {
  it('the committed report equals a fresh recomputation', () => {
    const fresh = render(sourceFieldsReport(dataFiles(root)));
    expect(readFileSync(root + REPORT, 'utf8'), 'run node tools/c73_source_fields.mjs').toBe(fresh);
  });

  it('every source of every data file appears exactly once', () => {
    const want: string[] = [];
    for (const { name, text } of dataFiles(root)) {
      const s = parse(text)?.sources;
      if (s) for (const id of Object.keys(s)) want.push(`${name}#${id}`);
    }
    const r = JSON.parse(readFileSync(root + REPORT, 'utf8'));
    const got = (r.sources as Row[]).map((x) => `${x.file}#${x.id}`);
    expect([...got].sort()).toEqual([...want].sort());
    expect(new Set(got).size).toBe(got.length);
    expect(r.total).toBe(want.length);
    console.log(`C73 source fields: ${r.total} sources, ${r.complete} complete; missing ${JSON.stringify(r.missing_counts)}`);
  });

  it('counterexample: a source without url, publisher or dates is listed with each gap', () => {
    const text = [
      'sources:',
      '  BARE: { title: "Some page", url: "", kind: primary }',
      '  FTP: { title: "NASA, A report, 1999, read 2026-12-01", url: "ftp://example.org/x", kind: primary }',
      '  KEYED: { title: "Untitled", url: "https://example.org", publisher: "Example Agency", date: "1999", read: "2026-12-01", kind: primary }',
    ].join('\n');
    const r = sourceFieldsReport([{ name: 'data/x.yaml', text }]);
    const by = Object.fromEntries((r.sources as Row[]).map((x) => [x.id, x]));
    expect(by.BARE.missing).toEqual(['publisher', 'date', 'url', 'read']);
    expect(by.FTP.missing).toEqual(['url_not_http']);
    expect(by.KEYED.missing).toEqual([]);
    expect(by.KEYED.fields.publisher.field).toBe('publisher');
    expect(r.complete).toBe(1);
  });

  it('title hints: read date is kept apart from the publication date, earliest publisher wins', () => {
    expect(titleHints('NASA TM-2008-215633 (2008), read 2026-12-05')).toEqual({ publisher: 'NASA', date: '2008', read: '2026-12-05' });
    expect(titleHints('Wikipedia: SpaceX Super Heavy')).toEqual({ publisher: 'Wikipedia', date: null, read: null });
    expect(titleHints('Paper (NTRS 19860039292). Not read')).toEqual({ publisher: 'NASA (NTRS)', date: null, read: null });
    expect(titleHints('Data sheet, Read in the browser 2026-12-08')).toEqual({ publisher: null, date: null, read: '2026-12-08' });
  });
});
