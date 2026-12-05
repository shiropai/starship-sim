// C66 — Ship (V3) model (spec §15.5).
// Pass: the model built by tools/models/ship.py (dimensions only from
// data/models/dimensions.yaml) has body diameter 9 m and height 52 m within
// 0.5 % (S15); four flaps (vehicle.yaml flap_count, sourced), two forward and
// two aft, on the ±y sides; the tile zone is centred on the windward side (+x)
// and spans at most half the circumference (tiles only on the windward side);
// every dimension read by the script is labelled; the GLB validates with 0
// errors. CI rebuilds the model and compares the JSON (job "cad").
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import validator from 'gltf-validator';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const info = JSON.parse(readFileSync(root('web/public/models/ship.json'), 'utf8'));
const dims = parse(readFileSync(root('data/models/dimensions.yaml'), 'utf8')).dimensions;
const veh = parse(readFileSync(root('data/vehicle.yaml'), 'utf8'));
const script = readFileSync(root('tools/models/ship.py'), 'utf8');

describe('C66 Ship model', () => {
  it('diameter and height within 0.5 %', () => {
    for (const v of [info.body.diameter, info.body.diameter_y]) expect(Math.abs(v / dims['ship.diameter'].value - 1)).toBeLessThanOrEqual(0.005);
    expect(Math.abs(info.body.height / dims['ship.height'].value - 1)).toBeLessThanOrEqual(0.005);
  });
  it('four flaps, two forward and two aft, on the ±y sides', () => {
    expect(info.flaps.length).toBe(veh.ship.flap_count.value);
    expect(veh.ship.flap_count.status).toBe('sourced');
    const mid = info.body.height / 2;
    expect(info.flaps.filter((f: { zmin: number }) => f.zmin > mid).length).toBe(2);
    expect(info.flaps.filter((f: { zmax: number }) => f.zmax < mid).length).toBe(2);
    for (const f of info.flaps) expect(f.ymin >= 4.5 - 1e-6 || f.ymax <= -4.5 + 1e-6).toBe(true);
  });
  it('tiles only on the windward side', () => {
    expect(info.tile_zone.center_azimuth_deg).toBe(0);
    expect(info.tile_zone.arc_deg).toBeLessThanOrEqual(180);
    expect(info.tile_zone.arc_deg).toBe(dims['ship.tile_arc_deg'].value);
  });
  it('every dimension read by the script is labelled', () => {
    const keys = [...script.matchAll(/d\("([a-z0-9_.]+)"\)/g)].map((m) => m[1]);
    expect(keys.length).toBeGreaterThanOrEqual(10);
    for (const k of keys) expect(Boolean(dims[k]?.from) || Boolean(dims[k]?.photo_estimate), k).toBe(true);
  });
  it('GLB validates', async () => {
    const r = await validator.validateBytes(new Uint8Array(readFileSync(root('web/public/models/ship_cad.glb'))));
    expect(r.issues.numErrors).toBe(0);
  });
});
