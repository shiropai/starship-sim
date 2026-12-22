// C105 report (Duet D-72): Brownsville IGRA climatology (D-09) against the
// U.S. Standard Atmosphere 1976 by standard pressure level. Report only.
//
// Pass (fixed before running):
//  1. data/reports/c105_igra_vs_us1976.json equals what
//     tools/c105_igra_vs_us1976.mjs computes now from the committed D-09
//     statistics and NCEI cross-check report (a change to either input or to
//     the tool without regenerating fails).
//  2. The tool's standard atmosphere reproduces the official Table I rows
//     transcribed for C09 (data/reference/us1976_table1.yaml, NOAA-S/T
//     76-1562) within 0.1 % in T, p and rho (C09's tolerance).
//  3. Its pressure inversion is checked against the same rows: the
//     geopotential height it returns for each printed pressure agrees with
//     H = r0 Z / (r0 + Z) of the row within the height that the printed
//     pressure's rounding allows (half a unit in the 5th significant digit,
//     times the local scale height R* T / (g0' M0)), plus 0.5 m.
//  4. The report carries the D-09 flag exactly as the NCEI cross-check report
//     states it (未解釋的系統差), with its source.
//  5. Internal consistency: at every level, the n-weighted mean of the
//     monthly dT and dH equals the all-months value (the standard value is
//     the same every month) within 1e-6 K / 1e-6 m.
//  6. Counterexample: radiosonde statistics built from the standard
//     atmosphere itself give zero differences, and a cross-check report
//     without the flag gives a report without the flag.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
// @ts-expect-error -- plain .mjs tool without type declarations
import { G0, M0, NCEI, REPORT, R_STAR, atGeopotential, atPressure, build, compareReport, geopotential, render } from '../../tools/c105_igra_vs_us1976.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url));

type Diff = { n: number; all_months: number | null; by_month: (number | null)[]; by_month_n: number[]; months_present: number; seasonal_range: number | null };
type Level = { level: string; pressure_pa: number; us1976: { geopotential_height_m: number; temperature_k: number; density_kg_m3: number } | null; dT_k: Diff; drho_rel: Diff; dH_m: Diff };

const table = parse(readFileSync(root + 'data/reference/us1976_table1.yaml', 'utf8')).rows as { z: number; t: number; p_mb: number; rho: number; page: string }[];

