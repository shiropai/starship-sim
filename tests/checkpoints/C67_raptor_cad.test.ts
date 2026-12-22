// C67 — Raptor 3 sea-level and RVac 3 CAD with a quarter cut (spec §15.5).
// Pass: (1) the area ratio of the built nozzle, (exit radius / throat radius)²,
// equals the L1/L2 model inputs in vehicle.yaml (raptor3 34.34, analog; rvac3
// 107.7, from the official exit diameter) within 0.1 %; (2) the sea-level engine's largest
// diameter (nozzle exit plus display wall) matches the published 1.3 m (S15)
// within 0.5 % and its height the published 2.9 m (S15) within 0.5 %; the RVac
// exit diameter equals the published 2.3 m (S15; ruling 27, MA-005) within 1 mm; (3) each quarter-cut model removes one quarter of the volume
// (75 % kept, ±0.5 %); (4) every GLB validates with 0 errors.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import validator from 'gltf-validator';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const info = JSON.parse(readFileSync(root('web/public/models/raptor.json'), 'utf8'));
const veh = parse(readFileSync(root('data/vehicle.yaml'), 'utf8'));

describe('C67 Raptor CAD', () => {
  it('nozzle area ratio equals the engine-model input', () => {
    const cases = [
      ['raptor3_sl', veh.raptor.raptor3.l1.nozzle_area_ratio],
      ['rvac3', veh.raptor.rvac3.area_ratio],
    ] as const;
    for (const [name, p] of cases) {
      const e = info[name];
      const eps = (e.exit_radius_geometry / e.throat_radius) ** 2;
      expect(Math.abs(eps / p.value - 1), name).toBeLessThan(1e-3);
      expect(e.throat_radius).toBe(veh.raptor.raptor3.l1.throat_radius.value);
    }
  });
  it('sea-level engine matches the published diameter and height', () => {
    const e = info.raptor3_sl;
    expect(Math.abs(e.max_diameter / veh.raptor.raptor3.diameter.value - 1)).toBeLessThanOrEqual(0.005);
    expect(Math.abs(e.total_height / veh.raptor.raptor3.height.value - 1)).toBeLessThanOrEqual(0.005);
    expect(veh.raptor.raptor3.diameter.status).toBe('sourced');
  });
  it('RVac exit diameter equals the published 2.3 m', () => {
    expect(veh.raptor.rvac3.area_ratio.status).toBe('simulated');
    expect(veh.raptor.rvac3.exit_diameter.status).toBe('sourced');
    expect(Math.abs(2 * info.rvac3.exit_radius_geometry - veh.raptor.rvac3.exit_diameter.value)).toBeLessThan(1e-3);
  });
  it('quarter cut keeps three quarters', () => {
    for (const n of ['raptor3_sl', 'rvac3']) expect(Math.abs(info[n].quarter_volume_fraction - 0.75)).toBeLessThan(0.005);
  });
  for (const f of ['raptor3_sl_cad', 'raptor3_sl_quarter_cad', 'rvac3_cad', 'rvac3_quarter_cad']) {
    it(`${f}.glb validates`, async () => {
      const r = await validator.validateBytes(new Uint8Array(readFileSync(root(`web/public/models/${f}.glb`))));
      expect(r.issues.numErrors).toBe(0);
    });
  }
});
