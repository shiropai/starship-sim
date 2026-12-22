// C73 — First principle, rule 5 (spec §16.1, §16.3).
// Pass: every value object in the data files carries kind: physical|numerical;
// no physical quantity is marked design (0 violations: each one was given a
// basis or turned unverified, and the checkpoints using it are 待補依據);
// the simulator code (core/src, web/src) never reads an unverified value's
// `placeholder`, and only tests of checkpoints not yet ticked (待補依據 or
// 進行中) do; the list of values
// backed only by secondary sources is current (data/reports/secondary_only.json,
// quoted by C62).
// Review 4: calibrated/derived values resting on an unverified input name
// their pending checkpoints, which must be 待補依據; every float literal in the
// physics code (core/src) is listed in data/code_constants.yaml with its basis,
// and a literal marked pending belongs to a checkpoint that is not ✅.
// D-87 (supervisor D-32 and D-65 reviews): every data/*.yaml that holds
// parameters (a mapping with a `value` key, the auditor's value object) is
// listed in DATA_FILES, so no parameter file escapes the audits; and the
// literal scan skips files compiled only through `#[cfg(test)] mod x;`
// (directly or under such a module), which are test data, without relying
// on a `#[cfg(test)]` marker at the top of the file.
import { auditDataFile, DATA_FILES } from '../support/data_audit';
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';
import { auditParams } from '../../web/src/data/audit';

const root = fileURLToPath(new URL('../../', import.meta.url));
// D-99 (supervisor round 7 follow-up 9): aero_analogs added, so the audits
// below cover every parameter file of DATA_FILES (checked in the next test).
const FILES = ['vehicle', 'entry', 'ascent', 'tower', 'sensors', 'fluid_properties', 'aero_analogs', 'earth'];

// D-07: a checkpoint id is "C" followed by all its digits (C02, C73, C102, C130).
// Before D-07 the id was f.slice(0, 3) and the CHECKPOINTS.md rows were matched
// with /^\| C\d\d \|/, so C102_x.rs was looked up as C10 and statusOf('C104')
// was always empty.
function checkpointId(file: string): string {
  return file.match(/^C\d+/)?.[0] ?? '';
}

function checkpointStatus(log: string): Map<string, string> {
  const m = new Map<string, string>();
  for (const l of log.split('\n')) if (/^\| C\d+ \|/.test(l) && !m.has(l.split('|')[1].trim())) m.set(l.split('|')[1].trim(), l.split('|')[3].trim());
  return m;
}

function pendingCheckpoints(log: string): Set<string> {
  return new Set(log.split('\n').filter((l) => /^\| C\d+ \|/.test(l)).filter((l) => /^(待補依據|進行中)/.test(l.split('|')[3].trim())).map((l) => l.split('|')[1].trim()));
}

it('C73 no physical quantity without a basis, kind on every value', () => {
  for (const f of FILES) {
    const r = auditDataFile(f);
    expect(r.errors, f).toEqual([]);
    expect(r.violations, f).toEqual([]);
    console.log(`C73: ${f}.yaml ${JSON.stringify(r.counts)}`);
  }
  // The auditor must catch the violation it exists for.
  const bad = { sources: {}, x: { value: 1, unit: 'kg', status: 'design', kind: 'physical' } };
  expect(auditParams(bad).violations.length).toBe(1);
  const noKind = { sources: {}, x: { value: 1, unit: 'kg', status: 'design' } };
  expect(auditParams(noKind).errors.length).toBeGreaterThan(0);
  const analogNoRef = { sources: { A: { url: 'https://example.org' } }, x: { value: 1, unit: '1', status: 'analog', kind: 'physical', sources: ['A'] } };
  expect(auditParams(analogNoRef).errors.length).toBeGreaterThan(0);
});

it('C73 FILES covers every parameter file, aero_analogs included (D-99)', () => {
  expect([...FILES].sort()).toEqual([...DATA_FILES].sort());
  expect(FILES).toContain('aero_analogs');
  // Counterexample: the list before D-99 left aero_analogs out of the audit.
  const before = FILES.filter((f) => f !== 'aero_analogs');
  expect(DATA_FILES.filter((f) => !before.includes(f))).toEqual(['aero_analogs']);
  // Counterexample: a value in aero_analogs.yaml without a basis is caught by
  // the same audit the loop above runs (a design physical value, as in the
  // auditor check above, put into a copy of the file's x38 block).
  const doc = parse(readFileSync(`${root}data/aero_analogs.yaml`, 'utf8')) as Record<string, unknown>;
  const broken = { ...doc, d99_counterexample: { value: 1.5, unit: '1', status: 'design', kind: 'physical' } };
  expect(auditParams(broken).violations.length).toBeGreaterThan(auditParams(doc).violations.length);
});

