// C73 (D-32, supervisor D-12-review-1): the page's DATA_DOCS
// (web/src/data/allData.ts) and the tests' DATA_FILES
// (tests/support/data_audit.ts) must name the same data files, so the page
// audits each file with the same context as the tests. DATA_DOCS once lacked
// aero_analogs.yaml without any test noticing.
// Pass (fixed before the run): the two key sets are equal (no file missing on
// either side, no duplicate), and each DATA_DOCS entry is the parse of the
// file of that name under data/ (so a key pointing at the wrong import is
// caught). Broken copies with one key removed, one key added, or one entry
// swapped for another file's content must fail.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { DATA_DOCS } from '../../web/src/data/allData';
import { DATA_FILES } from '../support/data_audit';

const root = fileURLToPath(new URL('../../', import.meta.url));

function syncProblems(docs: Record<string, unknown>, files: readonly string[]): string[] {
  const errs: string[] = [];
  const want = files.map((f) => `${f}.yaml`);
  if (new Set(want).size !== want.length) errs.push('DATA_FILES has a duplicate');
  const have = Object.keys(docs);
  for (const f of want) if (!have.includes(f)) errs.push(`DATA_DOCS lacks ${f}`);
  for (const k of have) if (!want.includes(k)) errs.push(`DATA_DOCS has ${k}, not in DATA_FILES`);
  for (const k of have.filter((x) => want.includes(x))) {
    const disk = parse(readFileSync(`${root}data/${k}`, 'utf8'));
    if (JSON.stringify(docs[k]) !== JSON.stringify(disk)) errs.push(`DATA_DOCS['${k}'] is not data/${k}`);
  }
  return errs;
}

describe('C73: DATA_DOCS and DATA_FILES name the same data files', () => {
  it('the two lists agree and each entry is its own file', () => {
    expect(syncProblems(DATA_DOCS, DATA_FILES)).toEqual([]);
  });

  it('broken copies fail', () => {
    const missing = { ...DATA_DOCS };
    delete missing['aero_analogs.yaml'];
    expect(syncProblems(missing, DATA_FILES)).toContain('DATA_DOCS lacks aero_analogs.yaml');
    const extra = { ...DATA_DOCS, 'validation.yaml': {} };
    expect(syncProblems(extra, DATA_FILES).length).toBeGreaterThan(0);
    expect(syncProblems(DATA_DOCS, DATA_FILES.filter((f) => f !== 'tower')).length).toBeGreaterThan(0);
    expect(syncProblems(DATA_DOCS, [...DATA_FILES, 'tower']).length).toBeGreaterThan(0);
    const swapped = { ...DATA_DOCS, 'entry.yaml': DATA_DOCS['ascent.yaml'] };
    expect(syncProblems(swapped, DATA_FILES)).toContain("DATA_DOCS['entry.yaml'] is not data/entry.yaml");
  });
});
