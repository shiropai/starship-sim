// C44 part 2 (D-107): the facts-only scan of the 待查證 licence entries
// (tools/licence_facts_scan.mjs, data/reports/licence_facts_scan.json).
// Pass: the committed report equals a fresh run; every 待查證 entry of
// data/reference/licenses.yaml appears exactly once with class A or
// "B candidate"; every file it names was scanned; each quote is listed once
// per file. Counterexamples: a fake image file and a long quote, in a
// temporary inventory, must be flagged (the image makes the entry class A, the
// quote is listed in full), and a short one-sentence quote and an apostrophe
// must not be. D-107 review 2: the whole value of a `quote:`, `quoted:` or
// `*_quote:` key is a quote, unquoted or in a list, long or of more than one
// sentence; strings in program files are not quotes; a quote used by two
// records of one file is listed once with both ids and its source.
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
    const q = r.quotes_by_file['data/reference/x/notes.yaml'];
    expect(q.map((x: any) => x.text)).toEqual([long]);
    expect(q[0].chars).toBeGreaterThan(LONG_CHARS);
    expect(by.fake_quote.files[0].long_quotes).toBe(1);
    expect(by.fake_quote.files[0].media_refs).toEqual(['figure_1.png']);
    expect(by.fake_quote.class).toBe('B candidate');
    expect(by.fake_clean.files[0].long_quotes).toBe(0);
    expect(r.quotes_by_file['data/reference/x/clean.md']).toBeUndefined();
    expect(by.fake_clean.class).toBe('B candidate');
    expect(by.fake_rows.class).toBe('A');
    expect(sentences('One sentence only.')).toBe(1);
    expect(sentences('First one. Second one.')).toBe(2);
    expect(sentences('Version 2.5 of the file')).toBe(1);
  });

  it('quote keys, program files and one listing per file (review 2 counterexample)', () => {
    const dir = mkdtempSync(join(tmpdir(), 'c44-scan2-'));
    mkdirSync(join(dir, 'd'), { recursive: true });
    const plain = 'During ascent the vehicle sustained fires from leaking propellant in the aft end of the booster, which eventually severed the connection with the primary flight computer and led to a loss of communication with most engines';
    const two = 'Short one. Short two.';
    writeFileSync(
      join(dir, 'd/catalog.yaml'),
      [
        'events:',
        '- id: E1',
        `  quote: ${plain}`,
        '  source: src_a',
        '- id: E2',
        `  quote: ${plain}`,
        '  source: src_a',
        '- id: E3',
        `  license_quote: ${two}`,
        '- id: E4',
        '  quoted:',
        `  - ${two}`,
        '  - One short line only.',
        '- id: E5',
        '  quote: One short line only.',
        '',
      ].join('\n'),
    );
    writeFileSync(join(dir, 'd/data.json'), JSON.stringify({ rows: [{ id: 'J1', text_quote: plain }] }));
    writeFileSync(join(dir, 'd/tool.py'), `MSG = "${plain}"\nPATH = 'a/b. c/d. e'\nIMG = "plot.png"\n`);
    const fake = {
      reference: [
        {
          path: 'd',
          items: [
            { id: 'cat', rights: { status: '待查證' }, url: 'https://example.org/a', used_in: ['d/catalog.yaml', 'd/data.json'] },
            { id: 'cat_again', rights: { status: '待查證' }, url: 'https://example.org/b', used_in: ['d/catalog.yaml'] },
            { id: 'code', rights: { status: '待查證' }, url: 'https://example.org/c', used_in: ['d/tool.py'] },
          ],
        },
      ],
    };
    const r = scan(fake, dir);
    const cat = r.quotes_by_file['d/catalog.yaml'];
    // The unquoted long value is listed once, with both records and its source.
    const p = cat.find((x: any) => x.text === plain);
    expect(p).toBeDefined();
    expect(p.ids).toEqual(['E1', 'E2']);
    expect(p.sources).toEqual(['src_a']);
    // A short value of two sentences is listed, whether a scalar or in a list.
    const t = cat.find((x: any) => x.text === two);
    expect(t.ids).toEqual(['E3', 'E4']);
    // One short sentence is not.
    expect(cat.some((x: any) => x.text === 'One short line only.')).toBe(false);
    expect(cat.length).toBe(2);
    expect(r.quotes_by_file['d/data.json'].map((x: any) => x.ids)).toEqual([['J1']]);
    // Both entries name catalog.yaml; its quotes are still listed once.
    const byId = Object.fromEntries(r.entries.map((e: any) => [e.id, e]));
    expect(byId.cat.files[0].long_quotes).toBe(2);
    expect(byId.cat_again.files[0].long_quotes).toBe(2);
    expect(r.counts.long_quotes).toBe(3);
    // Program files: no quotes, but type and media references are kept.
    expect(r.quotes_by_file['d/tool.py']).toBeUndefined();
    expect(byId.code.files[0]).toMatchObject({ type: '.py', program: true, long_quotes: 0, media_refs: ['plot.png'] });
  });

  it('the report lists no quote from a program file and each quote once per file', () => {
    for (const [file, qs] of Object.entries(report.quotes_by_file) as [string, any[]][]) {
      expect(/\.(py|rs|mjs|js|cjs|ts|tsx|sh)$/.test(file), file).toBe(false);
      const texts = qs.map((q) => q.text);
      expect(new Set(texts).size, file).toBe(texts.length);
    }
    expect(report.counts.long_quotes).toBe(Object.values(report.quotes_by_file).reduce((n: number, q: any) => n + q.length, 0));
  });
});
