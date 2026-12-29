// Shared by the three automatic checks of docs/decisions/0010-automatic-checks.md.
// Node built-ins only: guard.yml runs this folder on its own, from the base branch.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';

/** The four jobs of .github/workflows/ci.yml (tests/lint/guard.test.ts compares the names). */
export const CI_CHECKS = [
  'cargo test (C01, C04–C11 …)',
  'vitest + typecheck + e2e (C01–C03 …)',
  'offline results regenerate (C74)',
  'CAD toolchain, pure-CAD route (C63)',
];
export const GUARD_CHECK = 'guard (protected files)';

const MAX = 1 << 29;
export const git = (cwd, ...args) => execFileSync('git', args, { cwd, encoding: 'utf8', maxBuffer: MAX, stdio: ['ignore', 'pipe', 'pipe'] });
const tryGit = (cwd, ...args) => { try { return git(cwd, ...args); } catch { return null; } };

/** Any change to these needs a review: data, reference pictures, CI and the checks CI runs. */
const ALWAYS = [
  /^data\//, /^tests\/pictures\//, /^\.github\//, /^tools\/guard\//, /determinism_hash/,
  /^(vitest|playwright)\.config\.ts$/, /^(package|tsconfig)\.json$/,
  /^tools\/(spec_lint|checkpoint_overview)\.mjs$/, /^tools\/regenerate_offline\.py$/,
  /^tools\/cad\/(validate|compare_glb|check_glb)\.mjs$/, /^tools\/models\/compare_json\.py$/,
];
const isTest = (p) => /^tests\//.test(p) || /\.(test|e2e)\.tsx?$/.test(p) || /(^|\/)([^/]*_)?tests?(_[^/]*)?(\.rs$|\/)/.test(p);
/** Added lines that switch a test off. */
const SKIPS = /#!?\[\s*(ignore|cfg_attr\([^\]]*ignore|cfg\((?!test\)))|\.(skip|only|todo|fixme|fails|skipIf|runIf)\b|\b(xit|xdescribe|xtest)\(/;
const EARLY_RETURN = /^\s*return;?\s*$/;
const CARGO_OFF = /autotests|\btest\s*=\s*false|harness|required-features|exclude|ignore/;

function patch(cwd, from, to, path) {
  const removed = [];
  const added = [];
  let n = 0;
  let inHunk = false;
  const text = git(cwd, 'diff', '-U0', '--no-renames', '--no-ext-diff', '--no-textconv', '--no-color', from, to, '--', `:(literal)${path}`);
  for (const l of text.split('\n')) {
    const h = /^@@ -(\d+)/.exec(l);
    if (h) { n = Number(h[1]); inHunk = true; } else if (!inHunk) continue;
    else if (l[0] === '-') removed.push({ n: n++, text: l.slice(1) });
    else if (l[0] === '+') added.push(l.slice(1));
  }
  // Binary file, or a change of mode only: no lines, so the blobs and modes speak.
  const raw = removed.length + added.length === 0 ? git(cwd, 'diff', '--raw', '--no-abbrev', '--no-renames', from, to, '--', `:(literal)${path}`) : '';
  return { removed, added, raw };
}

/** Status cells that start with ✅, by checkpoint. */
function ticks(cwd, rev) {
  const out = new Map();
  for (const l of (tryGit(cwd, 'show', `${rev}:docs/CHECKPOINTS.md`) ?? '').split('\n')) {
    if (!/^\| C\d{2,3} \|/.test(l)) continue;
    const c = l.split('|').slice(1, -1).map((x) => x.trim());
    const tick = c.slice(1).find((x) => x.startsWith('✅'));
    if (tick) out.set(c[0], [...(out.get(c[0]) ?? []), tick]);
  }
  return out;
}

const hash = (x) => createHash('sha256').update(JSON.stringify(x)).digest('hex');

/**
 * What `head` changes, against its merge base with `base`, that needs a review:
 * [{ key, why, print }]. `print` identifies the change itself, not its line
 * numbers, so it stays the same when main is merged in.
 */
