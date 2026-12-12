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
import { auditDataFile } from '../support/data_audit';
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';
import { auditParams } from '../../web/src/data/audit';

const root = fileURLToPath(new URL('../../', import.meta.url));
const FILES = ['vehicle', 'entry', 'ascent', 'tower', 'sensors', 'fluid_properties'];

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
  const lit = /(?<![\w.])(\d[\d_]*\.\d+(?:[eE][-+]?\d+)?|\d[\d_]*[eE][-+]?\d+)(?![\w.])/g;
  const found: Record<string, Record<string, number>> = {};
  for (const f of walk(`${root}core/src`)) {
    const rel = f.slice(root.length);
    if (!rel.endsWith('.rs') || skip.test(rel) || cc.whole_file[rel]) continue;
    const src = readFileSync(f, 'utf8').split('#[cfg(test)]')[0].replace(/\/\/[^\n]*/g, '').replace(/"[^"\n]*"/g, '""');
    for (const m of src.matchAll(lit)) {
      if (['0.0', '0.5', '1.0', '2.0'].includes(m[1])) continue;
      (found[rel] ??= {})[m[1]] = (found[rel][m[1]] ?? 0) + 1;
    }
  }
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
