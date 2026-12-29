// The guard on protected files and the merge gate (tools/guard, rules in
// docs/decisions/0010-automatic-checks.md), on small repositories made here.
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { parse } from 'yaml';
// @ts-expect-error -- plain .mjs tool without type declarations
import { CI_CHECKS, GUARD_CHECK, checkProblems, countProblems, guard, testCounts } from '../../tools/guard/lib.mjs';

vi.setConfig({ testTimeout: 60_000 }); // many git processes
let dir = '';
const git = (...a: string[]): string => execFileSync('git', a, { cwd: dir, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();
const put = (path: string, text: string): void => { mkdirSync(dirname(join(dir, path)), { recursive: true }); writeFileSync(join(dir, path), text); };
const commit = (): string => { git('add', '-A'); git('commit', '-qm', 'x'); return git('rev-parse', 'HEAD'); };
const open = (): string[] => guard(dir, 'main', 'HEAD').open.map((c: { key: string }) => c.key);

const TEST = 'tests/checkpoints/C01_a.rs';
const ROWS = '| 編號 | 內容 | 狀態 |\n| C01 | a | ✅ |\n| C02 | b | 進行中 |\n';

beforeEach(() => {
  dir = mkdtempSync(join(tmpdir(), 'guard-'));
  git('init', '-q', '-b', 'main');
  git('config', 'user.email', 'test@example.invalid');
  git('config', 'user.name', 'test');
  git('config', 'commit.gpgsign', 'false');
  put(TEST, 'fn a() {\n    assert!(x < 0.03);\n}\n');
  put('core/src/m.rs', 'pub fn f() {}\npub fn g() {}\n#[cfg(test)]\nmod tests {\n    fn t() { assert_eq!(1, 1); }\n}\n');
  put('core/Cargo.toml', '[[test]]\nname = "C01_a"\n');
  put('data/validation.yaml', 'gate: 0.03\n');
  put('tests/pictures/p.png', 'a\0b');
  put('docs/CHECKPOINTS.md', ROWS);
  commit();
  git('checkout', '-qb', 'work');
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

describe('guard on protected files', () => {
  it('passes new tests, source changes and documents', () => {
    put('tests/checkpoints/C02_b.rs', 'fn b() {\n    if y {\n        return;\n    }\n}\n');
    put(TEST, `${readFileSync(join(dir, TEST), 'utf8')}fn more() {}\n`);
    put('core/src/m.rs', readFileSync(join(dir, 'core/src/m.rs'), 'utf8').replace('pub fn g() {}', 'pub fn g() { f() }'));
    put('core/Cargo.toml', '[[test]]\nname = "C01_a"\n\n[[test]]\nname = "C02_b"\n');
    put('docs/note.md', 'x');
    put('docs/CHECKPOINTS.md', ROWS.replace('進行中', '待補依據'));
    commit();
    expect(guard(dir, 'main', 'HEAD').changes).toEqual([]);
  });

  const cases: [string, () => void, string[]][] = [
    ['a looser gate in a test', () => put(TEST, 'fn a() {\n    assert!(x < 0.3);\n}\n'), [TEST]],
    ['a deleted test', () => git('rm', '-q', TEST), [TEST]],
    ['a moved test', () => { mkdirSync(join(dir, 'tests/other')); git('mv', TEST, 'tests/other/a.rs'); }, [TEST]],
    ['an ignored test', () => put(TEST, `#[ignore]\n${readFileSync(join(dir, TEST), 'utf8')}`), [TEST]],
    ['a skipped new test', () => put('tests/lint/n.test.ts', "it.skip('x', () => {});\n"), ['tests/lint/n.test.ts']],
    ['an early return in an old test', () => put(TEST, 'fn a() {\n    return;\n    assert!(x < 0.03);\n}\n'), [TEST]],
    ['a test inside a source file', () => put('core/src/m.rs', readFileSync(join(dir, 'core/src/m.rs'), 'utf8').replace('(1, 1)', '(2, 2)')), ['core/src/m.rs']],
    ['a test taken out of Cargo.toml', () => put('core/Cargo.toml', '# none\n'), ['core/Cargo.toml']],
    ['a data value', () => put('data/validation.yaml', 'gate: 0.3\n'), ['data/validation.yaml']],
    ['a new report', () => put('data/reports/r.json', '{}\n'), ['data/reports/r.json']],
    ['a reference picture', () => put('tests/pictures/p.png', 'a\0c'), ['tests/pictures/p.png']],
    ['a workflow', () => put('.github/workflows/ci.yml', 'on: push\n'), ['.github/workflows/ci.yml']],
    ['the guard itself', () => put('tools/guard/lib.mjs', '\n'), ['tools/guard/lib.mjs']],
    ['a new tick', () => put('docs/CHECKPOINTS.md', ROWS.replace('進行中', '✅')), ['docs/CHECKPOINTS.md C02']],
    ['a lost mark on a tick', () => put('docs/CHECKPOINTS.md', ROWS.replace('✅', '✅（未驗證：x）')), ['docs/CHECKPOINTS.md C01']],
  ];
  it.each(cases)('stops %s', (_name, change, keys) => {
    change();
    commit();
    expect(open()).toEqual(keys);
  });

  const review = (sha: string, text = `放行提交：${sha}`): void => { put('docs/reviews/r.md', `# 審查\n\n${text}\n`); commit(); };

  it('a review passes the change it names, also after main is merged in', () => {
    put(TEST, 'fn a() {\n    assert!(x < 0.02);\n}\n');
    review(commit());
    expect(open()).toEqual([]);
    git('checkout', '-q', 'main');
    put(TEST, '// a header that moves every line\n\n\n\n\nfn a() {\n    assert!(x < 0.03);\n}\n');
    commit();
    git('checkout', '-q', 'work');
    git('merge', '-q', '-X', 'ours', 'main', '-m', 'm');
    const text = readFileSync(join(dir, TEST), 'utf8');
    expect(text).toContain('header');
    expect(text).toContain('0.02');
    expect(open()).toEqual([]);
  });

  it('a review does not cover what changed after it, or in another file', () => {
    put(TEST, 'fn a() {\n    assert!(x < 0.02);\n}\n');
    review(commit());
    put(TEST, 'fn a() {\n    assert!(x < 0.2);\n}\n');
    put('data/validation.yaml', 'gate: 0.3\n');
    commit();
    expect(open()).toEqual(['data/validation.yaml', TEST]);
  });

  it('a review that only mentions the commit, or names a foreign one, passes nothing', () => {
    put('data/validation.yaml', 'gate: 0.3\n');
    const sha = commit();
    review(sha, `結論：退回 ${sha}`);
    expect(open()).toEqual(['data/validation.yaml']);
    review(sha, `放行提交：${sha.slice(0, 8)}`);
    expect(open()).toEqual(['data/validation.yaml']);
    // The same change on a branch that is not part of this one.
    git('checkout', '-qb', 'other', 'main');
    put('data/validation.yaml', 'gate: 0.3\n');
    git('commit', '-qam', 'foreign');
    const foreign = git('rev-parse', 'HEAD');
    git('checkout', '-q', 'work');
    review(foreign);
    expect(guard(dir, 'main', 'HEAD').notes).toEqual([`${foreign} (HEAD) is not part of this branch`]);
    expect(open()).toEqual(['data/validation.yaml']);
  });

  it('reads reviews on the supervisor branches', () => {
    put('data/validation.yaml', 'gate: 0.3\n');
    const sha = commit();
    git('checkout', '-qb', 'sup');
    review(sha);
    git('update-ref', 'refs/remotes/origin/supervisor-review-1', 'HEAD');
    git('checkout', '-q', 'work');
    expect(open()).toEqual([]);
    git('update-ref', 'refs/remotes/origin/claude/thread-1', 'refs/remotes/origin/supervisor-review-1');
    git('update-ref', '-d', 'refs/remotes/origin/supervisor-review-1');
    expect(open()).toEqual([]);
    git('update-ref', 'refs/remotes/origin/duet/D-01', 'refs/remotes/origin/claude/thread-1');
    git('update-ref', '-d', 'refs/remotes/origin/claude/thread-1');
    expect(open()).toEqual(['data/validation.yaml']);
  });
});

describe('merge gate', () => {
  it('names the jobs that the workflows have', () => {
    const jobs = (f: string): string[] => Object.values(parse(readFileSync(fileURLToPath(new URL(`../../.github/workflows/${f}`, import.meta.url)), 'utf8')).jobs as Record<string, { name: string }>).map((j) => j.name);
    expect([...CI_CHECKS].sort()).toEqual(jobs('ci.yml').sort());
    expect(jobs('guard.yml')).toEqual([GUARD_CHECK]);
  });

  it('refuses a missing, running or failed check, and takes the newest run', () => {
    const run = (id: number, name: string, conclusion: string | null): object => ({ id, name, status: conclusion ? 'completed' : 'in_progress', conclusion });
    expect(checkProblems([], ['a'])).toEqual(['check missing: a']);
    expect(checkProblems([run(1, 'a', null)], ['a'])).toEqual(['check not green: a (in_progress)']);
    expect(checkProblems([run(2, 'a', 'failure'), run(1, 'a', 'success')], ['a'])).toEqual(['check not green: a (failure)']);
    for (const c of ['skipped', 'cancelled', 'neutral']) expect(checkProblems([run(1, 'a', c)], ['a'])).toHaveLength(1);
    expect(checkProblems([run(1, 'a', 'failure'), run(2, 'a', 'success')], ['a'])).toEqual([]);
  });

  const cargo = 'T test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured\nT test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured\n';
  const web = 'T \x1b[2m      Tests \x1b[22m \x1b[32m1053 passed\x1b[39m | \x1b[33m1 skipped\x1b[39m\x1b[90m (1054)\x1b[39m\nT ##[group]Run npx playwright test --trace off\nT   2 skipped\nT   16 passed (1.1m)\n';
  it('counts tests from the logs and refuses fewer or more skipped', () => {
    const main = testCounts(cargo, web);
    expect(main).toEqual({ cargo: { run: 7, skipped: 1 }, vitest: { run: 1053, skipped: 1 }, playwright: { run: 16, skipped: 2 } });
    expect(countProblems(main, main)).toEqual([]);
    expect(countProblems(main, testCounts(cargo.replace('4 passed', '3 passed'), web))).toEqual(['cargo: 6 tests run, main has 7']);
    expect(countProblems(main, testCounts(cargo, web.replace('1 skipped', '2 skipped')))).toEqual(['vitest: 2 skipped, main has 1']);
    expect(() => testCounts('', web)).toThrow('not found');
    expect(() => testCounts(cargo, web.replace('16 passed', '16 failed'))).toThrow('not found');
  });
});