const walk = (d: string): string[] =>
  readdirSync(d).flatMap((n) => {
    const p = `${d}/${n}`;
    if (n === 'node_modules' || n === 'pkg') return [];
    return statSync(p).isDirectory() ? walk(p) : [p];
  });

it('C73 placeholders are read only by tests of not-yet-ticked checkpoints (待補依據, 進行中)', () => {
  // bench: timing-only performance harness (C48); its numbers are never shown as physics.
  const allowed = new Set([`${root}web/src/data/audit.ts`, `${root}web/src/bench/main.ts`]);
  for (const f of [...walk(`${root}core/src`), ...walk(`${root}web/src`)]) {
    if (allowed.has(f) || !/\.(rs|ts|tsx)$/.test(f)) continue;
    expect(readFileSync(f, 'utf8').includes('placeholder'), `${f} reads placeholders`).toBe(false);
  }
  const log = readFileSync(`${root}docs/CHECKPOINTS.md`, 'utf8');
  const pending = pendingCheckpoints(log);
  for (const f of readdirSync(`${root}tests/checkpoints`)) {
    if (f.startsWith('C73_') || f.startsWith('C03_')) continue;
    if (readFileSync(`${root}tests/checkpoints/${f}`, 'utf8').includes('placeholder'))
      expect(pending.has(checkpointId(f)), `${f} reads placeholders but ${checkpointId(f)} is not 待補依據`).toBe(true);
  }
});

it('C73 secondary-only list is current', () => {
  // C94: all data files, not only vehicle.yaml; a cited-but-unread primary counts as secondary.
  const paths = FILES.flatMap((f) => auditDataFile(f).secondaryOnly.map((p) => `${f}.yaml:${p}`));
  const r = { secondaryOnly: paths };
  const out = `${root}data/reports/secondary_only.json`;
  const text = JSON.stringify({ note: 'Sourced values whose every source is secondary or a cited primary not yet read, in every data file (C73, C94; C62 fails on displayed values in this list).', paths: r.secondaryOnly }, null, 1) + '\n';
  // Review 4 R4-4: a missing file fails; only an explicit update writes it.
  if (process.env.UPDATE_SECONDARY_LIST) writeFileSync(out, text);
  expect(existsSync(out), 'data/reports/secondary_only.json missing (run with UPDATE_SECONDARY_LIST=1)').toBe(true);
  expect(readFileSync(out, 'utf8')).toBe(text);
  console.log(`C73: ${r.secondaryOnly.length} values backed only by secondary sources`);
});

const statusOf = (() => {
  const log = readFileSync(`${root}docs/CHECKPOINTS.md`, 'utf8');
  const m = checkpointStatus(log);
  return (id: string) => m.get(id) ?? '';
})();

it('C73 values resting on unverified inputs block only 待補依據 checkpoints', () => {
  for (const f of FILES) {
    for (const e of auditDataFile(f).restsOnUnverified) {
      expect(e.pending.length, e.path).toBeGreaterThan(0);
      for (const c of e.pending) expect(statusOf(c).startsWith('待補依據'), `${e.path}: ${c} must be 待補依據`).toBe(true);
      console.log(`C73: ${e.path} rests on ${e.inputs.join(', ')} → ${e.pending.join(', ')} 待補依據`);
    }
  }
});

