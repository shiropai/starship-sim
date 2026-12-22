// C79 / review 13 R13-1 — dynamic-pressure error budget.
// The flight computer estimates q = rho_model |v_nav - w_model|^2 / 2, so the
// budget is sigma_q^2 = (rho v sigma_v)^2 + (rho v sigma_w)^2 + (q sigma_rho/rho)^2.
// Pass: every term in data/sensors.yaml equals the formula applied to its
// inputs (to the rounding written in the file), the total is their root sum
// square, sigma_rho/rho follows from the quoted TM-2008-215633 Table 3-14
// extremes (about +/-3 sigma) interpolated to the max-q altitude, the max-q
// state is the Flight 7 webcast state of data/reports/f7_max_q.json (C94), and
// the three terms are reported separately.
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

  it('the max-q state is the Flight 7 webcast state (C94, verification #17)', () => {
    const rep = JSON.parse(readFileSync(fileURLToPath(new URL('../../data/reports/f7_max_q.json', import.meta.url)), 'utf8')).cases;
    const mid = (k: string) => (rep.round[k] + rep.trunc[k]) / 2;
    expect(Math.abs(b.max_q_altitude.value - mid('altitude_m'))).toBeLessThanOrEqual(0.5);
    expect(Math.abs(b.speed.value - mid('speed_m_s'))).toBeLessThanOrEqual(0.05);
    expect(b.max_q_altitude.sources).toEqual(['F7_WEBCAST']);
    // US Standard Atmosphere 1976 troposphere at the max-q altitude.
    const h = b.max_q_altitude.value, g0 = 9.80665, R = 287.05287;
    const T = 288.15 - 0.0065 * h;
    const rho = (101325 * (T / 288.15) ** (g0 / (R * 0.0065))) / (R * T);
    expect(Math.abs(b.rho.value - rho)).toBeLessThan(5e-5);
    // The illustrative state must not come back.
    expect(b.rho.value).not.toBe(0.3);
    expect(b.speed.value).not.toBe(450);
  });

  it('sigma_rho/rho follows from TM-2008-215633 Table 3-15 at the max-q altitude', () => {
    // D-82 review 1: Table 3-15 gives sigma(rho)/rho directly; it replaces one
    // third of the larger Table 3-14 extreme.
    const tab = parse(readFileSync(fileURLToPath(new URL('../../data/reference/tm2008_table3_15.yaml', import.meta.url)), 'utf8')).rows as { altitude_km: number; cv_density_percent: number }[];
    const z = b.max_q_altitude.value / 1000;
    const i = tab.findIndex((r, k) => r.altitude_km <= z && tab[k + 1].altitude_km > z);
    const f = (z - tab[i].altitude_km) / (tab[i + 1].altitude_km - tab[i].altitude_km);
    const sigma = (tab[i].cv_density_percent + f * (tab[i + 1].cv_density_percent - tab[i].cv_density_percent)) / 100;
    expect(Math.abs(sigma - b.sigma_rho_rel.value)).toBeLessThan(0.0005);
    expect(b.sigma_rho_rel.pages).toContain('Table 3-15');
    expect(b.sigma_rho_rel.pages).toContain(`${tab[i].altitude_km} km ${tab[i].cv_density_percent.toFixed(4)} %`);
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
