// C52 — Calibration/validation separation and configuration match (spec §13.6).
// Pass: every `calibrated` value records what it was calibrated against; no
// validation in data/validation.yaml references data that was used for
// calibration; every reference matches the validation's configuration
// (flights are looked up by their config_id); every listed test exists.
// Counter-examples prove the audit rejects each kind of violation.
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { lookup } from '../../web/src/data/audit';

const root = fileURLToPath(new URL('../../', import.meta.url));
const vehicle = parse(readFileSync(root + 'data/vehicle.yaml', 'utf8'));
const registry = parse(readFileSync(root + 'data/validation.yaml', 'utf8'));

type Ref = { ref: string; config: string };
type Validation = { checkpoint: string; test: string; model_config: string; references: Ref[] };

function calibrationInputs(node: unknown, path = '', out: Map<string, string> = new Map()): Map<string, string> {
  if (typeof node !== 'object' || node === null || Array.isArray(node)) return out;
  const o = node as Record<string, unknown>;
  if (o.status === 'calibrated') {
    for (const r of (o.calibrated_against as string[]) ?? []) out.set(r, path);
    return out;
  }
  for (const [k, v] of Object.entries(o)) calibrationInputs(v, path ? `${path}.${k}` : k, out);
  return out;
}

export function auditValidations(veh: unknown, vals: Validation[]): string[] {
  const errors: string[] = [];
  const cal = calibrationInputs(veh);
  // every calibrated value must say what it was calibrated against
  const missing: string[] = [];
  (function walk(n: unknown, p: string) {
    if (typeof n !== 'object' || n === null || Array.isArray(n)) return;
    const o = n as Record<string, unknown>;
    if (o.status === 'calibrated') {
      const ca = o.calibrated_against;
      if (!Array.isArray(ca) || ca.length === 0) missing.push(p);
      return;
    }
    for (const [k, v] of Object.entries(o)) walk(v, p ? `${p}.${k}` : k);
  })(veh, '');
  for (const p of missing) errors.push(`${p}: calibrated value lacks calibrated_against`);
  for (const v of vals) {
    if (!existsSync(root + v.test)) errors.push(`${v.checkpoint}: test ${v.test} missing`);
    for (const r of v.references) {
      if (cal.has(r.ref)) {
        errors.push(`${v.checkpoint}: ${r.ref} was used to calibrate ${cal.get(r.ref)}`);
      }
      if (r.config !== v.model_config) errors.push(`${v.checkpoint}: ${r.ref} is ${r.config}, model is ${v.model_config}`);
      if (r.ref.startsWith('flights.')) {
        const flight = lookup(veh, r.ref.split('.').slice(0, 2).join('.')) as { config_id?: string } | undefined;
        if (!flight?.config_id) errors.push(`${v.checkpoint}: ${r.ref} has no flight config_id`);
        else if (flight.config_id !== r.config) errors.push(`${v.checkpoint}: ${r.ref} flight is ${flight.config_id}, declared ${r.config}`);
      } else if (lookup(veh, r.ref) === undefined) {
        errors.push(`${v.checkpoint}: unknown reference ${r.ref}`);
      }
    }
  }
  return errors;
}

describe('C52 calibration/validation audit', () => {
  it('the registry and vehicle.yaml pass', () => {
    expect(auditValidations(vehicle, registry.validations)).toEqual([]);
  });

  it('every flight has a configuration id', () => {
    for (const [id, f] of Object.entries(vehicle.flights as Record<string, { config_id?: string }>)) {
      expect(['block2', 'v3']).toContain(f.config_id ?? `missing for ${id}`);
    }
  });

  const v26: Validation = registry.validations[0];
  it.each([
    ['validating against the calibration target', [{ ...v26, references: [{ ref: 'raptor.raptor3.thrust_sl', config: 'raptor_2019' }] }]],
    ['configuration mismatch', [{ ...v26, model_config: 'v3' }]],
    ['V3 model checked against a Block 2 flight', [{ ...v26, model_config: 'v3', references: [{ ref: 'flights.flight11.events.meco', config: 'v3' }] }]],
    ['missing test file', [{ ...v26, test: 'tests/checkpoints/nope.rs' }]],
  ])('rejects %s', (_n, vals) => {
    expect(auditValidations(vehicle, vals as Validation[]).length).toBeGreaterThan(0);
  });

  it('rejects a calibrated value without calibrated_against', () => {
    const bad = JSON.parse(JSON.stringify(vehicle));
    delete bad.raptor.raptor3.l1.chamber_pressure_100.calibrated_against;
    expect(auditValidations(bad, registry.validations).length).toBeGreaterThan(0);
  });
});

// Spec §16.6 allocation (data/validation.yaml `allocation`): no flight both
// calibrates and validates the same item; every flight is in the data with
// the item's configuration (or listed as not yet entered); every calibrated
// value in vehicle.yaml is a listed tunable.
type Alloc = {
  id: string; config: string; calibrate: string[]; validate: string[];
  boundary?: string[]; tunable: string[];
};

export function auditAllocation(veh: Record<string, unknown>, alloc: Alloc[], pending: string[]): string[] {
  const errors: string[] = [];
  const flightsData = (veh.flights ?? {}) as Record<string, { config_id?: string }>;
  const tunables = new Set(alloc.flatMap((a) => a.tunable));
  for (const a of alloc) {
    for (const f of a.calibrate) if (a.validate.includes(f)) errors.push(`${a.id}: ${f} both calibrates and validates`);
    for (const f of [...a.calibrate, ...a.validate, ...(a.boundary ?? [])]) {
      const d = flightsData[f];
      if (!d) {
        if (!pending.includes(f)) errors.push(`${a.id}: ${f} is neither in vehicle.yaml nor listed as pending`);
      } else if (['block2', 'v3'].includes(a.config) && d.config_id !== a.config) {
        errors.push(`${a.id}: ${f} is ${d.config_id}, row is ${a.config}`);
      }
    }
    for (const p of a.tunable) if (lookup(veh, p) === undefined) errors.push(`${a.id}: tunable ${p} not in vehicle.yaml`);
  }
  for (const p of calibrationInputs(veh).values()) {
    if (!tunables.has(p)) errors.push(`${p}: calibrated but not a §16.6 tunable`);
  }
  return errors;
}

describe('C52 §16.6 allocation', () => {
  const alloc: Alloc[] = registry.allocation;
  const pending: string[] = registry.flights_not_yet_in_data ?? [];

  it('the allocation passes', () => {
    expect(auditAllocation(vehicle, alloc, pending)).toEqual([]);
  });

  it.each([
    ['the same flight calibrating and validating', alloc.map((a) => (a.id === 'A1' ? { ...a, validate: ['flight7'] } : a))],
    ['a V3 flight in a Block 2 row', alloc.map((a) => (a.id === 'A1' ? { ...a, validate: ['flight15'] } : a))],
    ['an unknown flight', alloc.map((a) => (a.id === 'A1' ? { ...a, validate: ['flight99'] } : a))],
    ['a calibrated value that is not a tunable', alloc.map((a) => (a.id === 'A15' ? { ...a, tunable: [] } : a))],
  ])('rejects %s', (_n, bad) => {
    expect(auditAllocation(vehicle, bad as Alloc[], pending).length).toBeGreaterThan(0);
  });
});