describe('C105 IGRA vs US 1976 report', () => {
  it('1. the committed report equals a fresh recomputation', () => {
    expect(readFileSync(root + REPORT, 'utf8'), 'run node tools/c105_igra_vs_us1976.mjs').toBe(render(build(root)));
  });

  it('2. the standard atmosphere reproduces the official Table I rows', () => {
    expect(table.length).toBeGreaterThanOrEqual(15);
    let worst = 0;
    for (const r of table) {
      const a = atGeopotential(geopotential(r.z));
      expect(a, `z = ${r.z}`).not.toBeNull();
      for (const [sim, ref] of [[a.t, r.t], [a.p, r.p_mb * 100], [a.rho, r.rho]]) {
        const rel = Math.abs(sim / ref - 1);
        worst = Math.max(worst, rel);
        expect(rel, `z = ${r.z} (p. ${r.page})`).toBeLessThan(1e-3);
      }
    }
    expect(Math.abs(M0 - 28.9644)).toBeLessThan(5e-5);
    console.log(`C105 US1976: worst relative error against Table I ${worst.toExponential(2)}`);
  });

  it('3. the pressure inversion matches the official rows', () => {
    let worst = 0;
    for (const r of table.filter((x) => x.z >= 0)) {
      const p = r.p_mb * 100;
      const inv = atPressure(p);
      expect(inv, `z = ${r.z}`).not.toBeNull();
      const exp10 = Math.floor(Math.log10(r.p_mb));
      const halfUnit = 0.5e-4 * 10 ** exp10 * 100; // Pa, 5 significant digits
      const scaleHeight = (R_STAR * r.t) / (G0 * M0);
      const tol = (scaleHeight * halfUnit) / p + 0.5;
      const err = Math.abs(inv.h - geopotential(r.z));
      worst = Math.max(worst, err / tol);
      expect(err, `z = ${r.z} (p. ${r.page}): tolerance ${tol.toFixed(2)} m`).toBeLessThan(tol);
    }
    console.log(`C105 US1976 inversion: worst error / tolerance ${worst.toFixed(2)}`);
  });

  it('4. the report carries the D-09 flag', () => {
    const r = JSON.parse(readFileSync(root + REPORT, 'utf8'));
    const ncei = JSON.parse(readFileSync(root + NCEI, 'utf8'));
    expect(ncei.meta.flag).toBe('未解釋的系統差');
    expect(r.flag).toBe(ncei.meta.flag);
    expect(r.flag_source).toContain(NCEI);
  });

  it('5. monthly values average back to the all-months value', () => {
    const r = JSON.parse(readFileSync(root + REPORT, 'utf8'));
    const levels = (r.levels as Level[]).filter((l) => l.us1976);
    expect(levels.length).toBe(18);
    for (const l of levels) {
      for (const [key, tol] of [['dT_k', 1e-6], ['dH_m', 1e-6]] as const) {
        const d = l[key];
        let s = 0;
        let n = 0;
        d.by_month.forEach((v, i) => {
          if (v !== null) {
            s += v * d.by_month_n[i];
            n += d.by_month_n[i];
          }
        });
        expect(n, `${l.level} ${key}`).toBe(d.n);
        expect(Math.abs(s / n - (d.all_months as number)), `${l.level} ${key}`).toBeLessThan(tol);
      }
    }
    for (const l of levels) {
      console.log(
        `C105 ${l.level}: dT ${l.dT_k.all_months?.toFixed(2)} K (season ${l.dT_k.seasonal_range?.toFixed(2) ?? '-'}), drho ${(100 * (l.drho_rel.all_months ?? NaN)).toFixed(2)} %, dH ${l.dH_m.all_months?.toFixed(1)} m, n ${l.dT_k.n}`,
      );
    }
  });

  it('6. counterexample: statistics equal to the standard give zero differences; no flag in, no flag out', () => {
    const stat = (v: number) => ({ n: 10, mean: v, sd: 0 });
    const levels = [100000, 50000, 10000].map((p) => {
      const a = atPressure(p);
      const s = { gph: stat(a.h), t: stat(a.t), rho: stat(a.rho) };
      return { level: `${p / 100} hPa`, pressure_pa: p, all_months: { gph: { ...s.gph, n: 120 }, t: { ...s.t, n: 120 }, rho: { ...s.rho, n: 120 } }, by_month: Array.from({ length: 12 }, () => s) };
    });
    const r = compareReport({ meta: {}, levels: [{ level: 'surface', pressure_pa: null, all_months: {}, by_month: [] }, ...levels] }, { meta: {} });
    expect(r.flag).toBeNull();
    expect(r.levels.length).toBe(3);
    for (const l of r.levels as Level[]) {
      expect(Math.abs(l.dT_k.all_months as number)).toBeLessThan(1e-9);
      expect(Math.abs(l.drho_rel.all_months as number)).toBeLessThan(1e-12);
      expect(Math.abs(l.dH_m.all_months as number)).toBeLessThan(1e-9);
      expect(Math.abs(l.dT_k.seasonal_range as number)).toBeLessThan(1e-9);
    }
    // A mean temperature 1 K above the standard is reported as dT = +1 K.
    const warm = structuredClone(levels[1]);
    warm.all_months.t.mean += 1;
    const w = compareReport({ meta: {}, levels: [warm] }, { meta: {} }).levels[0] as Level;
    expect(Math.abs((w.dT_k.all_months as number) - 1)).toBeLessThan(1e-9);
  });
});
