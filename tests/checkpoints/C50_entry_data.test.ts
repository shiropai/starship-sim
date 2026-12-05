// C50 — entry settings data (spec §13.6).
// Pass: data/entry.yaml passes the data audit — every number is a labelled
// value object. Before the first principle every value here was design; C76
// (spec §16.3) replaces them with sourced or derived values (first: the
// webcast entry-interface states), so the old "no sourced value" check is
// replaced by: no physical value may be design.
import { auditDataFile } from '../support/data_audit';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';

it('C50 data/entry.yaml: every value labelled, no physical value is design', () => {
  const doc = parse(readFileSync(fileURLToPath(new URL('../../data/entry.yaml', import.meta.url)), 'utf8'));
  const r = auditDataFile('entry', doc);
  expect(r.errors).toEqual([]);
  const designPhysical: string[] = [];
  const walk = (o: unknown, path: string) => {
    if (o && typeof o === 'object') {
      const v = o as Record<string, unknown>;
      if ('status' in v && v.status === 'design' && v.kind === 'physical') designPhysical.push(path);
      for (const [k, c] of Object.entries(v)) walk(c, path ? `${path}.${k}` : k);
    }
  };
  walk(doc, '');
  expect(designPhysical).toEqual([]);
});
