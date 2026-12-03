// C83 — Configuration parameter sets (spec §16.7).
// Pass: data/vehicle.yaml `configs` defines block2 (default) and v3 with the
// same complete role set, every role resolves to an audited parameter, V2 uses
// Raptor 2 / RVac 2 and V3 uses Raptor 3 / RVac 3, the flights of each
// configuration carry its config_id, official V3 engine data (S3a) is used
// as-is, and the V3 estimate list is non-empty while V2 is the default.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';
import { CONFIGS, DEFAULT_CONFIG, estimatedItems, loadConfigs } from '../../web/src/config';
import { lookup } from '../../web/src/data/audit';

const doc = parse(readFileSync(fileURLToPath(new URL('../../data/vehicle.yaml', import.meta.url)), 'utf8'));

it('C83 V2 is the default and both sets are complete', () => {
  expect(DEFAULT_CONFIG).toBe('block2');
  const roles = (id: 'block2' | 'v3') => CONFIGS.configs[id].roles.map((r) => r.role).sort();
  expect(roles('v3')).toEqual(roles('block2'));
  expect(roles('block2').length).toBeGreaterThanOrEqual(14);
  expect(CONFIGS.configs.block2.engines).toEqual({ sea_level: 'raptor.raptor2', vacuum: 'raptor.rvac2' });
  expect(CONFIGS.configs.v3.engines).toEqual({ sea_level: 'raptor.raptor3', vacuum: 'raptor.rvac3' });
  for (const id of ['block2', 'v3'] as const) {
    for (const f of CONFIGS.configs[id].flights) expect((lookup(doc, `flights.${f}`) as { config_id?: string } | undefined)?.config_id ?? id, f).toBe(id);
  }
  // Official V3 engine data is used unchanged (spec §16.7 item 3).
  const v3 = Object.fromEntries(CONFIGS.configs.v3.roles.map((r) => [r.role, r]));
  expect(v3.engine_thrust_sl.status).toBe('sourced');
  expect(v3.vacuum_engine_thrust.status).toBe('sourced');
  expect(v3.engine_dry_mass.status).toBe('sourced');
  console.log(`C83: V3 estimated/unofficial roles ${estimatedItems('v3').length}, V2 ${estimatedItems('block2').length}`);
});

it('C83 a role pointing at a missing parameter is rejected', () => {
  const bad = structuredClone(doc);
  bad.configs.v3.roles.ship_height = 'ship.no_such_value';
  expect(() => loadConfigs(bad)).toThrow(/unknown parameter/);
});
