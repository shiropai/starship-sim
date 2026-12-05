// C12 — Mesh convergence: three grid densities (spec §13.3).
// Pass: the SU2 runs of the test case (inviscid Mach 3 circular cylinder,
// structured O-grids N = 40/80/160, refinement ratio 2, JST scheme; every run
// reached RMS density residual 1e-9) converge monotonically,
// and Roache's Grid Convergence Index of the fine-grid drag coefficient
// (Celik et al. 2008 procedure, safety factor 1.25) is below the design
// threshold sim.cfd_gci_threshold. The GCI is recomputed here independently
// from the three raw drag values in cfd/results/c12_gci.json. The safety
// factor is 1.25 only inside the asymptotic range (Roache ratio within 5 % of 1).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';

const p = (r: string) => fileURLToPath(new URL(`../../${r}`, import.meta.url));
const res = JSON.parse(readFileSync(p('cfd/results/c12_gci.json'), 'utf8'));
const veh = parse(readFileSync(p('data/vehicle.yaml'), 'utf8'));

it('C12 fine-grid GCI below the design threshold', () => {
  const thr = veh.sim.cfd_gci_threshold;
  expect(thr.status).toBe('design');
  const [m1, m2, m3] = res.meshes; // fine, medium, coarse
  expect(res.meshes.every((m: { converged: boolean }) => m.converged)).toBe(true);
  expect(m1.cells).toBeGreaterThan(m2.cells);
  expect(m2.cells).toBeGreaterThan(m3.cells);
  const h = (m: { cells: number }) => 1 / Math.sqrt(m.cells);
  const r = h(m2) / h(m1);
  const e21 = m2.cd - m1.cd;
  const e32 = m3.cd - m2.cd;
  expect(e32 / e21).toBeGreaterThan(0); // monotone convergence
  const order = Math.abs(Math.log(Math.abs(e32 / e21))) / Math.log(r);
  // Asymptotic range (Roache; review 14 R14-3): GCI_32 / (r^p GCI_21) within
  // 5 % of 1 allows the 1.25 safety factor, otherwise Fs = 3.
  const gci32 = (1.25 * Math.abs((m2.cd - m3.cd) / m2.cd)) / (r ** order - 1);
  const gci21 = (1.25 * Math.abs((m1.cd - m2.cd) / m1.cd)) / (r ** order - 1);
  const asym = gci32 / (r ** order * gci21);
  const fs = Math.abs(asym - 1) <= 0.05 ? 1.25 : 3;
  console.log(`C12: asymptotic-range ratio ${asym.toFixed(4)} → safety factor ${fs}`);
  expect(Math.abs(asym - res.asymptotic_ratio)).toBeLessThan(1e-12);
  expect(res.safety_factor).toBe(fs);
  const gci = (fs * Math.abs((m1.cd - m2.cd) / m1.cd)) / (r ** order - 1);
  console.log(`C12: CD ${m3.cd.toFixed(5)} / ${m2.cd.toFixed(5)} / ${m1.cd.toFixed(5)} (coarse→fine), r ${r.toFixed(3)}, observed order ${order.toFixed(2)}, GCI_fine ${(100 * gci).toFixed(3)} % (limit ${100 * thr.value} %)`);
  expect(Math.abs(gci - res.gci_fine)).toBeLessThan(1e-12);
  expect(gci).toBeLessThan(thr.value);
});
