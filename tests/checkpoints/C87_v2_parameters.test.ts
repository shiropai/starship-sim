// C87 — V2 parameter completion (spec §16.7, review 6 R6-1).
// Pass: every role of the V2 (Block 2) parameter set either has a value with
// a basis (sourced, derived, analog, calibrated, or flagged unofficial /
// simulated) or is unverified with a value-specific search_log and
// pending_checkpoints that name not-yet-ticked checkpoints owning it; no
// unverified V2 role keeps a number; C73's audit passes for vehicle.yaml.
import { auditDataFile } from '../support/data_audit';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';
import { lookup } from '../../web/src/data/audit';
import { CONFIGS } from '../../web/src/config';

const root = fileURLToPath(new URL('../../', import.meta.url));
const doc = parse(readFileSync(`${root}data/vehicle.yaml`, 'utf8'));
const log = readFileSync(`${root}docs/CHECKPOINTS.md`, 'utf8');
const status = new Map<string, string>();
for (const l of log.split('\n')) if (/^\| C\d\d \|/.test(l) && !status.has(l.split('|')[1].trim())) status.set(l.split('|')[1].trim(), l.split('|')[3].trim());

it('C87 every V2 role has a basis or an owned, logged gap', () => {
  const r = auditDataFile('vehicle', doc);
  expect(r.errors).toEqual([]);
  expect(r.violations).toEqual([]);
  const gaps: string[] = [];
  for (const role of CONFIGS.configs.block2.roles) {
    const p = lookup(doc, role.path) as { value: number | null; status: string; search_log?: string; pending_checkpoints?: string[] };
    if (p.status !== 'unverified') {
      expect(p.value, role.path).not.toBeNull();
      continue;
    }
    gaps.push(role.path);
    expect(p.value, `${role.path}: unverified must not keep a number`).toBeNull();
    expect(p.search_log?.length ?? 0, `${role.path}: no search_log`).toBeGreaterThan(100);
    expect(p.pending_checkpoints?.length ?? 0, `${role.path}: no owner`).toBeGreaterThan(0);
    for (const c of p.pending_checkpoints!) expect(status.get(c)?.startsWith('✅'), `${role.path}: owner ${c} is already ticked`).toBe(false);
  }
  console.log(`C87: V2 roles ${CONFIGS.configs.block2.roles.length}, open gaps ${gaps.length} (${gaps.join(', ')})`);
});
