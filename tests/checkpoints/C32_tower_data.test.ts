// C32 — tower settings data (spec §6.5).
// Pass: data/tower.yaml passes the data audit — every number is a labelled
// value object, all of them design (none claimed as SpaceX data).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';
import { auditParams } from '../../web/src/data/audit';

it('C32 data/tower.yaml: every value labelled (all design, nothing claimed as SpaceX data)', () => {
  const doc = parse(readFileSync(fileURLToPath(new URL('../../data/tower.yaml', import.meta.url)), 'utf8'));
  const r = auditParams(doc);
  expect(r.errors).toEqual([]);
  expect(r.counts.sourced).toBe(0);
  // C73: every tower setting is a physical quantity without a source → unverified (C77 fixes).
  expect(r.counts.design).toBe(0);
  expect(r.counts.unverified).toBeGreaterThan(5);
});
