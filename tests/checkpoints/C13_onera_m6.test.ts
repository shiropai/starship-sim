// C13 — SU2 validation case: ONERA M6 wing (spec §13.3).
// Pass: the inviscid SU2 solution of the official tutorial case reproduces the
// Schmitt & Charpin wind-tunnel pressure distributions (NASA NPARC archive,
// test 2308) at all seven span stations with mean |Cp_SU2 − Cp_exp| ≤ the
// design threshold sim.cfd_validation_mean_abs_dcp, which was fixed before the
// run. Result file: cfd/results/c13_onera_m6.json (cfd/c13/compare.py).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';

const p = (r: string) => fileURLToPath(new URL(`../../${r}`, import.meta.url));
const res = JSON.parse(readFileSync(p('cfd/results/c13_onera_m6.json'), 'utf8'));
const thr = parse(readFileSync(p('data/vehicle.yaml'), 'utf8')).sim.cfd_validation_mean_abs_dcp;

it('C13 ONERA M6 Cp agrees with the wind tunnel at all seven stations', () => {
  expect(thr.status).toBe('design');
  const st = Object.values(res.stations) as { eta: number; points: number; mean_abs_dcp: number; max_abs_dcp: number }[];
  expect(st.map((s) => s.eta)).toEqual([0.2, 0.44, 0.65, 0.8, 0.9, 0.95, 0.99]);
  for (const s of st) {
    expect(s.points).toBeGreaterThanOrEqual(30);
    expect(s.mean_abs_dcp, `station y/b ${s.eta}`).toBeLessThanOrEqual(thr.value);
  }
  console.log(`C13: mean |ΔCp| per station ${st.map((s) => s.mean_abs_dcp.toFixed(3)).join(', ')} (limit ${thr.value}); max ${Math.max(...st.map((s) => s.max_abs_dcp)).toFixed(2)} near the shock`);
});
