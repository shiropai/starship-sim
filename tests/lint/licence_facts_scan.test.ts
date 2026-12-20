// C44 part 2 (D-107): the facts-only scan of the 待查證 licence entries
// (tools/licence_facts_scan.mjs, data/reports/licence_facts_scan.json).
// Pass: the committed report equals a fresh run; every 待查證 entry of
// data/reference/licenses.yaml appears exactly once with class A or
// "B candidate"; every file it names was scanned. Counterexamples: a fake
// image file and a long quote, in a temporary inventory, must be flagged (the
// image makes the entry class A, the quote is listed in full), and a short
// one-sentence quote and an apostrophe must not be.
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
// @ts-expect-error plain ES module without types
import { build, pending, scan, sentences, LONG_CHARS } from '../../tools/licence_facts_scan.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const inv = parse(readFileSync(join(root, 'data/reference/licenses.yaml'), 'utf8'));
const committed = readFileSync(join(root, 'data/reports/licence_facts_scan.json'), 'utf8');
const report = JSON.parse(committed);

describe('C44 part 2: licence facts scan', () => {
  it('the committed report is what the tool writes', () => {
    expect(committed).toBe(build());
  });

  it('every 待查證 entry appears once with a class', () => {
    const want: string[] = [];
    for (const e of inv.reference ?? []) for (const it of e.items ?? []) if (it?.rights?.status === '待查證') want.push(it.id);
    for (const it of inv.downloads ?? []) if (it?.rights?.status === '待查證') want.push(it.id);
    const got = report.entries.map((e: any) => e.id);
    expect([...got].sort()).toEqual([...want].sort());
    expect(new Set(got).size).toBe(got.length);
    for (const e of report.entries) {
      expect(['A', 'B candidate']).toContain(e.class);
      expect(e.class === 'A').toBe(e.class_reasons.length > 0);
      expect(e.files.length).toBeGreaterThan(0);
    }
    expect(report.counts.entries).toBe(want.length);
    expect(report.counts.A + report.counts.B_candidate).toBe(want.length);
    expect(report.long_chars).toBe(200);
  });

  it('flags a fake image, a long quote and a downloaded copy (counterexample)', () => {
    const dir = mkdtempSync(join(tmpdir(), 'c44-scan-'));
    mkdirSync(join(dir, 'data/reference/x'), { recursive: true });
    writeFileSync(join(dir, 'data/reference/x/photo.jpg'), Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0, 0x10]));
    const long = 'This sentence is long enough. '.repeat(8).trim();
    writeFileSync(
      join(dir, 'data/reference/x/notes.yaml'),
      `note: "The page says '${long}' and also 'a short one' and it isn't a quote."\nimage: see figure_1.png\n`,
    );
    writeFileSync(join(dir, 'data/reference/x/clean.md'), 'One "short quote" only; no image.\n');
    writeFileSync(join(dir, 'data/reference/x/rows.csv'), 'a,b\n1,2\n');
    const fake = {
      reference: [
        {
          path: 'data/reference/x',
          items: [
            { id: 'fake_image', rights: { status: '待查證' }, url: 'https://example.org/a', used_in: ['data/reference/x/photo.jpg'] },
            { id: 'fake_quote', rights: { status: '待查證' }, url: 'https://example.org/b', used_in: ['data/reference/x/notes.yaml'] },
            { id: 'fake_clean', rights: { status: '待查證' }, url: 'https://example.org/c', used_in: ['data/reference/x/clean.md'] },
            { id: 'fake_rows', rights: { status: '待查證' }, url: 'https://example.org/data/table.csv', used_in: ['data/reference/x/rows.csv'] },
            { id: 'not_pending', rights: { status: 'project' }, used_in: ['data/reference/x/photo.jpg'] },
          ],
        },
      ],
    };
    expect(pending(fake).map((e: any) => e.id)).toEqual(['fake_image', 'fake_quote', 'fake_clean', 'fake_rows']);
    const r = scan(fake, dir);
    const by = Object.fromEntries(r.entries.map((e: any) => [e.id, e]));
    expect(by.fake_image.class).toBe('A');
    expect(by.fake_image.files[0].binary_media).toBe('image');
    const q = by.fake_quote.files[0].long_quotes;
    expect(q.map((x: any) => x.text)).toEqual([long]);
    expect(q[0].chars).toBeGreaterThan(LONG_CHARS);
    expect(by.fake_quote.files[0].media_refs).toEqual(['figure_1.png']);
    expect(by.fake_quote.class).toBe('B candidate');
    expect(by.fake_clean.files[0].long_quotes).toEqual([]);
    expect(by.fake_clean.class).toBe('B candidate');
    expect(by.fake_rows.class).toBe('A');
    expect(sentences('One sentence only.')).toBe(1);
    expect(sentences('First one. Second one.')).toBe(2);
    expect(sentences('Version 2.5 of the file')).toBe(1);
  });
});