export function protectedChanges(cwd, base, head) {
  const from = git(cwd, 'merge-base', base, head).trim();
  const paths = git(cwd, 'diff', '--name-only', '--no-renames', '-z', from, head).split('\0').filter(Boolean);
  const out = [];
  for (const path of paths) {
    const p = patch(cwd, from, head, path);
    const why = [];
    if (ALWAYS.some((r) => r.test(path))) why.push('protected file');
    if (isTest(path)) {
      if (p.removed.length) why.push(`test file loses or changes ${p.removed.length} line(s)`);
      if (p.raw && !/^:000000 /.test(p.raw)) why.push('binary or mode change in tests/');
      const isNew = tryGit(cwd, 'cat-file', '-e', `${from}:${path}`) === null;
      if (p.added.some((l) => SKIPS.test(l) || (!isNew && EARLY_RETURN.test(l)))) why.push('adds a skip, ignore or early return');
    } else if (path.endsWith('.rs')) {
      // Tests inside a source file: from the first #[cfg(test)] to the end.
      const old = (tryGit(cwd, 'show', `${from}:${path}`) ?? '').split('\n');
      const at = old.findIndex((l) => /^\s*#\[(cfg\(test\)|test\])/.test(l));
      const hit = at < 0 ? 0 : p.removed.filter((l) => l.n > at).length;
      if (hit) why.push(`tests in the source file lose or change ${hit} line(s)`);
      if (p.added.some((l) => /#\[\s*ignore|cfg_attr\([^\]]*ignore/.test(l))) why.push('adds an ignore');
    }
    if (/(^|\/)Cargo\.toml$/.test(path)) {
      if (p.removed.length) why.push('Cargo.toml loses or changes lines');
      if (p.added.some((l) => CARGO_OFF.test(l))) why.push('Cargo.toml can switch tests off');
    }
    if (/determinism_hash/.test([...p.added, ...p.removed.map((l) => l.text)].join('\n')) && !/\.md$/.test(path)) why.push('determinism_hash');
    if (why.length) out.push({ key: path, why: why.join('; '), print: hash([p.removed.map((l) => l.text), p.added, p.raw]) });
  }
  const a = ticks(cwd, from);
  const b = ticks(cwd, head);
  for (const id of [...new Set([...a.keys(), ...b.keys()])].sort()) {
    const was = a.get(id) ?? [];
    const now = b.get(id) ?? [];
    if (JSON.stringify(was) !== JSON.stringify(now)) out.push({ key: `docs/CHECKPOINTS.md ${id}`, why: `tick changes: ${was.join(' / ') || 'none'} -> ${now.join(' / ') || 'none'}`, print: hash([was, now]) });
  }
  return out;
}

/**
 * Lines `<word>：<40 hex>` in the review folders, at `head` and on the branches
 * the supervisor pushes to (supervisor-review-*, claude/*; not duet/, gemini/). A review that only mentions a commit (a returned one
 * does too) approves nothing. → [{ sha, file }]
 */
export function approvals(cwd, head, word = '放行提交') {
  const refs = git(cwd, 'for-each-ref', '--format=%(refname)', 'refs/remotes/origin/supervisor-review-*', 'refs/remotes/origin/claude/').split('\n').filter(Boolean);
  const out = [];
  for (const ref of [head, ...refs]) {
    const found = tryGit(cwd, 'grep', '-hoE', '--full-name', `^${word}：[0-9a-f]{40}$`, ref, '--', 'docs/reviews', 'docs/duet-review', 'docs/gemini-review');
    for (const l of (found ?? '').split('\n').filter(Boolean)) out.push({ sha: l.slice(-40), ref });
  }
  return out;
}

/** The protected changes of `head` that no review has passed, and notes on unusable approvals. */
export function guard(cwd, base, head) {
  const changes = protectedChanges(cwd, base, head);
  const notes = [];
  const passed = new Set();
  if (changes.length) {
    for (const { sha, ref } of approvals(cwd, head)) {
      if (tryGit(cwd, 'merge-base', '--is-ancestor', sha, head) === null) { notes.push(`${sha} (${ref}) is not part of this branch`); continue; }
      // Already in the base: an old review of merged work.
      if (tryGit(cwd, 'merge-base', '--is-ancestor', sha, base) !== null) continue;
      for (const c of protectedChanges(cwd, base, sha)) passed.add(`${c.key}\n${c.print}`);
    }
  }
  return { changes, open: changes.filter((c) => !passed.has(`${c.key}\n${c.print}`)), notes };
}

// --- GitHub -----------------------------------------------------------------

export const REPO = 'shiropai/starship-sim';
export const gh = (...args) => execFileSync('gh', ['api', ...args], { encoding: 'utf8', maxBuffer: MAX, stdio: ['ignore', 'pipe', 'pipe'] });

/** Problems with the named checks: the newest run of each must have succeeded. */
export function checkProblems(runs, names) {
  return names.flatMap((name) => {
    const last = runs.filter((r) => r.name === name).sort((a, b) => b.id - a.id)[0];
    if (!last) return [`check missing: ${name}`];
    return last.status === 'completed' && last.conclusion === 'success' ? [] : [`check not green: ${name} (${last.conclusion ?? last.status})`];
  });
}

/** Tests run and skipped, from the logs of the cargo job and the web job. */
export function testCounts(cargoLog, webLog) {
  const plain = (s) => s.replace(/\x1b\[[0-9;]*m/g, '');
  const sum = (it) => [...it].reduce((a, m) => a + Number(m[1]), 0);
  const cargo = plain(cargoLog);
  const web = plain(webLog);
  const results = [...cargo.matchAll(/test result: \w+\. (\d+) passed; \d+ failed; (\d+) ignored/g)];
  const vitest = [...web.matchAll(/^\S*\s+Tests\s+(.*\(\d+\))\s*$/gm)];
  const e2e = web.slice(web.lastIndexOf('playwright test'));
  const ran = [...e2e.matchAll(/^\S*\s+(\d+) passed \(/gm)];
  if (!results.length || vitest.length !== 1 || ran.length !== 1) throw new Error('test counts not found in the logs');
  const v = (word) => sum(vitest[0][1].matchAll(new RegExp(`(\\d+) ${word}`, 'g')));
  return {
    cargo: { run: sum(results), skipped: results.reduce((a, m) => a + Number(m[2]), 0) },
    vitest: { run: v('passed'), skipped: v('skipped') + v('todo') },
    playwright: { run: sum(ran), skipped: sum(e2e.matchAll(/^\S*\s+(\d+) (?:skipped|flaky|did not run)\s*$/gm)) },
  };
}

export function countProblems(main, head) {
  return Object.keys(main).flatMap((k) => [
    ...(head[k].run < main[k].run ? [`${k}: ${head[k].run} tests run, main has ${main[k].run}`] : []),
    ...(head[k].skipped > main[k].skipped ? [`${k}: ${head[k].skipped} skipped, main has ${main[k].skipped}`] : []),
  ]);
}