it('C73 every float literal in the physics code is listed with its basis', () => {
  const cc = parse(readFileSync(`${root}data/code_constants.yaml`, 'utf8'));
  const skip = /nrlmsise00\/data\.rs$|_tables\.rs$|chamber_gamma\.rs$|\/math\.rs$/;
  const sources = new Map(walk(`${root}core/src`).filter((f) => f.endsWith('.rs')).map((f) => [f.slice(root.length), readFileSync(f, 'utf8')]));
  const found = scanLiterals(sources, (rel) => skip.test(rel) || Boolean(cc.whole_file[rel]));
  const listed: Record<string, Record<string, number>> = {};
  let pending = 0;
  for (const [file, lits] of Object.entries(cc.literals as Record<string, Record<string, { count: number; kind: string; checkpoint?: string }>>)) {
    for (const [v, e] of Object.entries(lits)) {
      (listed[file] ??= {})[v] = e.count;
      expect(['math', 'unit', 'numerical', 'sourced', 'analog', 'pending']).toContain(e.kind);
      if (e.kind === 'analog') expect((e as { ref?: string }).ref, `${file} ${v}: analog constant needs ref`).toBeTruthy();
      if (e.kind === 'pending') {
        pending++;
        expect(e.checkpoint && !statusOf(e.checkpoint).startsWith('✅'), `${file} ${v}: pending constant needs a checkpoint that is not ✅`).toBe(true);
      }
    }
  }
  expect(found).toEqual(listed);
  for (const m of (cc.manual ?? []) as { file: string; pattern: string; kind: string; checkpoint?: string }[]) {
    expect(readFileSync(`${root}${m.file}`, 'utf8').includes(m.pattern), `${m.file}: ${m.pattern} no longer present; update code_constants.yaml`).toBe(true);
    if (m.kind === 'pending') {
      pending++;
      expect(m.checkpoint && !statusOf(m.checkpoint).startsWith('✅'), `${m.file} ${m.pattern}`).toBe(true);
    }
  }
  console.log(`C73: ${Object.values(found).reduce((a, d) => a + Object.keys(d).length, 0)} distinct literals in ${Object.keys(found).length} files, ${pending} pending a physical basis`);
});

it('C73 reads three-digit checkpoint ids in full (D-07)', () => {
  expect(checkpointId('C102_x.rs')).toBe('C102');
  expect(checkpointId('C102_x.rs')).not.toBe('C10');
  expect(checkpointId('C10_x.rs')).toBe('C10');
  expect(checkpointId('C03_x.test.ts')).toBe('C03');
  expect(checkpointId('README.md')).toBe('');
  // The old reading, kept here only as the broken implementation this test must reject.
  const oldId = (f: string) => f.slice(0, 3);
  expect(oldId('C102_x.rs')).not.toBe(checkpointId('C102_x.rs'));
  // A pending three-digit row counts; a pending C10 row does not answer for C102 and the reverse.
  const sample = '| C10 | a | 進行中 | t | n |\n| C102 | b | ✅ | t | n |\n| C104 | c | 待補依據 | t | n |\n';
  expect(pendingCheckpoints(sample)).toEqual(new Set(['C10', 'C104']));
  expect(pendingCheckpoints(sample).has(checkpointId('C102_x.rs'))).toBe(false);
  expect(checkpointStatus(sample).get('C102')).toBe('✅');
  // On the real log the two-digit rows read exactly as before D-07.
  const log = readFileSync(`${root}docs/CHECKPOINTS.md`, 'utf8');
  const oldPending = new Set(log.split('\n').filter((l) => /^\| C\d\d \|/.test(l)).filter((l) => /^(待補依據|進行中)/.test(l.split('|')[3].trim())).map((l) => l.split('|')[1].trim()));
  expect(new Set([...pendingCheckpoints(log)].filter((k) => /^C\d\d$/.test(k)))).toEqual(oldPending);
  const oldStatus = new Map<string, string>();
  for (const l of log.split('\n')) if (/^\| C\d\d \|/.test(l) && !oldStatus.has(l.split('|')[1].trim())) oldStatus.set(l.split('|')[1].trim(), l.split('|')[3].trim());
  expect(new Map([...checkpointStatus(log)].filter(([k]) => /^C\d\d$/.test(k)))).toEqual(oldStatus);
  expect(statusOf('C104')).not.toBe('');
  for (const f of readdirSync(`${root}tests/checkpoints`)) if (/^C\d\d_/.test(f)) expect(checkpointId(f), f).toBe(oldId(f));
});

// ---- D-87: parameter files and test-only modules ---------------------------

/** True if the document holds at least one value object (a mapping with a `value` key, as web/src/data/audit.ts reads it). */
function holdsParameters(node: unknown): boolean {
  if (Array.isArray(node)) return node.some(holdsParameters);
  if (node === null || typeof node !== 'object') return false;
  return 'value' in node || Object.values(node).some(holdsParameters);
}

/** data/*.yaml files that hold parameters but are missing from `listed`, and listed names with no file. */
function dataFilesGaps(docs: Map<string, unknown>, listed: string[]): { unlisted: string[]; missing: string[] } {
  const params = [...docs].filter(([, d]) => holdsParameters(d)).map(([n]) => n);
  return { unlisted: params.filter((n) => !listed.includes(n)).sort(), missing: listed.filter((n) => !docs.has(n)).sort() };
}

