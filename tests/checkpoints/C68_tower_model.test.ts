// C68 part 1 — launch-and-catch tower truss (spec §15.5).
// Pass: the tower built by tools/models/tower.py stands 469 ft (142.9512 m,
// FAA OE/AAA 2021-ASW-4185-OE; PEA 2022 480 ft is the cross-check, code
// review 19) plus the 10 ft rod, within 0.5 %; its
// side equals the photo estimate; it is one valid solid whose tessellation is
// closed (every edge shared by exactly two triangles: no boundary and no
// non-manifold edges, i.e. no open faces); the base is at ground level; the
// GLB validates with 0 errors. The launch mount (發射台) is part 2.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import validator from 'gltf-validator';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const info = JSON.parse(readFileSync(root('web/public/models/tower.json'), 'utf8'));
const veh = parse(readFileSync(root('data/vehicle.yaml'), 'utf8'));
const dims = parse(readFileSync(root('data/models/dimensions.yaml'), 'utf8')).dimensions;

describe('C68 tower', () => {
  it('height matches the FAA figure', () => {
    expect(veh.tower.height.status).toBe('sourced');
    const expectH = veh.tower.height.value + veh.tower.lightning_rod.value;
    expect(Math.abs(info.height_with_rod / expectH - 1)).toBeLessThanOrEqual(0.005);
    expect(Math.abs(info.height_structure / veh.tower.height.value - 1)).toBeLessThanOrEqual(0.005);
    expect(info.base_z).toBeCloseTo(0, 6);
  });
  it('side from the photo estimate', () => {
    expect(Math.abs(info.side_outer - dims['tower.side'].value)).toBeLessThan(0.01);
  });
  it('closed truss: one valid solid, no open or non-manifold edges', () => {
    expect(info.solids).toBe(1);
    expect(info.is_valid).toBe(true);
    expect(info.boundary_edges).toBe(0);
    expect(info.nonmanifold_edges).toBe(0);
  });
  it('GLB validates', async () => {
    const r = await validator.validateBytes(new Uint8Array(readFileSync(root('web/public/models/tower_cad.glb'))));
    expect(r.issues.numErrors).toBe(0);
  });
});
