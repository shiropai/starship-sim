// C56 — Progress audit (spec §15.4).
// Pass: docs/CHECKPOINTS.md agrees with the spec and with what CI runs:
//  * every checkpoint C01–C72 is listed exactly once (passed table or remaining table);
//  * every ✅ row names test files that exist (a 進行中 row may name none only
//    while the dispatch table (Duet.md with its archive) has a job for it that is not 已整合), start with its id, state a "Pass"
//    criterion, and are actually executed by CI (Cargo [[test]], vitest include,
//    Playwright testMatch, and the CI workflow commands);
//  * no test file exists for a checkpoint that is not marked ✅ or 待補依據 (spec §16.2);
//  * a 卡住 (blocked) row must give a reason, and may not cite the Raptor 2 347 s
//    Isp, which spec §13.3 (rev 188+) removed from C26's pass criterion.
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
// @ts-expect-error -- plain .mjs tool without type declarations
import { dispatchTable } from '../../tools/checkpoint_overview.mjs';
// @ts-expect-error -- plain .mjs tool without type declarations
import { checkSchedule, checkStatus, scheduleRows } from '../../tools/spec_lint.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));
const read = (p: string) => readFileSync(root + p, 'utf8');
const doc = read('docs/CHECKPOINTS.md');
const cargo = read('core/Cargo.toml');
const vitestCfg = read('vitest.config.ts');
const pwCfg = read('playwright.config.ts');
const ci = read('.github/workflows/ci.yml');
const TOTAL = 140; // spec rev 347 §16.9: C88–C140
const ids = Array.from({ length: TOTAL }, (_, i) => `C${String(i + 1).padStart(2, '0')}`);

interface Row { id: string; cells: string[] }
function tableRows(): Row[] {
  return doc
    .split('\n')
    .filter((l) => /^\| C\d{2,3} \|/.test(l))
    .map((l) => {
      const cells = l.split('|').slice(1, -1).map((c) => c.trim());
      return { id: cells[0], cells };
    });
}
const rows = tableRows();
const passed = rows.filter((r) => r.cells[2]?.startsWith('✅'));
// 待補依據 (spec §16.2): passed before the first principle, now waiting for a
// physical basis. 進行中 (review 8 R8-1): tests written but not yet green in
// CI on the commit, so not ticked. Both keep their tests running.
// 只報告 (supervisor ruling 15): calibration not identifiable or the prior
// ends disagree; tests keep running, never ticked.
const pendingBasis = rows.filter((r) => r.cells[2]?.startsWith('待補依據') || r.cells[2]?.startsWith('進行中') || r.cells[2]?.startsWith('只報告'));
const remaining = rows.filter((r) => r.cells[2] === '待做' || r.cells[2]?.startsWith('卡住'));
// §16.9 plan table (C88–C124): | id | priority | content | status |. A row
// leaves it for the main table once work on it starts.
const planned = rows.filter((r) => /^(P\d|—)/.test(r.cells[1] ?? '') && (r.cells[3] === '待做' || r.cells[3]?.startsWith('併入')));
// Merged ids (spec rev 347 rule 2): kept as a row whose status starts with 併入, never ticked.
const mergedMain = rows.filter((r) => !/^(P\d|—)/.test(r.cells[1] ?? '') && r.cells[2]?.startsWith('併入'));

// Dispatch table (## 派工表) of Duet.md and its archive docs/duet/ARCHIVE.md: | id | CH | content | files | pass | status | ….
interface Job { id: string; ch: string[]; status: string }
const duet: string = dispatchTable(read('Duet.md'), read('docs/duet/ARCHIVE.md'));
const jobs: Job[] = duet
  .slice(duet.indexOf('\n## 派工表'))
  .split('\n')
  .filter((l) => /^\| D-\d+ \|/.test(l))
  .map((l) => {
    const c = l.split('|').map((x) => x.trim());
    return { id: c[1], ch: c[2].match(/C\d{2,3}/g) ?? [], status: c[6] };
  });
// A 進行中 row may name no test yet only while its tests live on an open duet/
// branch: the dispatch table must hold a job for that checkpoint that is not
// 已整合 (supervisor, test-review-2026-12-19-b item 3).
function mayNameNoTest(r: Row, table: Job[]): boolean {
  return r.cells[2].startsWith('進行中') && /^—（Duet/.test(r.cells[3]) && table.some((j) => j.ch.includes(r.id) && j.status !== '已整合');
}

