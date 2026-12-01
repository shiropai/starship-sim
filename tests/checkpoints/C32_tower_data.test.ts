// C32 — the tower settings file passes the data audit (every number labelled).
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
  expect(r.counts.design).toBeGreaterThan(5);
});
