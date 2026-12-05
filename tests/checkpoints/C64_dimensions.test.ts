// C64 — reference photos and the dimension table (spec §15.5).
// Pass: every photo has an http(s) URL and a frame/description; every
// dimension is either `from` a sourced vehicle.yaml value (and equals it) or a
// `photo_estimate` naming an existing photo, a scale basis and an uncertainty;
// no dimension has both or neither; photo estimates state their pixel
// measurement; the scale-based values agree with the stated pixel counts
// (9 m per 44 px) within 0.1 m.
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
        const px = Number(/= (\d+) px/.exec(e.measurement)?.[1]);
        expect(Math.abs((px * 9) / 44 - d.value)).toBeLessThan(0.1);
      }
    });
  }
});
