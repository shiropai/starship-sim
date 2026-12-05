// C03 — Data audit of data/vehicle.yaml (spec §13.3).
// Pass: every physical parameter has a source URL; anything without one is
// marked design or unverified; otherwise the test fails.
import { auditDataFile } from '../support/data_audit';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { auditParams } from '../../web/src/data/audit';

const file = fileURLToPath(new URL('../../data/vehicle.yaml', import.meta.url));

describe('C03 data audit', () => {
  it('vehicle.yaml passes the audit', () => {
    const r = auditDataFile('vehicle', parse(readFileSync(file, 'utf8')));
    expect(r.errors).toEqual([]);
    expect(r.counts.sourced).toBeGreaterThan(0);
  });

  // The auditor itself must reject bad data, or a green C03 means nothing.
  const sources = { A: { url: 'https://example.org/a' } };
  const bad: [string, unknown][] = [
    ['bare number', { sources, x: { y: 3 } }],
    ['sourced without source', { sources, x: { value: 1, unit: 'm', status: 'sourced' } }],
    ['unknown source id', { sources, x: { value: 1, unit: 'm', status: 'sourced', sources: ['Z'] } }],
    ['missing status', { sources, x: { value: 1, unit: 'm' } }],
    ['invented status', { sources, x: { value: 1, unit: 'm', status: 'estimate' } }],
    ['null value marked design', { sources, x: { value: null, unit: 'm', status: 'design' } }],
    ['calibrated without target', { sources, x: { value: 1, unit: 'm', status: 'calibrated' } }],
    ['calibrated without value', { sources, x: { value: null, unit: 'm', status: 'calibrated', sources: ['A'] } }],
    ['missing unit', { sources, x: { value: 1, status: 'design' } }],
    ['source without url', { sources: { A: { title: 't' } }, x: { value: 1, unit: 'm', status: 'sourced', sources: ['A'] } }],
  ];
  it.each(bad)('rejects %s', (_name, doc) => {
    expect(auditParams(doc).errors.length).toBeGreaterThan(0);
  });

  it('accepts design and unverified parameters without sources', () => {
    const doc = { sources, a: { value: 1, unit: 's', status: 'design', kind: 'numerical', evidence: 'pending C82' }, b: { value: null, unit: 'kg', status: 'unverified', kind: 'physical' } };
    expect(auditParams(doc).errors).toEqual([]);
  });
});

// Constants hard-coded in Rust must equal the sourced values in vehicle.yaml,
// so the code cannot drift away from the cited data.
describe('C03 Rust constants match vehicle.yaml', () => {
  const rs = readFileSync(fileURLToPath(new URL('../../core/src/env/constants.rs', import.meta.url)), 'utf8');
  const doc = parse(readFileSync(file, 'utf8'));
  const rust = (name: string) => {
    const m = rs.match(new RegExp(`pub const ${name}: f64 = ([0-9eE._+-]+);`));
    if (!m) throw new Error(`constant ${name} not found`);
    return Number(m[1].replaceAll('_', ''));
  };
  it.each([
    ['MU_EARTH', 'mu'],
    ['R_EARTH_EQ', 'equatorial_radius'],
    ['J2', 'j2'],
    ['OMEGA_EARTH', 'rotation_rate'],
  ])('%s', (name, key) => {
    expect(doc.earth[key].status).toBe('sourced');
    expect(rust(name)).toBe(doc.earth[key].value);
  });
});
