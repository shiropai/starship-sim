// C64 — reference photos and the dimension table (spec §15.5).
// Pass: every photo has an http(s) URL and a frame/description; every
// dimension is either `from` a sourced vehicle.yaml value (and equals it) or a
// `photo_estimate` naming an existing photo, a scale basis and an uncertainty;
// no dimension has both or neither; photo estimates state their pixel
// measurement; the scale-based values agree with the stated pixel counts
// (measured_px × scale_m / scale_px) within 0.05 m (values rounded to 0.1 m or better), or lie below it when the
// estimate is marked capped by a geometric constraint.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const t = parse(readFileSync(root('data/models/dimensions.yaml'), 'utf8'));
const veh = parse(readFileSync(root('data/vehicle.yaml'), 'utf8'));
const at = (p: string) => p.split('.').reduce((o: any, k) => o?.[k], veh);

describe('C64 dimension table', () => {
  it('photos have URLs', () => {
    for (const [id, p] of Object.entries<any>(t.photos)) {
      expect(p.url, id).toMatch(/^https?:\/\//);
      expect(String(p.frame).length, id).toBeGreaterThan(10);
    }
  });
  for (const [k, d] of Object.entries<any>(t.dimensions)) {
    it(k, () => {
      expect(typeof d.value).toBe('number');
      expect(Boolean(d.from) !== Boolean(d.photo_estimate)).toBe(true);
      if (d.from) {
        const v = at(d.from);
        expect(v?.status).toBe('sourced');
        expect(v.value).toBe(d.value);
        expect(v.unit).toBe(d.unit);
      } else {
        const e = d.photo_estimate;
        expect(t.photos[e.photo]).toBeDefined();
        for (const f of ['scale_basis', 'measurement', 'uncertainty']) expect(String(e[f]).length, f).toBeGreaterThan(10);
        const fromPx = (e.measured_px * e.scale_m) / e.scale_px;
        if (e.capped) expect(d.value).toBeLessThan(fromPx);
        else expect(Math.abs(fromPx - d.value)).toBeLessThan(0.05);
      }
    });
  }
});
