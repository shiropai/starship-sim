// C129 — coverage check over the invalid-test fixes (Duet D-102; supervisor
// test-review-2026-12-18-b, spec §16.9 C129 "每個測試能因壞物理失敗").
// Scope: the test files the external audit (docs/reviews/external-audit-
// 2026-12-05.md §4.2 items 1-3 and 5) names for the checkpoints in the C129
// row: circular checks (C20, C61), one-line formula self-checks (C16, C17,
// C24, C57, C76, C80, C81), zero assertions or snapshot only (C17, C28, C45,
// the four C75 files), the static-DOM E2E files relisted as interface tests
// (C45, C58, C82, C83, C86) and the C02 / C48 thresholds; plus
// C76_density_dispersion.rs (review 2026-12-18-b item 1(b)). The C65 part was
// handed to C65 (ruling 21, spec rev 378) and is not checked here.
// Pass (fixed before the run), on the files as they are:
//  (1) every file in scope exists and holds at least one bad-implementation
//      counterexample: a line naming one (broken, counterexample, bad
//      implementation, 反例) followed within 40 lines by an assertion;
//  (2) no line anywhere under tests/ still carries the self-verification
//      marker 「自我驗證，待」;
//  (3) no test function in scope passes only on "the report must be
//      current": each holds, directly or through a helper defined in the same
//      file, at least one assertion that is not a report-file comparison.
// Each rule is also run on a broken copy, which it must reject.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

const root = fileURLToPath(new URL('../../', import.meta.url));
const dir = `${root}tests/checkpoints/`;

export const SCOPE = [
  'C02_snapshot_channel.e2e.ts',
  'C16_coefficient_table.rs',
  'C17_sutton_graves.rs',
  'C20_slosh_frequency.rs',
  'C24_nozzle_area_mach.rs',
  'C28_ascent_calibration.rs',
  'C45_full_power_level.e2e.ts',
  'C45_raptor_selftest.rs',
  'C48_performance.e2e.ts',
  'C57_nozzle_chamber_gamma.rs',
  'C58_assumptions.e2e.ts',
  'C61_settling_sensitivity.rs',
  'C75_branch_stability.rs',
  'C75_cooling_jacket_sensitivity.rs',
  'C75_fuel_rich_uncertainty.rs',
  'C75_turbomachinery_sensitivity.rs',
  'C76_density_dispersion.rs',
  'C76_swept_cylinder_heating.rs',
  'C80_reorientation.rs',
  'C81_wilmoth_bridge.rs',
  'C82_model_adjustments.e2e.ts',
  'C83_config_selector.e2e.ts',
  'C86_flagged_values.e2e.ts',
];

