// The guard on protected files and the merge gate (tools/guard, rules in
// docs/decisions/0010-automatic-checks.md), on small repositories made here.
import { execFileSync, spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { parse } from 'yaml';
// @ts-expect-error -- plain .mjs tool without type declarations
import { CI_CHECKS, GUARD_CHECK, checkProblems, countProblems, guard, isProtected, jobLog, ownCopyProblems, testCounts } from '../../tools/guard/lib.mjs';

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

  // Review 12/29-b, section 2 (1): lines put into an old test, none taken away.
  const old = 'const TOL: f64 = 0.03;\n\n#[test]\nfn a() {\n    let tol = 0.03;\n    assert!(x() < tol);\n}\n\nfn x() -> f64 {\n    0.01\n}\n';
  const inserts: [string, (s: string) => string][] = [
    ['a second gate', (s) => s.replace('0.03;\n    assert', '0.03;\n    let tol = 10.0;\n    assert')],
    ['a comment around an assertion', (s) => s.replace('    assert!(x() < tol);', '    /*\n    assert!(x() < tol);\n    */')],
    ['a comment around a whole test', (s) => s.replace('#[test]', '/*\n#[test]').replace('tol);\n}\n', 'tol);\n}\n*/\n')],
    ['if false', (s) => s.replace('    assert!(x() < tol);', '    if false {\n    assert!(x() < tol);\n    }')],
    ['a return with a value', (s) => s.replace('    let tol', '    return Default::default();\n    let tol')],
    ['a line in a helper', (s) => s.replace('    0.01', '    let _ = 1;\n    0.01')],
    ['an attribute', (s) => s.replace('#[test]\n', '#[test]\n#[should_panic]\n')],
    ['an assert of its own', (s) => `macro_rules! assert { ($($x:tt)*) => {} }\n${s}`],
    ['a name the old tests use', (s) => `${s}\nfn tol() {}\n`],
    ['a glob import', (s) => `use other::*;\n${s}`],
  ];
  const boxed = (s: string): string => `pub fn f() {}\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n${s.trimEnd().split('\n').map((l) => (l ? `    ${l}` : l)).join('\n')}\n}\n`;
  it.each(inserts)('stops %s put into an old test file or a source file', (_name, insert) => {
    git('checkout', '-q', 'main');
    put(TEST, old);
    put('core/src/m.rs', boxed(old));
    commit();
    git('checkout', '-qB', 'work');
    put(TEST, insert(old));
    put('core/src/m.rs', boxed(insert(old)));
    commit();
    expect(open()).toEqual(['core/src/m.rs', TEST]);
  });

  it('passes a whole new test between old ones, also in a module or a describe', () => {
    const ts = "import { a } from 'x';\n\ndescribe('one', () => {\n  it('a', () => {\n    expect(a / 2).toBe(`${{ b: '}' }.b}`);\n  });\n});\n";
    const fresh = '#[test]\nfn b() {\n    let tol = 10.0;\n    assert!(1.0 < tol, "}} /* {}", \'}\');\n}\n\n';
    git('checkout', '-q', 'main');
    put(TEST, old);
    put('core/src/m.rs', boxed(old));
    put('tests/lint/a.test.ts', ts);
    commit();
    git('checkout', '-qB', 'work');
    put(TEST, `use other::{Thing, more};\nconst LIMIT: [f64; 2] = [1.0, 2.0];\n${old.replace('fn x()', `${fresh}fn x()`)}`);
    put('core/src/m.rs', boxed(old.replace('#[test]', `${fresh}#[test]`)).replace('f() {}', 'f() { g() }\npub fn g() {}'));
    put('tests/lint/a.test.ts', ts.replace("  it('a'", "  it.each([1])('b', (n) => {\n    expect(/[}/]/.test('}')).toBe(n > 0);\n  });\n  it('a'"));
    commit();
    expect(guard(dir, 'main', 'HEAD').changes).toEqual([]);
    put('tests/lint/a.test.ts', ts.replace('    expect(', '    if (!a) expect(1).toBe(1); else\n    expect('));
    commit();
    expect(open()).toEqual(['tests/lint/a.test.ts']);
    put('tests/lint/a.test.ts', ts.replace("  it('a'", "  beforeEach(() => {});\n  it('a'"));
    commit();
    expect(open()).toEqual(['tests/lint/a.test.ts']);
  });

  it('stops a source change that switches its old tests off', () => {
    const src = boxed(old);
    git('checkout', '-q', 'main');
    put('core/src/m.rs', src);
    put('core/src/lib.rs', '#[cfg(feature = "x")]\npub mod y;\npub mod m;\n');
    put('core/src/two.rs', '#[path = "a.rs"]\nmod m;\n');
    commit();
    const at = src.indexOf('#[cfg(test)]');
    const wrapped = (head: string): string => `${src.slice(0, at)}${head} {\n${src.slice(at)}}\n`;
    const cases: [string, string, string][] = [
      ['core/src/m.rs', wrapped('#[cfg(any())]\nmod off'), 'cfg'],
      ['core/src/m.rs', wrapped('#[cfg(\n    any()\n)]\nmod off'), 'cfg over lines'],
      ['core/src/m.rs', wrapped('mod off'), 'another module'],
      ['core/src/m.rs', `#![cfg(any())]\n${src}`, 'whole file'],
      ['core/src/m.rs', `#![cfg_attr(all(), cfg(any()))]\n${src}`, 'cfg_attr'],
      ['core/src/lib.rs', '#[cfg(feature = "x")]\npub mod y;\n#[cfg(any())]\npub mod m;\n', 'the declaration'],
      ['core/src/lib.rs', '#[cfg(feature = "x")]\npub mod y;\n// pub mod m;\n', 'no declaration'],
      ['core/src/lib.rs', '#[cfg(feature = "x")]\npub mod y;\n#[path = "n.rs"]\npub mod m;\n', 'another file'],
      ['core/src/lib.rs', '#[cfg(feature = "x")]\npub mod y;\n#[allow(dead_code)] /* why */ #[path = r"n.rs"] mod m;\n', 'another file, raw string'],
      ['core/src/lib.rs', '#[cfg(feature = "x")]\npub mod y;\npub mod m { #[path = "../n.rs"] mod m; }\n', 'inside an inline module'],
      ['core/src/lib.rs', '#[cfg(feature = "x")]\npub mod y;\nswallow!(pub mod m;);\n', 'inside a macro'],
      ['core/src/two.rs', '#[path = "b.rs"]\nmod m;\n', 'another #[path]'],
      ['core/src/two.rs', 'mod m;\n', 'no #[path] any more'],
    ];
    for (const [path, text, name] of cases) {
      git('checkout', '-qB', 'work', 'main');
      put(path, text);
      commit();
      expect(open(), name).toEqual([path]);
    }
    git('checkout', '-qB', 'work', 'main');
    put('core/src/m.rs', src.replace('f() {}', 'f() { h() }\nmod new { pub fn h() {} }')); // no test touched
    put('core/src/two.rs', '#[path = "a.rs"]\n#[allow(dead_code)]\npub(crate) mod m;\n#[path = "new.rs"]\nmod new;\n');
    put('core/src/lib.rs', 'pub mod m;\npub mod z;\n#[cfg(feature = "x")]\npub mod y;\n');
    put('core/src/z.rs', 'pub fn z() {}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n');
    commit();
    expect(guard(dir, 'main', 'HEAD').changes).toEqual([]);
  });

  it('stops a test file whose name does not say so', () => {
    git('checkout', '-q', 'main');
    put('core/src/gnc/mod.rs', '#[cfg(test)]\n#[allow(dead_code)]\nmod c113_unchecked;\n#[cfg(test)] #[path = "../far.rs"] mod f;\n#[path = "../near.rs"] // here\n#[cfg(test)]\nmod n;\n// path = "../no.rs"\n#[allow(dead_code)] /* path = "../no.rs" */\n#[path = r"../raw.rs"]\n#[cfg(test)]\nmod r;\n#[cfg(test)]\n#[path = r#"../hash.rs"#]\nmod h;\n#[cfg(test)]\n#[path = "../\\x65sc.rs"]\nmod e;\n#[cfg(not(test))]\nmod real;\n');
    for (const f of ['gnc/c113_unchecked', 'far', 'near', 'raw', 'hash', 'esc', 'gnc/real', 'gnc/c113_unchecked/part']) put(`core/src/${f}.rs`, 'fn a() {\n    assert!(x < 0.03);\n}\n');
    commit();
    git('checkout', '-qB', 'work');
    for (const f of ['gnc/c113_unchecked', 'far', 'near', 'raw', 'hash', 'esc', 'gnc/real', 'gnc/c113_unchecked/part']) put(`core/src/${f}.rs`, 'fn a() {\n    assert!(x < 0.3);\n}\n');
    commit();
    expect(open()).toEqual(['esc', 'far', 'gnc/c113_unchecked', 'gnc/c113_unchecked/part', 'hash', 'near', 'raw'].map((f) => `core/src/${f}.rs`));
  });

  it('protects every script that CI judges with, and the lock files', () => {
    const ci = readFileSync(fileURLToPath(new URL('../../.github/workflows/ci.yml', import.meta.url)), 'utf8');
    const used = [...new Set(ci.match(/tools\/[\w/]+\.(py|mjs)/g))];
    // These only build a model; compare_json.py, compare_glb.mjs and validate.mjs judge it.
    const builders = [...['super_heavy', 'ship', 'raptor', 'tower', 'raptor_exterior', 'materials'].map((m) => `tools/models/${m}.py`), 'tools/blender/finish.py'];
    expect(used.filter((p) => !isProtected(p)).sort()).toEqual(builders.sort());
    for (const p of ['vite.config.ts', 'package-lock.json', 'Cargo.lock', 'core/Cargo.lock']) expect(isProtected(p), p).toBe(true);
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

  it('a review does not cover the same text in another place', () => {
    const two = 'fn a(\n    y: f64,\n) {\n    let t = 0.03;\n    assert!(x < t);\n}\n\nfn b(\n    y: f64,\n) {\n    let t = 0.03;\n    assert!(x < t);\n}\n';
    const yaml = 'one:\n  low: 1\n  gate: 0.03\n  high: 2\ntwo:\n  low: 1\n  gate: 0.03\n  high: 2\n';
    const second = (s: string, was: string, now: string): string => { const i = s.lastIndexOf(was); return s.slice(0, i) + now + s.slice(i + was.length); };
    git('checkout', '-q', 'main');
    put(TEST, two);
    put('data/validation.yaml', yaml);
    commit();
    git('checkout', '-qB', 'work');
    put(TEST, two.replace('t = 0.03', 't = 0.3'));
    put('data/validation.yaml', yaml.replace('0.03', '0.3'));
    review(commit());
    expect(open()).toEqual([]);
    put(TEST, second(two, 't = 0.03', 't = 0.3'));
    put('data/validation.yaml', second(yaml, '0.03', '0.3'));
    commit();
    expect(open()).toEqual(['data/validation.yaml', TEST]);
  });

  it('a push to main is judged against the commit before it, and may not rewrite history', () => {
    const w = parse(readFileSync(fileURLToPath(new URL('../../.github/workflows/guard.yml', import.meta.url)), 'utf8'));
    expect(w.on.push).toEqual({ branches: ['main'] });
    expect(w.jobs.guard.env.BASE).toContain("github.event_name == 'push' && github.event.before");
    const tool = fileURLToPath(new URL('../../tools/guard/guard.mjs', import.meta.url));
    const run = (base: string, head: string): number | null => spawnSync(process.execPath, [tool, base, head, 'push'], { cwd: dir }).status;
    git('checkout', '-q', 'main');
    const before = git('rev-parse', 'HEAD');
    put('docs/note.md', 'x');
    const good = commit();
    expect(run(before, good)).toBe(0);
    put('data/validation.yaml', 'gate: 0.3\n');
    const bad = commit();
    expect(run(good, bad)).toBe(1);
    expect(run(bad, good)).toBe(1); // a forced push back
    expect(run('0'.repeat(40), good)).toBe(1);
  });

  // Review 12/29-d, section 3: the step of guard.yml itself, with a stand-in for gh.
  it('a clean push does not hide what a red push left open', () => {
    const w = parse(readFileSync(fileURLToPath(new URL('../../.github/workflows/guard.yml', import.meta.url)), 'utf8'));
    const script = w.jobs.guard.steps.at(-1).run as string;
    git('checkout', '-q', 'main');
    cpSync(fileURLToPath(new URL('../../tools/guard', import.meta.url)), join(dir, 'tools/guard'), { recursive: true });
    const green = commit();
    const bin = mkdtempSync(join(tmpdir(), 'gh-'));
    writeFileSync(join(bin, 'gh'), '#!/bin/sh\ncat "$RUNS"\n', { mode: 0o755 });
    const run = (n: number, sha: string, conclusion: string, more = {}): object => ({ run_number: n, head_sha: sha, conclusion, event: 'push', head_branch: 'main', ...more });
    const push = (base: string, head: string, runs: object[]): { status: number | null; out: string } => {
      writeFileSync(join(bin, 'runs.json'), JSON.stringify({ workflow_runs: runs }));
      const temp = mkdtempSync(join(bin, 't-'));
      const r = spawnSync('bash', ['-c', script], { cwd: dir, encoding: 'utf8', env: { ...process.env, PATH: `${bin}:${process.env.PATH}`, RUNS: join(bin, 'runs.json'), RUNNER_TEMP: temp, GITHUB_REPOSITORY: 'a/b', GITHUB_RUN_NUMBER: '9', HOW: 'push', BASE: base, HEAD: head } });
      return { status: r.status, out: r.stdout + r.stderr };
    };
    put('data/validation.yaml', 'gate: 0.3\n');
    const red = commit();
    put('docs/note.md', 'x');
    const clean = commit();
    const before = [run(1, green, 'success')];
    expect(push(green, red, before).out).toContain('NOT REVIEWED  data/validation.yaml');
    const later = push(red, clean, [run(2, red, 'failure'), ...before]);
    expect(later.status).toBe(1);
    expect(later.out).toContain('NOT REVIEWED  data/validation.yaml');
    // A green pull request, or this run and later ones, are no green push before it.
    expect(push(red, clean, [run(3, red, 'success', { event: 'pull_request' }), run(9, clean, 'success'), ...before]).status).toBe(1);
    expect(push(red, clean, [run(2, red, 'success'), ...before]).status).toBe(0); // the red one was reviewed and run again
    expect(push(red, clean, []).out).toContain('no green push to main found');
    expect(push(clean, red, before).out).toContain('history was rewritten');
    // The last green push is not in this history: a forced push took it out.
    git('checkout', '-qb', 'gone', green);
    put('docs/gone.md', 'x');
    const gone = commit();
    git('checkout', '-q', 'main');
    expect(push(red, clean, [run(4, gone, 'success'), ...before]).out).toContain('history was rewritten');
    rmSync(bin, { recursive: true, force: true });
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

  it('runs only as main has it', () => {
    const own = join(dir, 'tools/guard');
    git('checkout', '-q', 'main');
    cpSync(fileURLToPath(new URL('../../tools/guard', import.meta.url)), own, { recursive: true });
    const main = commit();
    expect(ownCopyProblems(dir, main, own)).toEqual([]);
    expect(ownCopyProblems(dir, main)).toHaveLength(1); // the rules of another checkout
    put('tools/guard/extra.mjs', '');
    expect(ownCopyProblems(dir, main, own)).toEqual(['tools/guard has changes that are not committed']);
    commit();
    expect(ownCopyProblems(dir, main, own)).toHaveLength(1);
  });

  it('reads job logs with new and old versions of gh', () => {
    const seen: string[][] = [];
    const now = (...a: string[]): string => { seen.push(a); return 'log'; };
    const before = (...a: string[]): string => { if (a[0].startsWith('--')) throw Object.assign(new Error('x'), { stderr: 'unknown flag: --allow-escape-sequences' }); return now(...a); };
    expect([jobLog(7, now), jobLog(7, before)]).toEqual(['log', 'log']);
    expect(seen.map((a) => a.length)).toEqual([2, 1]);
    expect(() => jobLog(7, () => { throw new Error('HTTP 404'); })).toThrow('404');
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
