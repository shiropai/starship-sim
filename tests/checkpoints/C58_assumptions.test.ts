import { auditDataFile } from '../support/data_audit';
// C58 — Every model-derived value states its assumptions (spec §15.4).
// Pass: every `calibrated` value in data/vehicle.yaml carries a non-empty
// `assumptions` list whose dependencies are real parameters, the auditor
// rejects a calibrated value without one, and the calibrated Pc names the
// throat assumption (Raptor 3 throat = analog of the 2019 FAA engine, review 4). The engine-panel display is checked in
// C58_assumptions.e2e.ts.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { auditParams, lookup } from '../../web/src/data/audit';

const doc = parse(readFileSync(fileURLToPath(new URL('../../data/vehicle.yaml', import.meta.url)), 'utf8'));

function calibrated(node: unknown, path = ''): [string, Record<string, unknown>][] {
  if (typeof node !== 'object' || node === null || Array.isArray(node)) return [];
  const o = node as Record<string, unknown>;
  if (o.status === 'calibrated') return [[path, o]];
  return Object.entries(o).flatMap(([k, v]) => calibrated(v, path ? `${path}.${k}` : k));
}

describe('C58 assumptions on model-derived values', () => {
  it('vehicle.yaml passes the audit including the assumptions rule', () => {
    expect(auditDataFile('vehicle', doc).errors).toEqual([]);
  });

  it('every calibrated value lists assumptions with real dependencies', () => {
    const cal = calibrated(doc);
    expect(cal.length).toBeGreaterThan(0);
    for (const [path, p] of cal) {
      const asm = p.assumptions as { text: string; depends_on: string[] }[];
      expect(asm?.length, path).toBeGreaterThan(0);
      for (const a of asm) for (const d of a.depends_on) expect(lookup(doc, d), `${path} → ${d}`).toBeTypeOf('object');
    }
  });

  it('the calibrated chamber pressure names the 2019 FAA throat assumption', () => {
    const pc = lookup(doc, 'raptor.raptor3.l1.chamber_pressure_100') as { assumptions: { depends_on: string[]; text: string }[] };
    expect(pc.assumptions.some((a) => a.depends_on.includes('raptor.raptor3.l1.throat_radius') && /2019/.test(a.text))).toBe(true);
    const th = lookup(doc, 'raptor.raptor3.l1.throat_radius') as { status: string; analog_of: string };
    expect(th.status).toBe('analog');
    expect(th.analog_of).toBe('raptor.family.throat_radius_2019');
  });

  const src = { T: { url: 'https://example.org' } };
  it.each([
    ['no assumptions', { sources: src, x: { value: 1, unit: 'Pa', status: 'calibrated', sources: ['T'] } }],
    ['empty assumptions', { sources: src, x: { value: 1, unit: 'Pa', status: 'calibrated', sources: ['T'], assumptions: [] } }],
    ['unknown dependency', { sources: src, x: { value: 1, unit: 'Pa', status: 'calibrated', sources: ['T'], assumptions: [{ text: 't', depends_on: ['nope.x'] }] } }],
  ])('auditor rejects %s', (_n, d) => {
    expect(auditParams(d).errors.length).toBeGreaterThan(0);
  });
});