const MARKER = /\b(broken|counterexamples?|counter-examples?|bad implementation)\b|反例/i;
// panic! counts only as a match arm (`other => panic!(...)`); a panic! inside
// unwrap_or_else reports missing input data and asserts nothing about physics.
const ASSERT_RS = /\b(assert!|assert_eq!|assert_ne!)|=>\s*panic!|#\[should_panic/;
const ASSERT_TS = /\bexpect\s*\(/;
const isRust = (name: string) => name.endsWith('.rs');
const assertRe = (name: string) => (isRust(name) ? ASSERT_RS : ASSERT_TS);

/** Rule 1: a counterexample marker followed within 40 lines by an assertion. */
export function counterexampleErrors(files: Record<string, string>): string[] {
  const e: string[] = [];
  for (const name of SCOPE) {
    const text = files[name];
    if (text === undefined) { e.push(`${name}: missing`); continue; }
    const lines = text.split('\n');
    const re = assertRe(name);
    const ok = lines.some((l, i) => MARKER.test(l) && lines.slice(i, i + 41).some((m) => re.test(m)));
    if (!ok) e.push(`${name}: no bad-implementation counterexample followed by an assertion`);
  }
  return e;
}

/** Rule 2: no leftover self-verification marker. */
const SELF = '自我驗證，待';
export function selfVerificationErrors(files: Record<string, string>): string[] {
  const e: string[] = [];
  for (const [name, text] of Object.entries(files)) {
    text.split('\n').forEach((l, i) => { if (l.includes(SELF)) e.push(`${name}:${i + 1}: ${l.trim()}`); });
  }
  return e;
}

/** Body of a block that opens at `open` (index of '{'), braces matched. */
function block(text: string, open: number): string {
  let depth = 0;
  for (let i = open; i < text.length; i++) {
    if (text[i] === '{') depth++;
    else if (text[i] === '}' && --depth === 0) return text.slice(open, i + 1);
  }
  return text.slice(open);
}

/** Named functions of the file and their bodies (Rust fn; TS function / const arrow). */
function functions(name: string, text: string): Map<string, string> {
  const out = new Map<string, string>();
  const re = isRust(name) ? /\bfn\s+([A-Za-z_]\w*)[^{;]*\{/g : /\b(?:function\s+([A-Za-z_]\w*)\s*\([^)]*\)[^{]*|const\s+([A-Za-z_]\w*)\s*=\s*(?:async\s*)?\([^)]*\)[^{=]*=>\s*)\{/g;
  for (const m of text.matchAll(re)) out.set((m[1] ?? m[2])!, block(text, m.index! + m[0].length - 1));
  return out;
}

/** Test bodies: Rust #[test] fns; TS test(...) / it(...) callbacks. */
function tests(name: string, text: string): [string, string][] {
  const out: [string, string][] = [];
  if (isRust(name)) {
    for (const m of text.matchAll(/#\[test\][\s\S]*?\bfn\s+([A-Za-z_]\w*)[^{]*\{/g)) out.push([m[1], block(text, m.index! + m[0].length - 1)]);
  } else {
    for (const m of text.matchAll(/\b(?:test|it)\s*\(\s*(['`"])(.*?)\1\s*,\s*(?:async\s*)?\([^)]*\)\s*=>\s*\{/g)) out.push([m[2], block(text, m.index! + m[0].length - 1)]);
  }
  return out;
}

/** An assertion statement that is only a report-file comparison. */
const REPORT_ONLY = /out of date|out-of-date|must be current|regenerate with|read_to_string\(path\)\.unwrap_or_default\(\),\s*text/;
function realAssertions(name: string, body: string): number {
  const re = new RegExp(assertRe(name).source, 'g');
  let n = 0;
  for (const m of body.matchAll(re)) {
    const stmt = body.slice(m.index!, body.indexOf(';', m.index!) + 1 || undefined);
    if (!REPORT_ONLY.test(stmt)) n++;
  }
  return n;
}

/** Rule 3: every test function asserts more than "the report is current". */
export function snapshotOnlyErrors(files: Record<string, string>): string[] {
  const e: string[] = [];
  for (const name of SCOPE) {
    const text = files[name];
    if (text === undefined) continue;
    const fns = functions(name, text);
    // Helpers that assert something real, closed over calls between helpers.
    const asserting = new Set([...fns].filter(([, b]) => realAssertions(name, b) > 0).map(([f]) => f));
    for (let changed = true; changed; ) {
      changed = false;
      for (const [f, b] of fns) {
        if (!asserting.has(f) && [...asserting].some((g) => new RegExp(`\\b${g}\\s*\\(`).test(b))) { asserting.add(f); changed = true; }
      }
    }
    const ts = tests(name, text);
    if (ts.length === 0) e.push(`${name}: no test function found`);
    for (const [t, b] of ts) {
      const calls = [...asserting].some((g) => g !== t && new RegExp(`\\b${g}\\s*\\(`).test(b));
      if (realAssertions(name, b) === 0 && !calls) e.push(`${name} ${t}: passes only on the report comparison`);
    }
  }
  return e;
}

function walk(d: string): string[] {
  return readdirSync(d).flatMap((f) => (statSync(`${d}/${f}`).isDirectory() ? walk(`${d}/${f}`) : [`${d}/${f}`]));
}
const scopeFiles = (): Record<string, string> => Object.fromEntries(SCOPE.filter((f) => { try { return statSync(dir + f).isFile(); } catch { return false; } }).map((f) => [f, readFileSync(dir + f, 'utf8')]));
const allTests = (): Record<string, string> => Object.fromEntries(walk(`${root}tests`).filter((f) => /\.(rs|ts)$/.test(f) && !f.endsWith('C129_coverage.test.ts')).map((f) => [f.slice(root.length), readFileSync(f, 'utf8')]));

describe('C129 coverage (D-102)', () => {
  it('rule 1: every file in scope holds a bad-implementation counterexample', () => {
    expect(counterexampleErrors(scopeFiles())).toEqual([]);
  });
  it('rule 2: no 「自我驗證，待」 line is left', () => {
    expect(selfVerificationErrors(allTests())).toEqual([]);
  });
  it('rule 3: no test function passes only on the report comparison', () => {
    const f = scopeFiles();
    const n = SCOPE.reduce((k, s) => k + (f[s] ? tests(s, f[s]).length : 0), 0);
    console.log(`C129: ${SCOPE.length} files, ${n} test functions checked`);
    expect(snapshotOnlyErrors(f)).toEqual([]);
  });

  it('each rule rejects a broken copy', () => {
    const base = scopeFiles();
    // (1) a file whose counterexample is removed (every marker line dropped),
    // and a file missing from the tree.
    const noMarker = { ...base, 'C17_sutton_graves.rs': base['C17_sutton_graves.rs'].split('\n').filter((l) => !MARKER.test(l)).join('\n') };
    expect(counterexampleErrors(noMarker).length).toBeGreaterThan(0);
    const missing = { ...base };
    delete missing['C24_nozzle_area_mach.rs'];
    expect(counterexampleErrors(missing).length).toBeGreaterThan(0);
    // A marker in a comment with no assertion after it is not enough.
    const commentOnly = { ...base, 'C16_coefficient_table.rs': '// broken interpolator\nfn main() {}\n' };
    expect(counterexampleErrors(commentOnly).length).toBeGreaterThan(0);
    // (2) a self-verification line put back (as C76_density_dispersion.rs
    // line 42 had it before D-82).
    expect(selfVerificationErrors({ 'tests/checkpoints/C76_density_dispersion.rs': '// 自我驗證，待 Table 3-15 取代\n' }).length).toBeGreaterThan(0);
    // (3) a test function whose only assertion compares the report (the shape
    // of the C75 files before D-101), in Rust and in TypeScript.
    const snapshotRs = `#[test]\nfn only_snapshot() {\n    let text = run();\n    let path = "r.json";\n    assert_eq!(std::fs::read_to_string(path).unwrap_or_default(), text, "r.json out of date");\n}\nfn run() -> String { String::new() }\n`;
    expect(snapshotOnlyErrors({ ...base, 'C75_fuel_rich_uncertainty.rs': snapshotRs }).length).toBeGreaterThan(0);
    const snapshotTs = `test('only snapshot', async () => {\n  expect(readFileSync(p, 'utf8'), 'report out of date').toBe(text);\n});\n`;
    expect(snapshotOnlyErrors({ ...base, 'C48_performance.e2e.ts': snapshotTs }).length).toBeGreaterThan(0);
    // The same file with one real assertion added passes rule 3.
    const fixed = snapshotRs.replace('    let path', '    assert!(text.is_empty());\n    let path');
    expect(snapshotOnlyErrors({ ...base, 'C75_fuel_rich_uncertainty.rs': fixed })).toEqual([]);
  });
});
