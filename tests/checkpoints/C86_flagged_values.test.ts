// C86 — Unofficial and simulated data (spec §16.1 rule 7, §16.7).
// Pass: the auditor rejects an unofficial value without source URL, retrieval
// date or search_log and a simulated value without method, derived_from or
// search_log; flags propagate along derived_from/depends_on/analog_of; the
// report data/reports/flagged_values.json lists every flagged value and is
// current (C86_flagged_values.e2e.ts checks the screen shows the same list);
// every ✅ checkpoint whose test reads an unofficial value is marked
// 「✅（含非正規／模擬數據）」.
import { auditDataFile } from '../support/data_audit';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { auditParams } from '../../web/src/data/audit';

const root = fileURLToPath(new URL('../../', import.meta.url));
const FILES = ['vehicle', 'entry', 'ascent', 'tower', 'sensors', 'fluid_properties'];
const S = { A: { url: 'https://example.org/a', kind: 'secondary' } };

it('C86 rejects unflagged shortcuts', () => {
  const ok = { sources: S, x: { value: 1, unit: 'm', status: 'unofficial', kind: 'physical', sources: ['A'], retrieved: '2026-12-01', search_log: 'NTRS 2026-12-01: none' } };
  expect(auditParams(ok).errors).toEqual([]);
  for (const drop of ['sources', 'retrieved', 'search_log'] as const) {
    const x = { ...ok.x } as Record<string, unknown>;
    delete x[drop];
    expect(auditParams({ sources: S, x }).errors.length, drop).toBeGreaterThan(0);
  }
  const sim = { value: 2, unit: 'm', status: 'simulated', kind: 'physical', method: 'scaled from x', derived_from: ['x'], search_log: 'NTRS 2026-12-01: none', uncertainty: '±10 %', replace_with: 'a sourced value' };
  expect(auditParams({ sources: S, x: ok.x, y: sim }).errors).toEqual([]);
  for (const drop of ['method', 'derived_from', 'search_log', 'uncertainty', 'replace_with'] as const) {
    const y = { ...sim } as Record<string, unknown>;
    delete y[drop];
    expect(auditParams({ sources: S, x: ok.x, y }).errors.length, drop).toBeGreaterThan(0);
  }
  // Review R5-1: a log admitting an unsearched source fails; shared logs warn.
  const lazy = { ...ok.x, search_log: 'NTRS and AIAA not yet searched' };
  expect(auditParams({ sources: S, x: lazy }).errors.length).toBeGreaterThan(0);
  const twin = auditParams({ sources: S, x: ok.x, w: { ...ok.x } });
  expect(twin.warnings.length).toBe(1);
  // Inheritance: a derived value from an unofficial input is flagged.
  const d = { value: 3, unit: 'm', status: 'derived', kind: 'physical', formula: '3x', derived_from: ['x'] };
  const f = auditParams({ sources: S, x: ok.x, z: d }).flagged.map((e) => e.path);
  expect(f).toContain('z');
});

it('C86 every search log is specific to its value (review R5-1)', () => {
  for (const f of FILES) {
    const r = auditDataFile(f);
    expect(r.errors, f).toEqual([]);
    expect(r.warnings, f).toEqual([]);
  }
});

it('C86 flagged-value report is current', () => {
  const all = FILES.flatMap((f) => auditDataFile(f).flagged.map((e) => ({ file: `data/${f}.yaml`, ...e })));
  const out = `${root}data/reports/flagged_values.json`;
  const text = JSON.stringify({ note: 'Every unofficial or simulated value and everything resting on it (spec §16.1 rule 7, C86).', values: all }, null, 1) + '\n';
  if (process.env.UPDATE_FLAGGED_LIST) writeFileSync(out, text);
  expect(existsSync(out), 'data/reports/flagged_values.json missing (run with UPDATE_FLAGGED_LIST=1)').toBe(true);
  expect(readFileSync(out, 'utf8')).toBe(text);
  console.log(`C86: ${all.length} flagged values`);
});

it('C86 checkpoints using unofficial values are marked', () => {
  const flagged = JSON.parse(readFileSync(`${root}data/reports/flagged_values.json`, 'utf8')).values.map((v: { path: string }) => v.path);
  const log = readFileSync(`${root}docs/CHECKPOINTS.md`, 'utf8');
  const status = checkpointStatus(log);
  for (const f of readdirSync(`${root}tests/checkpoints`)) {
    if (f.startsWith('C86_') || f.startsWith('C73_') || f.startsWith('C52_') || f.startsWith('C03_')) continue;
    const src = readFileSync(`${root}tests/checkpoints/${f}`, 'utf8');
    const uses = flagged.filter((p: string) => {
      const parts = p.split('.');
      const tail = parts[parts.length - 1];
      const parent = parts[parts.length - 2] ?? '';
      return src.includes(`"${tail}"`) && (src.includes(`"${parent}"`) || src.includes(p)) || src.includes(`'${p}'`) || src.includes(`"${p}"`);
    });
    const st = status.get(checkpointId(f)) ?? '';
    if (uses.length > 0 && st.startsWith('✅')) expect(st.startsWith('✅（含非正規／模擬數據）'), `${f} reads ${uses.join(', ')}`).toBe(true);
  }
});

// D-07: a checkpoint id is "C" followed by all its digits (C02, C86, C102, C130).
// Before D-07 the id was f.slice(0, 3) and the CHECKPOINTS.md rows were matched
// with /^\| C\d\d \|/, so C102_x.rs was checked against C10 and no
// three-digit row was read at all.
function checkpointId(file: string): string {
  return file.match(/^C\d+/)?.[0] ?? '';
}

function checkpointStatus(log: string): Map<string, string> {
  const status = new Map<string, string>();
  for (const l of log.split('\n')) if (/^\| C\d+ \|/.test(l) && !status.has(l.split('|')[1].trim())) status.set(l.split('|')[1].trim(), l.split('|')[3].trim());
  return status;
}

it('C86 reads three-digit checkpoint ids in full (D-07)', () => {
  expect(checkpointId('C102_x.rs')).toBe('C102');
  expect(checkpointId('C102_x.rs')).not.toBe('C10');
  expect(checkpointId('C10_x.rs')).toBe('C10');
  expect(checkpointId('C02_snapshot_channel.e2e.ts')).toBe('C02');
  expect(checkpointId('README.md')).toBe('');
  // The old reading, kept here only as the broken implementation this test must reject.
  const oldId = (f: string) => f.slice(0, 3);
  expect(oldId('C102_x.rs')).not.toBe(checkpointId('C102_x.rs'));
  // A three-digit row is read, and a C10 row does not answer for C102.
  const st = checkpointStatus('| C10 | a | ✅ | t | n |\n| C102 | b | 進行中 | t | n |\n');
  expect(st.get('C102')).toBe('進行中');
  expect(st.get('C10')).toBe('✅');
  // On the real log the two-digit rows read exactly as before D-07.
  const log = readFileSync(`${root}docs/CHECKPOINTS.md`, 'utf8');
  const old = new Map<string, string>();
  for (const l of log.split('\n')) if (/^\| C\d\d \|/.test(l) && !old.has(l.split('|')[1].trim())) old.set(l.split('|')[1].trim(), l.split('|')[3].trim());
  const now = checkpointStatus(log);
  expect(new Map([...now].filter(([k]) => /^C\d\d$/.test(k)))).toEqual(old);
  expect(now.has('C102') && now.has('C130')).toBe(true);
  for (const f of readdirSync(`${root}tests/checkpoints`)) if (/^C\d\d_/.test(f)) expect(checkpointId(f), f).toBe(oldId(f));
});
