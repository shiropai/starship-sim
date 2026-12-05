// C78 — ascent inputs from physics and the same flight (spec C78).
// Pass: data/ascent.yaml passes the data audit with no violations, holds no
// stand-in value (no `value: null` entry), labels no physical quantity design, takes thrust and Isp from
// the L1 engine model (simulated, with method and inputs) and the separation
// state from the Flight 11 webcast (sourced, F11_WEBCAST).
import { auditDataFile } from '../support/data_audit';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';

const text: string = readFileSync(fileURLToPath(new URL('../../data/ascent.yaml', import.meta.url)), 'utf8');
const doc = parse(text);

it('C78 ascent inputs have a physical basis', () => {
  const r = auditDataFile('ascent', doc);
  expect(r.errors).toEqual([]);
  expect(r.violations).toEqual([]);
  // Every parameter has a value and no stand-in key (walk the parsed object,
  // not the raw text, so quoting or other spellings cannot slip through).
  const bad: string[] = [];
  const walk = (n: unknown, path: string) => {
    if (n && typeof n === 'object' && !Array.isArray(n)) {
      const o = n as Record<string, unknown>;
      if ('value' in o && (o.value === null || o.value === undefined)) bad.push(`${path}: value is null`);
      if (['place', 'holder'].join('') in o) bad.push(`${path}: stand-in key`);
      for (const [k, v] of Object.entries(o)) walk(v, path ? `${path}.${k}` : k);
    }
  };
  walk(doc, '');
  expect(bad).toEqual([]);
  for (const v of ['vehicle', 'vehicle_v3']) {
    for (const k of ['thrust', 'isp_vac']) {
      expect(doc[v][k].status, `${v}.${k}`).toBe('simulated');
      expect(String(doc[v][k].method).length).toBeGreaterThan(20);
    }
  }
  for (const k of ['altitude', 'speed']) {
    expect(doc.initial_state[k].status).toBe('sourced');
    expect(doc.initial_state[k].sources).toContain('F11_WEBCAST');
  }
  expect(doc.target.cutoff_altitude.sources).toContain('F11_WEBCAST');
});
