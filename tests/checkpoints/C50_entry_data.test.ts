// C50 — entry settings data (spec §13.6).
// Pass: data/entry.yaml passes the data audit — every number is a labelled
// value object, all design (fixed before the guidance runs).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';
import { auditParams } from '../../web/src/data/audit';

it('C50 data/entry.yaml: every value labelled design', () => {
  const doc = parse(readFileSync(fileURLToPath(new URL('../../data/entry.yaml', import.meta.url)), 'utf8'));
  const r = auditParams(doc);
  expect(r.errors).toEqual([]);
  expect(r.counts.sourced).toBe(0);
});
