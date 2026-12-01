// C49 — ascent scenario data (spec §13.6).
// Pass: data/ascent.yaml passes the data audit and claims no sourced values —
// every number in the guidance test is a labelled design test input.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';
import { auditParams } from '../../web/src/data/audit';

it('C49 data/ascent.yaml: every value labelled design', () => {
  const doc = parse(readFileSync(fileURLToPath(new URL('../../data/ascent.yaml', import.meta.url)), 'utf8'));
  const r = auditParams(doc);
  expect(r.errors).toEqual([]);
  expect(r.counts.sourced).toBe(0);
});