describe('C56 progress audit', () => {
  it('lists every checkpoint exactly once with a status', () => {
    const seen = [...passed, ...pendingBasis, ...remaining, ...planned, ...mergedMain].map((r) => r.id);
    for (const id of ids) {
      expect(seen.filter((x) => x === id).length, id).toBe(1);
    }
    expect(seen.length).toBe(TOTAL);
  });

  it('passed checkpoints have existing, CI-executed tests with a Pass criterion', () => {
    for (const r of [...passed, ...pendingBasis]) {
      const files = [...r.cells[3].matchAll(/`([^`]+)`/g)].map((m) => m[1].replace(/^tests\/checkpoints\//, ''));
      // Any test the row does name is still checked below.
      if (!mayNameNoTest(r, jobs)) expect(files.length, `${r.id} names no test`).toBeGreaterThan(0);
      expect(r.cells[4]?.length ?? 0, `${r.id} has no result`).toBeGreaterThan(0);
      for (const f of files) {
        const path = `tests/checkpoints/${f}`;
        expect(existsSync(root + path), `${r.id}: ${path} missing`).toBe(true);
        expect(f.startsWith(r.id + '_'), `${r.id}: ${f} has the wrong id`).toBe(true);
        expect(/Pass/.test(read(path)), `${r.id}: ${f} states no Pass criterion`).toBe(true);
        if (f.endsWith('.rs')) expect(cargo.includes(`../tests/checkpoints/${f}`), `${f} not in Cargo.toml`).toBe(true);
        if (f.endsWith('.test.ts')) expect(vitestCfg.includes("'tests/checkpoints/**/*.test.ts'")).toBe(true);
        if (f.endsWith('.e2e.ts')) expect(pwCfg.includes('e2e')).toBe(true);
      }
    }
  });

  it('a Duet row without a test needs an open job in Duet.md', () => {
    expect(jobs.length).toBeGreaterThan(90);
    expect(jobs.filter((j) => !j.status).map((j) => j.id)).toEqual([]);
    const row = (id: string): Row => ({ id, cells: [id, 'G', '進行中', '—（Duet D-77；測試在 duet 分支，合併後列出）', 'x'] });
    // counterexample: a row whose Duet job (here D-77, as the table has it) is 已整合
    const merged = jobs.filter((j) => j.id === 'D-77');
    expect(merged).toEqual([{ id: 'D-77', ch: ['C44'], status: '已整合' }]);
    expect(mayNameNoTest(row('C44'), merged)).toBe(false);
    expect(mayNameNoTest(row('C44'), [{ id: 'D-77', ch: ['C44'], status: '進行中' }])).toBe(true);
    expect(mayNameNoTest(row('C44'), [{ id: 'D-84', ch: ['C62'], status: '進行中' }])).toBe(false);
  });

  it('counts ticks that use unofficial or simulated data separately (spec §16.1 rule 7)', () => {
    const flaggedTicks = passed.filter((r) => r.cells[2].startsWith('✅（含非正規／模擬數據）')).map((r) => r.id);
    console.log(`C56: ✅ ${passed.length - flaggedTicks.length}, ✅（含非正規／模擬數據） ${flaggedTicks.length} (${flaggedTicks.join(', ')}), 待補依據 ${pendingBasis.length}, remaining ${remaining.length}, planned ${planned.length} of ${TOTAL}`);
    expect(passed.length + pendingBasis.length + remaining.length + planned.length + mergedMain.length).toBe(TOTAL);
  });

  it('CI runs every kind of checkpoint test', () => {
    expect(ci).toMatch(/cargo test --workspace/);
    expect(ci).toMatch(/npx vitest run/);
    expect(ci).toMatch(/npx playwright test/);
  });

  it('no test file belongs to a checkpoint not marked passed', () => {
    const passedIds = new Set([...passed, ...pendingBasis].map((r) => r.id));
    for (const f of readdirSync(root + 'tests/checkpoints')) {
      const id = f.match(/^C\d+/)?.[0] ?? f;
      if (f.startsWith('C56_')) continue; // this audit itself
      expect(passedIds.has(id), `${f} exists but ${id} is not marked ✅`).toBe(true);
    }
  });

  it('blocked rows give a reason consistent with the spec', () => {
    for (const r of remaining.filter((x) => x.cells[2].startsWith('卡住'))) {
      expect(r.cells[3]?.length ?? 0, `${r.id} blocked without reason`).toBeGreaterThan(0);
      expect(r.cells[3]).not.toMatch(/347/);
    }
    // The specific mislabel this checkpoint was created to fix.
    expect(remaining.find((r) => r.id === 'C26')?.cells[2]).not.toBe('卡住');
  });

  // Spec rev 347 §16.9 rule 3 (ruling 22): the dependency columns of §16.9
  // form a graph without cycles, and no checkpoint depends on one of lower
  // priority (P0 before P1 before P2).
  it('§16.9 dependency graph has no cycle and no priority inversion', () => {
    // Spec rev 350: every id C01..C{TOTAL} has exactly one §16.9 row (phase
    // tables, the id-first 3D table and the legacy-id table). The parser and
    // the checks (missing id, duplicate, cycle, inversion, dependency on a
    // merged row) are shared with tools/spec_lint.mjs.
    const spec = read('docs/SPEC.md');
    expect(scheduleRows(spec).length).toBe(TOTAL);
    expect(checkSchedule(spec, TOTAL)).toEqual([]);
  });

  // Spec rev 353: a row §16.9 marks 完成 must be ✅ here, 只報告 must be 只報告.
  it('CHECKPOINTS.md statuses agree with §16.9 (完成, 只報告)', () => {
    expect(checkStatus(read('docs/SPEC.md'), doc)).toEqual([]);
  });
});
