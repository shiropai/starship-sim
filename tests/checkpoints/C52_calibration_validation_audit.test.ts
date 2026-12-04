// C52 — Calibration/validation separation and configuration match (spec §13.6).
// Pass: every `calibrated` value records what it was calibrated against; no
// validation in data/validation.yaml references data that was used for
// calibration; every reference matches the validation's configuration
// (flights are looked up by their config_id); every listed test exists.
// Counter-examples prove the audit rejects each kind of violation.
// C86: simulated values never serve as validation references, unofficial
// values only in report-only comparisons; inputs of derived values count as used.
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { lookup } from '../../web/src/data/audit';

const root = fileURLToPath(new URL('../../', import.meta.url));
const vehicle = parse(readFileSync(root + 'data/vehicle.yaml', 'utf8'));
const registry = parse(readFileSync(root + 'data/validation.yaml', 'utf8'));

type Ref = { ref: string; config: string };
type Validation = { checkpoint: string; test: string; model_config: string; report_only?: boolean; references: Ref[] };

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

// Review S2-1: data a derived/simulated value was computed from (e.g. the FAA
// 349.6 s behind cf_efficiency_2019) is used up as well and cannot validate.
function derivationInputs(node: unknown, path = '', out: Map<string, string> = new Map()): Map<string, string> {
  if (typeof node !== 'object' || node === null || Array.isArray(node)) return out;
  const o = node as Record<string, unknown>;
  if (o.status === 'derived' || o.status === 'simulated') {
    for (const r of (o.derived_from as string[]) ?? []) out.set(r, path);
    return out;
  }
  for (const [k, v] of Object.entries(o)) derivationInputs(v, path ? `${path}.${k}` : k, out);
  return out;
}

export function auditValidations(veh: unknown, vals: Validation[]): string[] {
  const errors: string[] = [];
  const cal = new Map([...calibrationInputs(veh), ...derivationInputs(veh)]);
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
      // C86 (spec §16.1 rule 7): simulated data never validates; unofficial
      // data only in report-only comparisons.
      const st = (lookup(veh, r.ref) as { status?: string } | undefined)?.status;
      if (st === 'simulated') errors.push(`${v.checkpoint}: ${r.ref} is simulated and cannot be a validation reference`);
      if (st === 'unofficial' && !v.report_only) errors.push(`${v.checkpoint}: ${r.ref} is unofficial; only report-only comparisons may use it`);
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
    ['validating against data a derived value used (S2-1)', [{ ...v26, references: [{ ref: 'raptor.family.isp_unlabelled_2019', config: 'raptor_2019' }] }]],
    ['a gated validation against unofficial data (C86)', [{ ...v26, model_config: 'raptor3_2024_target', references: [{ ref: 'raptor.raptor3_2024_target.isp_unlabelled', config: 'raptor3_2024_target' }] }]],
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
  boundary?: string[]; tunable: string[]; tunable_pending?: string[];
  observables?: { quantities?: string[] }; n_params?: number; n_observables_min?: number;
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
    // Identifiability (review 8 R8-2): a row that calibrates on a flight
    // must say what it fits and may not have more parameters than
    // independent observables.
    const nTunable = a.tunable.length + (a.tunable_pending ?? []).length;
    if (a.calibrate.length > 0 && nTunable > 0) {
      if (!a.observables?.quantities?.length) errors.push(`${a.id}: calibrates without declared observables`);
      if (a.n_params === undefined || a.n_params < nTunable) errors.push(`${a.id}: n_params missing or below the number of tunables`);
      else if (a.n_observables_min === undefined || a.n_params > a.n_observables_min) errors.push(`${a.id}: more parameters (${a.n_params}) than independent observables (${a.n_observables_min})`);
    }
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
    ['a calibrating row without observables', alloc.map((a) => (a.id === 'A1' ? { ...a, observables: undefined } : a))],
    ['more parameters than observables', alloc.map((a) => (a.id === 'A3' ? { ...a, n_params: 7 } : a))],
    ['n_params below the tunable count', alloc.map((a) => (a.id === 'A1' ? { ...a, n_params: 1 } : a))],
    ['a calibrated value that is not a tunable', alloc.map((a) => (a.id === 'A15' ? { ...a, tunable: [] } : a))],
  ])('rejects %s', (_n, bad) => {
    expect(auditAllocation(vehicle, bad as Alloc[], pending).length).toBeGreaterThan(0);
  });
});

// Spec rev 295 (§16.1 rule 9): a model adjustment triggered by a hold-out
// validation row needs that row to be report-only or to name a new hold-out.
describe('C52 model adjustments and hold-out data', () => {
  const adj = JSON.parse(readFileSync(root + 'data/reports/model_adjustments.json', 'utf8')).adjustments as {
    id: string; holdout_data_used: boolean; triggered_by?: { kind: string; allocation_row: string | null };
  }[];
  const rows = (registry.allocation ?? []) as { id: string; gate: string; new_holdout?: string[] }[];
  it('every adjustment says what triggered it', () => {
    for (const a of adj) {
      expect(a.triggered_by?.kind, a.id).toBeTruthy();
      if (a.triggered_by!.kind === 'holdout') {
        const row = rows.find((r) => r.id === a.triggered_by!.allocation_row);
        expect(row, `${a.id}: unknown allocation row`).toBeTruthy();
        expect(row!.gate === 'report_only' || (row!.new_holdout ?? []).length > 0, `${a.id}: hold-out row ${row!.id} must become report-only or get a new hold-out`).toBe(true);
      } else {
        expect(a.holdout_data_used, a.id).toBe(false);
      }
    }
  });
});
