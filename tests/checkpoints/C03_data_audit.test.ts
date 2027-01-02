// C03 — Data audit of data/vehicle.yaml (spec §13.3).
// Pass: every physical parameter has a source URL; anything without one is
// marked design or unverified; otherwise the test fails.
import { auditDataFile } from '../support/data_audit';
import { readdirSync, readFileSync } from 'node:fs';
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

// One set of Earth constants (C104 part 2): earth.rs, checked against
// data/earth.yaml by C104. Any other definition in the core could drift away.
describe('C03 Earth constants are defined once', () => {
  const core = fileURLToPath(new URL('../../core/src/', import.meta.url));
  const files = (readdirSync(core, { recursive: true }) as string[]).filter((f) => f.endsWith('.rs'));
  // Compared by value, so no spelling (6371e3, 6.371e6, 6_371_000.0) slips past.
  // SI values; lengths and GM may also be written in km.
  const EARTH: { value: number; km?: number }[] = [
    { value: 3.986004418e14, km: 1e-9 }, // GM
    { value: 6378137, km: 1e-3 }, // equatorial radius
    { value: 6371000, km: 1e-3 }, // mean radius
    { value: 7.292115e-5 }, // rotation rate
    { value: 1.08263e-3 }, // J2
  ];
  // Wide enough for values rounded to four digits (3.986e14, 7.292e-5).
  const SAME = 1e-4;
  const NUMBER = /(?<![\w.])\d+(\.\d*)?(e[+-]?\d+)?/gi;
  const isEarth = (x: number) => EARTH.some((c) => [1, c.km ?? 1].some((k) => Math.abs(x / (c.value * k) - 1) <= SAME));
  const definitions = (text: string) => text
    .split('\n')
    .map((l) => l.replace(/\/\/.*/, '').replace(/(\d)_(?=\d)/g, '$1'))
    .filter((l) => (l.match(NUMBER) ?? []).some((n) => isEarth(Number(n))));

  it.each([
    'let r = 6_371_000.0;', 'h - 6.371e6', 'let r = 6371e3;', 'let r = 6371.0;', 'let r = 6_371_000_f64;',
    'const A: f64 = 6_378_137.0;', 'const A: f64 = 6378.137e3;', 'const A: f64 = 6_378_136.3;',
    'const GM: f64 = 3.986004418e14;', 'const GM: f64 = 3.986e14;', 'const GM: f64 = 398_600.4418;',
    'const W: f64 = 7.292115e-5;', 'const J: f64 = 1.08263e-3;', 'const J: f64 = 0.00108263;', 'const J: f64 = 108.263e-5;',
  ])('finds %s', (line) => {
    expect(definitions(line)).toHaveLength(1);
  });

  it.each(['let x = 6_400_000.0;', 'let g = 9.80665;', '// 6371 km', 'let id = x6371;'])('leaves %s alone', (line) => {
    expect(definitions(line)).toHaveLength(0);
  });

  // An enthalpy of hot air [J/kg] that lies within 1e-4 of the Earth's radius [m] by chance:
  // exactly this row of data/reference/c76/equilibrium_air.csv, in the generated tables only.
  const BY_CHANCE = { file: 'mission/entry_tables.rs', row: '[3900.0, 5.75, 6378610.0, -6.08316, -3.93865],' };

  it('only earth.rs defines them', () => {
    expect(files.length).toBeGreaterThan(20);
    const found = files.flatMap((f) => definitions(readFileSync(core + f, 'utf8')).map((line) => ({ file: f, row: line.trim() })));
    expect(new Set(found.filter((x) => x.file !== BY_CHANCE.file).map((x) => x.file))).toEqual(new Set(['env/earth.rs']));
    expect(found.filter((x) => x.file === BY_CHANCE.file)).toEqual([BY_CHANCE]);
  });
});
