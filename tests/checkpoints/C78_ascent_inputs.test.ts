// C78 — ascent inputs from physics and the same flight (spec C78).
// Pass: data/ascent.yaml passes the data audit with no violations, holds no
// stand-in value (no `value: null` entry), labels no physical quantity design, takes thrust and Isp from
// the L1 engine model (simulated, with method and inputs) and the separation
// state from the Flight 11 webcast (sourced, F11_WEBCAST).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';
import { auditParams } from '../../web/src/data/audit';

const text = readFileSync(fileURLToPath(new URL('../../data/ascent.yaml', import.meta.url)), 'utf8');
const doc = parse(text);

it('C78 ascent inputs have a physical basis', () => {
  const r = auditParams(doc);
  expect(r.errors).toEqual([]);
  expect(r.violations).toEqual([]);
  // Every parameter has a value (no unverified stand-ins left).
  expect(/value: null/.test(text)).toBe(false);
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
