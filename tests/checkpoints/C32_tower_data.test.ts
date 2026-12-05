// C32 — tower settings data (spec §6.5).
// Pass: data/tower.yaml passes the data audit — every number is a labelled
// value object and no physical value is design. Before the first principle
// all were design; C77 (spec §16.3) adds sourced webcast measurements, so the
// old "no sourced value" check is replaced by "no design value".
import { auditDataFile } from '../support/data_audit';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';

it('C32 data/tower.yaml: every value labelled, no design value', () => {
  const doc = parse(readFileSync(fileURLToPath(new URL('../../data/tower.yaml', import.meta.url)), 'utf8'));
  const r = auditDataFile('tower', doc);
  expect(r.errors).toEqual([]);
  // C73: every tower setting is a physical quantity without a source → unverified (C77 fixes).
  expect(r.counts.design).toBe(0);
  expect(r.counts.unverified).toBeGreaterThan(5);
});
