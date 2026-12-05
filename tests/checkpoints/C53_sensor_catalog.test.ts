// C53 — Sensor catalog (spec §13.7).
// Pass: data/sensors.yaml lists ≥ 20 sensors covering both Super Heavy and
// Ship and the categories temperature, pressure, acceleration, angular rate
// and level; every sensor has a unit, location, simulator signal and a
// positive sample rate and range; every number passes the C03 audit; each
// sensor's basis is a product choice (with a note) or a sourced, unofficial
// (webcast timestamp) or analog statement with a source that resolves to a
// URL (re-audit #23). Readings are simulated, never SpaceX telemetry.
import { auditDataFile } from '../support/data_audit';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const doc = parse(readFileSync(fileURLToPath(new URL('../../data/sensors.yaml', import.meta.url)), 'utf8'));
type P = { value: number; unit: string; status: string };
interface Sensor {
  id: string; vehicle: string; category: string; quantity: string; unit: string; location: string; signal: string; available: boolean;
  sample_rate: P; range_min: P; range_max: P; noise_sigma: P;
  basis: { status: string; sources?: string[]; note?: string };
}
const sensors: Sensor[] = doc.sensors;

export function sensorErrors(d: { sources: Record<string, { url: string }>; sensors: Sensor[] }): string[] {
  const errs = auditDataFile('sensors', d).errors;
  const ids = new Set<string>();
  for (const s of d.sensors) {
    if (ids.has(s.id)) errs.push(`${s.id}: duplicate id`);
    ids.add(s.id);
    for (const k of ['vehicle', 'category', 'quantity', 'unit', 'location', 'signal'] as const) {
      if (typeof s[k] !== 'string' || s[k].length === 0) errs.push(`${s.id}: missing ${k}`);
    }
    // C73: unverified values keep their former number as placeholder (C53 is 待補依據 until C79).
    const n = (x: { value?: number | null; placeholder?: number } | undefined) => x?.value ?? x?.placeholder;
    if (!(n(s.sample_rate)! > 0)) errs.push(`${s.id}: sample rate must be > 0`);
    if (!(n(s.range_min)! < n(s.range_max)!)) errs.push(`${s.id}: range_min must be < range_max`);
    if (!(s.noise_sigma?.value >= 0)) errs.push(`${s.id}: noise must be ≥ 0`);
    // Re-audit #23: product_choice (the simulator chose to fit it), or a
    // sourced / unofficial / analog statement; the shared auditor checks the fields.
    if (!['product_choice', 'sourced', 'unofficial', 'analog'].includes(s.basis?.status)) errs.push(`${s.id}: basis must be product_choice, sourced, unofficial or analog`);
    for (const id of s.basis?.sources ?? []) if (!d.sources[id]?.url?.startsWith('http')) errs.push(`${s.id}: source ${id} has no URL`);
  }
  return errs;
}

describe('C53 sensor catalog', () => {
  it('passes the catalog audit', () => {
    expect(sensorErrors(doc)).toEqual([]);
  });

  it('has ≥ 20 sensors on both vehicles across the required categories', () => {
    expect(sensors.length).toBeGreaterThanOrEqual(20);
    const vehicles = new Set(sensors.map((s) => s.vehicle));
    expect([...vehicles].sort()).toEqual(['ship', 'super_heavy']);
    const cats = new Set(sensors.map((s) => s.category));
    for (const c of ['temperature', 'pressure', 'acceleration', 'angular_rate', 'level']) expect(cats.has(c), c).toBe(true);
    const sourced = sensors.filter((s) => s.basis.status === 'sourced').length;
    console.log(`C53: ${sensors.length} sensors (${sensors.filter((s) => s.vehicle === 'super_heavy').length} Super Heavy, ${sensors.filter((s) => s.vehicle === 'ship').length} Ship); basis sourced ${sourced}, design ${sensors.length - sourced}; available now ${sensors.filter((s) => s.available).length}`);
  });

  const base = { sources: doc.sources, sensors: [sensors[0]] };
  it.each([
    ['sourced without source', { ...base, sensors: [{ ...sensors[0], basis: { status: 'sourced' } }] }],
    ['unknown source id', { ...base, sensors: [{ ...sensors[0], basis: { status: 'sourced', sources: ['NOPE'] } }] }],
    ['design without note', { ...base, sensors: [{ ...sensors[0], basis: { status: 'design' } }] }],
    ['bare number', { ...base, sensors: [{ ...sensors[0], sample_rate: 50 }] }],
    ['inverted range', { ...base, sensors: [{ ...sensors[0], range_min: { value: 10, unit: 'm', status: 'design' }, range_max: { value: 1, unit: 'm', status: 'design' } }] }],
  ])('rejects %s', (_n, d) => {
    expect(sensorErrors(d as never).length).toBeGreaterThan(0);
  });
});
