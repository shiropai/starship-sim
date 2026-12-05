// C65 — Super Heavy (V3) model (spec §15.5).
// Pass: the model built by tools/models/super_heavy.py (dimensions only from
// data/models/dimensions.yaml) has body diameter 9 m and height 72 m within
// 0.5 % of the table (both sourced, S15); 33 engines (vehicle.yaml
// engine_count), the centre and middle rings together equal the 13 gimballed
// engines (S15) and the outer ring has 20; every engine lies inside the aft
// skirt (not an independent check: the outer-ring radius is capped by the
// skirt in the table, see super_heavy.engine_ring_radius_outer); the grid-fin
// count equals vehicle.yaml (3, SpaceX V3 update S3a); every
// table entry the script reads is sourced (`from`) or a photo estimate; the
// exported GLB passes the Khronos validator with 0 errors. CI rebuilds the
// model and compares the JSON (job "cad").
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import validator from 'gltf-validator';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const info = JSON.parse(readFileSync(root('web/public/models/super_heavy.json'), 'utf8'));
const dims = parse(readFileSync(root('data/models/dimensions.yaml'), 'utf8')).dimensions;
const veh = parse(readFileSync(root('data/vehicle.yaml'), 'utf8'));
const script = readFileSync(root('tools/models/super_heavy.py'), 'utf8');

describe('C65 Super Heavy model', () => {
  it('diameter and height within 0.5 %', () => {
    for (const v of [info.body.diameter, info.body.diameter_y]) expect(Math.abs(v / dims['super_heavy.diameter'].value - 1)).toBeLessThanOrEqual(0.005);
    expect(Math.abs(info.body.height / dims['super_heavy.height'].value - 1)).toBeLessThanOrEqual(0.005);
    expect(dims['super_heavy.height'].from).toBe('super_heavy.height_block3');
  });
  it('33 engines: 13 centre (3 + 10) and 20 outer, inside the skirt (by construction)', () => {
    expect(info.engines.length).toBe(veh.super_heavy.engine_count.value);
    const radii = info.engines.map((e: { r: number }) => e.r);
    const inner = radii.filter((r: number) => r < dims['super_heavy.engine_ring_radius_outer'].value - 0.01).length;
    expect(inner).toBe(veh.super_heavy.gimballed_engine_count.value);
    expect(info.engines.length - inner).toBe(20);
    expect(info.engine_max_extent).toBeLessThanOrEqual(info.body.diameter / 2 + 1e-9);
  });
  it('grid fins as in vehicle.yaml (sourced, S3a)', () => {
    expect(info.fins.length).toBe(veh.super_heavy.grid_fin_count.value);
    expect(veh.super_heavy.grid_fin_count.status).toBe('sourced');
  });
  it('every dimension read by the script is labelled', () => {
    const keys = [...script.matchAll(/d\("([a-z0-9_.]+)"\)/g)].map((m) => m[1]);
    expect(keys.length).toBeGreaterThanOrEqual(10);
    for (const k of keys) expect(Boolean(dims[k]?.from) || Boolean(dims[k]?.photo_estimate), k).toBe(true);
  });
  it('GLB validates', async () => {
    const r = await validator.validateBytes(new Uint8Array(readFileSync(root('web/public/models/super_heavy_cad.glb'))));
    expect(r.issues.numErrors).toBe(0);
  });
});
