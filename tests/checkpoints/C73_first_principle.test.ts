// C73 — First principle, rule 5 (spec §16.1, §16.3).
// Pass: every value object in the data files carries kind: physical|numerical;
// no physical quantity is marked design (0 violations: each one was given a
// basis or turned unverified, and the checkpoints using it are 待補依據);
// the simulator code (core/src, web/src) never reads an unverified value's
// `placeholder`, and only tests of 待補依據 checkpoints do; the list of values
// backed only by secondary sources is current (data/reports/secondary_only.json,
// quoted by C62).
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';
import { auditParams } from '../../web/src/data/audit';

const root = fileURLToPath(new URL('../../', import.meta.url));
const FILES = ['vehicle', 'entry', 'ascent', 'tower', 'sensors'];

it('C73 no physical quantity without a basis, kind on every value', () => {
  for (const f of FILES) {
    const r = auditParams(parse(readFileSync(`${root}data/${f}.yaml`, 'utf8')));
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

it('C73 placeholders are read only by tests of 待補依據 checkpoints', () => {
  // bench: timing-only performance harness (C48); its numbers are never shown as physics.
  const allowed = new Set([`${root}web/src/data/audit.ts`, `${root}web/src/bench/main.ts`]);
  for (const f of [...walk(`${root}core/src`), ...walk(`${root}web/src`)]) {
    if (allowed.has(f) || !/\.(rs|ts|tsx)$/.test(f)) continue;
    expect(readFileSync(f, 'utf8').includes('placeholder'), `${f} reads placeholders`).toBe(false);
  }
  const log = readFileSync(`${root}docs/CHECKPOINTS.md`, 'utf8');
  const pending = new Set(log.split('\n').filter((l) => /^\| C\d\d \|/.test(l)).filter((l) => l.split('|')[3].trim().startsWith('待補依據')).map((l) => l.split('|')[1].trim()));
  for (const f of readdirSync(`${root}tests/checkpoints`)) {
    if (f.startsWith('C73_') || f.startsWith('C03_')) continue;
    if (readFileSync(`${root}tests/checkpoints/${f}`, 'utf8').includes('placeholder'))
      expect(pending.has(f.slice(0, 3)), `${f} reads placeholders but ${f.slice(0, 3)} is not 待補依據`).toBe(true);
  }
});

it('C73 secondary-only list is current', () => {
  const r = auditParams(parse(readFileSync(`${root}data/vehicle.yaml`, 'utf8')));
  const out = `${root}data/reports/secondary_only.json`;
  const text = JSON.stringify({ note: 'Sourced values whose every source is secondary (C73; C62 fails on displayed values in this list).', paths: r.secondaryOnly }, null, 1) + '\n';
  if (process.env.UPDATE_SECONDARY_LIST || !existsSync(out)) writeFileSync(out, text);
  expect(readFileSync(out, 'utf8')).toBe(text);
  console.log(`C73: ${r.secondaryOnly.length} values backed only by secondary sources`);
});