/**
 * core/src files compiled only for tests: every `mod x;` that names the file
 * carries #[cfg(test)], or sits in a file that is itself test-only. Paths
 * follow Rust's module rules (x.rs or x/mod.rs next to lib.rs or mod.rs,
 * under foo/ for foo.rs); a `#[path]` attribute or `cfg(any(test, ..))` is not
 * treated as test-only, so such a file stays scanned.
 */
function testOnlyFiles(sources: Map<string, string>): Set<string> {
  const decls = new Map<string, { from: string; test: boolean }[]>();
  const re = /((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;/g;
  for (const [rel, text] of sources) {
    const code = text.replace(/\/\/[^\n]*/g, '');
    const base = rel.split('/').pop() ?? '';
    const dir = ['lib.rs', 'mod.rs', 'main.rs'].includes(base) ? rel.slice(0, rel.length - base.length - 1) : rel.slice(0, -3);
    for (const m of code.matchAll(re)) {
      if (/#\[path\b/.test(m[1])) continue;
      const test = /#\[cfg\(test\)\]/.test(m[1]);
      for (const target of [`${dir}/${m[2]}.rs`, `${dir}/${m[2]}/mod.rs`])
        if (sources.has(target)) (decls.get(target) ?? decls.set(target, []).get(target)!).push({ from: rel, test });
    }
  }
  const out = new Set<string>();
  for (let changed = true; changed; ) {
    changed = false;
    for (const [target, ds] of decls)
      if (!out.has(target) && ds.every((d) => d.test || out.has(d.from))) {
        out.add(target);
        changed = true;
      }
  }
  return out;
}

const LITERAL = /(?<![\w.])(\d[\d_]*\.\d+(?:[eE][-+]?\d+)?|\d[\d_]*[eE][-+]?\d+)(?![\w.])/g;

/** Float literals per file (count per literal), before the first #[cfg(test)], skipping test-only files and `skip`. */
function scanLiterals(sources: Map<string, string>, skip: (rel: string) => boolean): Record<string, Record<string, number>> {
  const testOnly = testOnlyFiles(sources);
  const found: Record<string, Record<string, number>> = {};
  for (const [rel, text] of sources) {
    if (skip(rel) || testOnly.has(rel)) continue;
    const src = text.split('#[cfg(test)]')[0].replace(/\/\/[^\n]*/g, '').replace(/"[^"\n]*"/g, '""');
    for (const m of src.matchAll(LITERAL)) {
      if (['0.0', '0.5', '1.0', '2.0'].includes(m[1])) continue;
      (found[rel] ??= {})[m[1]] = (found[rel][m[1]] ?? 0) + 1;
    }
  }
  return found;
}

it('C73 every data/*.yaml that holds parameters is listed in DATA_FILES (D-87)', () => {
  const docs = new Map(
    readdirSync(`${root}data`)
      .filter((n) => n.endsWith('.yaml'))
      .map((n) => [n.slice(0, -5), parse(readFileSync(`${root}data/${n}`, 'utf8'))] as [string, unknown]),
  );
  expect(dataFilesGaps(docs, DATA_FILES)).toEqual({ unlisted: [], missing: [] });
  // The files without value objects are the registries, not parameter files.
  const others = [...docs.keys()].filter((n) => !DATA_FILES.includes(n)).sort();
  for (const n of others) expect(holdsParameters(docs.get(n)), n).toBe(false);
  console.log(`C73: DATA_FILES ${DATA_FILES.length} parameter files; not parameter files: ${others.join(', ')}`);
  // Counterexamples: dropping a listed file, or a new yaml with a value object, fails.
  expect(dataFilesGaps(docs, DATA_FILES.filter((n) => n !== 'tower')).unlisted).toEqual(['tower']);
  const extra = new Map(docs).set('new_params', { x: { value: 1, unit: 'kg', status: 'sourced', kind: 'physical' } });
  expect(dataFilesGaps(extra, DATA_FILES).unlisted).toEqual(['new_params']);
  // Nested value objects count; a file with none does not; a listed name with no file is reported.
  expect(holdsParameters({ a: [{ b: { value: null, unit: 'm' } }] })).toBe(true);
  expect(holdsParameters({ gates: { g: { spec: 1, actual: 2 } } })).toBe(false);
  expect(dataFilesGaps(docs, [...DATA_FILES, 'gone']).missing).toEqual(['gone']);
});

it('C73 literal scan skips modules compiled only for tests (D-87)', () => {
  const sources = new Map(walk(`${root}core/src`).filter((f) => f.endsWith('.rs')).map((f) => [f.slice(root.length), readFileSync(f, 'utf8')]));
  const testOnly = [...testOnlyFiles(sources)].sort();
  console.log(`C73: test-only modules skipped by the literal scan: ${testOnly.join(', ')}`);
  // The D-65 to D-69 test modules are recognised.
  for (const f of ['core/src/math_tests_c113.rs', 'core/src/thermo/tests_c113.rs', 'core/src/fluid/tests_c113.rs', 'core/src/tower/tests_c113.rs', 'core/src/vehicle/tests_c113.rs'])
    expect(testOnly, f).toContain(f);
  // D-99: the header markers D-65 to D-69 put in these files are gone; the mod
  // rule alone keeps them out of the scan. Counterexample: without that rule
  // (the whole file read, as before D-87) their test literals are caught.
  const c113 = ['core/src/math_tests_c113.rs', 'core/src/thermo/tests_c113.rs', 'core/src/fluid/tests_c113.rs', 'core/src/tower/tests_c113.rs', 'core/src/vehicle/tests_c113.rs'];
  for (const f of c113) expect(sources.get(f)!.includes('#[cfg(test)]'), `${f} still has a #[cfg(test)] marker`).toBe(false);
  const unskipped = c113.reduce((n, f) => n + [...sources.get(f)!.replace(/\/\/[^\n]*/g, '').replace(/"[^"\n]*"/g, '""').matchAll(LITERAL)].filter((m) => !['0.0', '0.5', '1.0', '2.0'].includes(m[1])).length, 0);
  expect(unskipped, 'the tests_c113 files hold no float literals, so the counterexample proves nothing').toBeGreaterThan(0);
  const found = scanLiterals(sources, () => false);
  for (const f of c113) expect(found[f], `${f} scanned`).toBeUndefined();
  // No production module is: every test-only file is named in a #[cfg(test)] mod line.
  for (const f of testOnly) expect(/tests?_|_tests?\b/.test(f), `${f} treated as test-only`).toBe(true);
  // Counterexample set: lib.rs declares a test module and a production module;
  // neither file has a #[cfg(test)] marker of its own.
  const fake = new Map([
    ['core/src/lib.rs', 'pub mod prod;\n#[cfg(test)]\nmod t;\n// #[cfg(test)] mod prod_in_comment;\n'],
    ['core/src/prod.rs', 'pub fn f() -> f64 { 4.25 }\n#[cfg(any(test, feature = "x"))] mod maybe;\n'],
    ['core/src/prod/maybe.rs', 'pub const M: f64 = 6.5;\n'],
    ['core/src/prod_in_comment.rs', 'pub const C: f64 = 7.5;\n'],
    ['core/src/t.rs', 'const T: f64 = 3.75;\nmod inner;\n'],
    ['core/src/t/inner.rs', 'const I: f64 = 9.125;\n'],
    ['core/src/sub/mod.rs', 'pub fn g() -> f64 { 5.5 }\n#[cfg(test)] mod tests_x;\n'],
    ['core/src/sub/tests_x.rs', 'const X: f64 = 8.25;\n'],
  ]);
  expect([...testOnlyFiles(fake)].sort()).toEqual(['core/src/sub/tests_x.rs', 'core/src/t.rs', 'core/src/t/inner.rs']);
  const got = scanLiterals(fake, () => false);
  // Test-only literals are not caught; production ones still are (including a
  // file whose only `mod` line is commented out, and a cfg(any(test, ..)) module).
  expect(got).toEqual({ 'core/src/prod.rs': { '4.25': 1 }, 'core/src/prod/maybe.rs': { '6.5': 1 }, 'core/src/prod_in_comment.rs': { '7.5': 1 }, 'core/src/sub/mod.rs': { '5.5': 1 } });
  // The scan before D-87 (no test-only skip) caught the test modules' literals:
  // that is the false positive this rule removes.
  const before: Record<string, Record<string, number>> = {};
  for (const [rel, text] of fake)
    for (const m of text.split('#[cfg(test)]')[0].matchAll(LITERAL)) (before[rel] ??= {})[m[1]] = (before[rel][m[1]] ?? 0) + 1;
  expect(before['core/src/t.rs']).toEqual({ '3.75': 1 });
  expect(before['core/src/sub/tests_x.rs']).toEqual({ '8.25': 1 });
});
