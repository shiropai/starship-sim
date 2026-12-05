// C85 — V3 values estimated from V2 (spec §16.7 items 3–5, 7).
// Pass: every simulated value has method, derived_from, uncertainty,
// search_log and replace_with (the auditor rejects any missing field); every
// V3 role that SpaceX publishes (S3a, S15, flight pages) stays sourced or
// derived from sourced data — no estimate replaces an official value; every
// V3 role is either backed, simulated or an owned unverified gap; V3 flights
// appear in the §16.6 allocation only as hold-out validation (A6), never as
// calibration data; data/reports/v3_replacements.json lists each simulated
// V3 value, what replaces it, and the checkpoints affected, and is current.
import { auditDataFile } from '../support/data_audit';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';
import { lookup } from '../../web/src/data/audit';
import { CONFIGS } from '../../web/src/config';

const root = fileURLToPath(new URL('../../', import.meta.url));
const doc = parse(readFileSync(`${root}data/vehicle.yaml`, 'utf8'));
const reg = parse(readFileSync(`${root}data/validation.yaml`, 'utf8'));
type P = { value: number | null; status: string; method?: string; derived_from?: string[]; uncertainty?: string; replace_with?: string; search_log?: string; pending_checkpoints?: string[] };

it('C85 simulated V3 values are complete and official values untouched', () => {
  expect(auditDataFile('vehicle', doc).errors).toEqual([]);
  const v3 = CONFIGS.configs.v3.roles;
  let sim = 0;
  for (const r of v3) {
    const p = lookup(doc, r.path) as P;
    if (p.status === 'simulated') {
      sim++;
      for (const f of ['method', 'uncertainty', 'replace_with', 'search_log'] as const) expect(p[f]?.length ?? 0, `${r.path}.${f}`).toBeGreaterThan(10);
      expect(p.derived_from?.length ?? 0).toBeGreaterThan(0);
    } else if (p.status === 'unverified') {
      expect(p.search_log?.length ?? 0, `${r.path}: unverified V3 role needs a search_log`).toBeGreaterThan(100);
      expect(p.pending_checkpoints?.length ?? 0, `${r.path}: no owner`).toBeGreaterThan(0);
    }
  }
  // Official V3 data (spec §16.7 item 3) is never replaced by an estimate.
  for (const path of ['raptor.raptor3.thrust_sl', 'raptor.rvac3.thrust_vac', 'raptor.raptor3.dry_mass', 'super_heavy.height_block3', 'super_heavy.propellant_mass_block3', 'ship.height_block3', 'ship.propellant_mass_block3']) {
    expect((lookup(doc, path) as P).status, path).toBe('sourced');
  }
  expect(sim).toBeGreaterThan(0);
});

it('C85 V3 flights are hold-out only (A6)', () => {
  const v3Flights = new Set(CONFIGS.configs.v3.flights);
  for (const a of reg.allocation as { id: string; calibrate?: string[]; validate?: string[] }[]) {
    for (const f of a.calibrate ?? []) expect(v3Flights.has(f), `${a.id} calibrates on V3 flight ${f}`).toBe(false);
    if ((a.validate ?? []).some((f) => v3Flights.has(f))) expect(a.id, 'only A6 validates on V3 flights').toBe('A6');
  }
});

it('C85 replacement report is current', () => {
  const rows = CONFIGS.configs.v3.roles
    .map((r) => ({ role: r.role, path: r.path, p: lookup(doc, r.path) as P }))
    .filter((r) => r.p.status === 'simulated')
    .map((r) => ({ role: r.role, path: r.path, value: r.p.value, uncertainty: r.p.uncertainty, replace_with: r.p.replace_with, inputs: r.p.derived_from, affects: ['C28 (A6, report-only)', 'C83 (V3 vehicle table and banner)'] }));
  const out = `${root}data/reports/v3_replacements.json`;
  const text = JSON.stringify({ note: 'V3 values simulated from V2 (spec §16.7). When real data arrives: set the value sourced, rerun C85 with UPDATE_V3_REPORT=1, and recheck the checkpoints listed.', values: rows }, null, 1) + '\n';
  if (process.env.UPDATE_V3_REPORT) writeFileSync(out, text);
  expect(existsSync(out), 'data/reports/v3_replacements.json missing (UPDATE_V3_REPORT=1)').toBe(true);
  expect(readFileSync(out, 'utf8')).toBe(text);
  console.log(`C85: ${rows.length} simulated V3 values: ${rows.map((r) => `${r.path}=${r.value}`).join(', ')}`);
});
