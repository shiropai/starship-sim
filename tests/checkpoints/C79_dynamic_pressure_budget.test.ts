// C79 / review 13 R13-1 — dynamic-pressure error budget.
// The flight computer estimates q = rho_model |v_nav - w_model|^2 / 2, so the
// budget is sigma_q^2 = (rho v sigma_v)^2 + (rho v sigma_w)^2 + (q sigma_rho/rho)^2.
// Pass: every term in data/sensors.yaml equals the formula applied to its
// inputs (to the rounding written in the file), the total is their root sum
// square, sigma_rho/rho follows from the quoted TM-2008-215633 Table 3-14
// extremes (about +/-3 sigma) interpolated to the altitude where PRA-63 has the
// budget density, and the three terms are reported separately.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const doc = parse(readFileSync(fileURLToPath(new URL('../../data/sensors.yaml', import.meta.url)), 'utf8'));
const q = doc.sensors.find((s: { id: string }) => s.id === 'ss_dynamic_pressure');
const speed = doc.sensors.find((s: { id: string }) => s.id === 'ss_nav_speed');
const b = q.bias_budget;

describe('C79 dynamic-pressure error budget (R13-1)', () => {
  it('cites the speed sensor it propagates', () => {
    expect(doc.sensors.indexOf(speed)).toBe(13);
    expect(doc.sensors.indexOf(q)).toBe(24);
  });

  it('sigma_rho/rho follows from the quoted KSC density extremes', () => {
    // PRA-63 (Table 3-11): density 0.333021 kg/m3 at 12 km and 0.254326 at 14 km.
    const z = 12 + 2 * Math.log(b.rho.value / 0.333021) / Math.log(0.254326 / 0.333021);
    expect(z).toBeGreaterThan(12.7);
    expect(z).toBeLessThan(12.9);
    // Table 3-14 KSC: 10 km +3.0 / -6.8 %, 15 km +7.0 / -9.7 % (about +/-3 sigma).
    const f = (z - 10) / 5;
    const hi = 3.0 + f * (7.0 - 3.0);
    const lo = 6.8 + f * (9.7 - 6.8);
    const sigma = Math.max(hi, lo) / 3 / 100;
    expect(Math.abs(sigma - b.sigma_rho_rel.value)).toBeLessThan(0.0005);
    expect(b.sigma_rho_rel.pages).toContain('+3.0 / -6.8');
    expect(b.sigma_rho_rel.pages).toContain('+7.0 / -9.7');
  });

  it('each term is the formula applied to its inputs, total is the root sum square', () => {
    const rho = b.rho.value, v = b.speed.value;
    const qq = 0.5 * rho * v * v;
    const t = b.terms;
    const near = (a: number, e: number) => expect(Math.abs(a - e) / e).toBeLessThan(0.005);
    near(t.speed_noise.value, rho * v * speed.noise_sigma.value);
    near(t.wind.value, rho * v * b.sigma_wind.value);
    near(t.density.value, qq * b.sigma_rho_rel.value);
    near(t.total.value, Math.hypot(t.speed_noise.value, t.wind.value, t.density.value));
    // The white-noise sigma of the sensor stays the navigation term (written rounded to 1 Pa).
    expect(q.noise_sigma.value).toBe(Math.round(t.speed_noise.value));
    // Reported separately: density dominates, then wind, then navigation noise.
    expect(t.density.value).toBeGreaterThan(t.wind.value);
    expect(t.wind.value).toBeGreaterThan(t.speed_noise.value);
  });

  it('states that truth and flight-computer atmosphere and wind are not yet separate', () => {
    expect(b.note).toMatch(/same atmosphere for truth and for the flight computer/);
    expect(b.note).toMatch(/pending/);
  });
});
