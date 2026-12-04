// C49 — ascent scenario data (spec §13.6, C78).
// Pass: data/ascent.yaml passes the data audit, and no physical quantity is
// labelled design (C78: thrust and Isp from the L1 engine model, the
// separation state from the Flight 11 webcast; only the deliberate test
// perturbation and the tolerances are numerical design values).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';
import { auditParams } from '../../web/src/data/audit';

it('C49 data/ascent.yaml: audited, no physical value labelled design', () => {
  const doc = parse(readFileSync(fileURLToPath(new URL('../../data/ascent.yaml', import.meta.url)), 'utf8'));
  const r = auditParams(doc);
  expect(r.errors).toEqual([]);
  expect(r.violations).toEqual([]);
});
