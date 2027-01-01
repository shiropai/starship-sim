// C64 — reference photos and the dimension table (spec §15.5).
// Pass: every photo has an http(s) URL and a frame/description; every
// dimension is either `from` a vehicle.yaml value with a basis (sourced, derived,
// analog or calibrated, or simulated directly from sourced, derived or analog
// inputs; it equals that value) or a
// `photo_estimate` naming an existing photo, a scale basis and an uncertainty,
// or a `convention` (a published design convention with page, shape only);
// no dimension has both or neither; photo estimates state their pixel
// measurement; the scale-based values agree with the stated pixel counts
// (measured_px × scale_m / scale_px) within 0.05 m (values rounded to 0.1 m or better). One kind of estimate may lie
// further off (ruling 141): a ring of engines raised to the smallest radius on which the
// bells do not overlap; it must be that radius within 0.01 m, within the stated
// uncertainty of both readings, and name its premise.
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
      expect([d.from, d.photo_estimate, d.convention].filter(Boolean).length).toBe(1);
      if (d.convention) {
        expect(String(d.convention.source)).toMatch(/p\. \d+/);
        return;
      }
      if (d.from) {
        const v = at(d.from);
        // Model dimensions may also rest on derived, analog or calibrated values
        // (e.g. the Raptor throat, C67); they keep the status of their source.
        // `simulated` only for a value computed directly from sourced, derived
        // or analog inputs (RVac 3 area ratio, ruling 27), never from a
        // calibrated, unofficial or unverified one.
        if (v?.status === 'simulated') {
          expect(v.derived_from?.length ?? 0).toBeGreaterThan(0);
          for (const p of v.derived_from) expect(['sourced', 'derived', 'analog'], p).toContain(at(p)?.status);
        } else expect(['sourced', 'derived', 'analog', 'calibrated']).toContain(v?.status);
        expect(v.value).toBe(d.value);
        expect(v.unit).toBe(d.unit);
      } else {
        const e = d.photo_estimate;
        expect(t.photos[e.photo]).toBeDefined();
        for (const f of ['scale_basis', 'measurement', 'uncertainty']) expect(String(e[f]).length, f).toBeGreaterThan(10);
        const fromPx = (e.measured_px * e.scale_m) / e.scale_px;
        const up = e.raised_to_no_overlap;
        if (up) {
          const least = t.dimensions[up.bell_diameter].value / (2 * Math.sin(Math.PI / up.count));
          expect(d.value).toBeGreaterThanOrEqual(least);
          expect(d.value - least).toBeLessThan(0.01);
          expect(least).toBeGreaterThan(Math.max(fromPx, up.second_reading_m)); // else nothing had to be raised
          for (const reading of [fromPx, up.second_reading_m]) expect(d.value - reading).toBeLessThanOrEqual(up.uncertainty_m);
          expect(up.premise.length).toBeGreaterThan(40);
        } else expect(Math.abs(fromPx - d.value)).toBeLessThan(0.05);
      }
    });
  }
});
