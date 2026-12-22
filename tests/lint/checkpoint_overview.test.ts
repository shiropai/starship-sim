// The overview at the top of docs/CHECKPOINTS.md equals what
// tools/checkpoint_overview.mjs generates from the register rows, Duet.md and
// the spec-rev mark. The date of the last run is not compared. If this fails:
//   node tools/checkpoint_overview.mjs
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
// @ts-expect-error -- plain .mjs tool without type declarations
import { overview, readmeBlock, withOverview, withReadmeBlock } from '../../tools/checkpoint_overview.mjs';

const read = (p: string) => readFileSync(fileURLToPath(new URL(`../../${p}`, import.meta.url)), 'utf8');
const doc = read('docs/CHECKPOINTS.md');
const duet = read('Duet.md');
const spec = read('docs/SPEC.md');
const readme = read('README.md');

const regenerated = (d: string, jobs: string, s: string): string => {
  const date = /^更新：(\d{4}-\d{2}-\d{2})，/m.exec(d)?.[1];
  if (!date) throw new Error('CHECKPOINTS.md: overview has no date');
  return withOverview(d, overview(d, jobs, s, date));
};

describe('CHECKPOINTS.md overview', () => {
  it('equals the generated overview (else run: node tools/checkpoint_overview.mjs)', () => {
    expect(doc).toBe(regenerated(doc, duet, spec));
  });

  it('counterexamples: a stale block differs after a job, a row or the spec rev changes', () => {
    const merged = duet.replace(/^(\| D-107 \|(?:[^|\n]*\|){4}) [^|\n]* \|/m, '$1 測試用狀態 |');
    expect(merged).not.toBe(duet);
    expect(regenerated(doc, merged, spec)).not.toBe(doc);

    const row = doc.replace(/^\| C43 \| G \| 待做 \|/m, '| C43 | G | 進行中 |');
    expect(row).not.toBe(doc);
    expect(regenerated(row, duet, spec)).not.toBe(row);

    expect(regenerated(doc, duet, spec.replace(/<!-- spec-rev: \d+ -->/, '<!-- spec-rev: 1 -->'))).not.toBe(doc);
  });

  it('README status line is the generated block (else run: node tools/checkpoint_overview.mjs)', () => {
    expect(readme).toContain('<!-- generated:start (tools/checkpoint_overview.mjs) -->');
    expect(readme).toBe(withReadmeBlock(readme, readmeBlock(doc, spec)));
  });

  it('counterexamples: a hand-edited or stale README block is caught', () => {
    const edited = readme.replace(/✅ (\d+) 個/, (_, n) => `✅ ${Number(n) + 1} 個`);
    expect(edited).not.toBe(readme);
    expect(withReadmeBlock(edited, readmeBlock(doc, spec))).not.toBe(edited);
    const bumped = spec.replace(/<!-- spec-rev: (\d+) -->/, (_, n) => `<!-- spec-rev: ${Number(n) + 1} -->`);
    expect(withReadmeBlock(readme, readmeBlock(doc, bumped))).not.toBe(readme);
    const ticked = doc.replace(/^\| C43 \| G \| 待做 \|/m, '| C43 | G | 進行中 |');
    expect(withReadmeBlock(readme, readmeBlock(ticked, spec))).not.toBe(readme);
  });
});
