// C98 part 1 (Duet D-09) — Starbase upper-air data: NOAA IGRA v2.2 station
// USM00072250 (Brownsville, TX), soundings 2006–2025, reduced by
// tools/c98_igra.py into data/atmosphere/starbase/igra_usm00072250_stats.json.
//
// Pass (fixed before running):
//  1. Provenance: the committed statistics name the dataset, its DOI, URL,
//     access date and the SHA-256 of the zip and of the window of soundings
//     they were computed from; the generator SHA-256 recorded in them is the
//     SHA-256 of tools/c98_igra.py as committed (a tool change without
//     rerunning it fails here).
//  2. Independent check against NCEI's own reduction: NCEI publishes monthly
//     means of the same soundings (igra2-monthly-format.txt). The station's
//     lines for the window are committed unchanged
//     (data/atmosphere/starbase/igra_monthly_ncei_usm00072250.txt, SHA-256
//     recorded in data/reports/c98_igra_monthly.json); the tool recomputes
//     the same means from the soundings with NCEI's documented rule. For each
//     of geopotential height, temperature, u and v:
//       - at least 95 % of NCEI's station-month-level means are present in
//         the recomputation;
//       - at least 95 % of the matched means agree within 1 NCEI unit
//         (1 m, 0.1 °C, 0.1 m/s; NCEI rounds to whole units);
//       - the median absolute difference is at most 0.5 unit.
//     A parser that misreads a column, a unit (tenths), the wind convention
//     or the level code fails this.
//     Result and ruling: the coverage condition is met; the other two are
//     not (about 30-54 % within 1 unit, median 0.9-1.9 units). Supervisor
//     review D-09-review-1 (2026-12-11) kept these thresholds and asked
//     first for the cause to be found with the IGRA derived product and the
//     QC flags; only if no rule reproduces NCEI exactly does this test
//     report the two conditions instead of failing on them, flagged
//     未解釋的系統差 (unexplained systematic difference). No rule did (log in
//     data/reports/c98_ncei_comparison.json, written by
//     tools/c98_ncei_compare.py). So this test now: still requires the
//     coverage condition; recomputes the four rows here and requires the
//     committed report to state exactly these numbers and whether each
//     threshold is met; and requires the flag to be present exactly while
//     a threshold is not met. The thresholds themselves are unchanged.
//  3. Hydrostatic consistency (physics, independent of the tool): for each
//     pair of adjacent standard levels from 1000 to 10 hPa, the mean
//     thickness from the hypsometric equation, Δz = (R T̄ / g₀′) ln(p₁/p₂)
//     with T̄ the mean of the two levels' mean temperatures, R = R*/M₀
//     (US 1976 Table 2 p. 2, §1.2.4 p. 9) and g₀′ = 9.80665 m²/(s²·m′),
//     agrees with the difference of the mean geopotential heights within
//     3 %. Budget: water vapour (virtual temperature) ≤ 1.5 % at q ≤ 25 g/kg;
//     endpoint mean versus log-pressure mean temperature < 0.5 %; margin.
//  4. Internal consistency: direction frequencies sum to 1; speed
//     percentiles increase; the n-weighted mean of the monthly means equals
//     the all-months mean; at least 90 % of the 2 × 7305 nominal 00/12 UTC
//     soundings of the window are present.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const root = fileURLToPath(new URL('../../', import.meta.url));
const read = (p: string) => readFileSync(`${root}${p}`, 'utf8');
const sha = (s: string) => createHash('sha256').update(s).digest('hex');

type M = { n: number; mean: number; sd: number } | null;
interface Summary { gph: M; t: M; rho: M; u: M; v: M; speed: (NonNullable<M> & { percentiles: Record<string, number>; max: number }) | null; direction?: { n_not_calm: number; frequency: number[] } }
interface Level { level: string; pressure_pa: number | null; all_months: Summary; by_month: Summary[] }
const stats = JSON.parse(read('data/atmosphere/starbase/igra_usm00072250_stats.json')) as { meta: Record<string, unknown>; counts: { soundings: number; by_hour: Record<string, number> }; levels: Level[] };
const monthly = JSON.parse(read('data/reports/c98_igra_monthly.json')) as { meta: Record<string, unknown>; means: Record<string, [number, number]> };
const nceiText = read('data/atmosphere/starbase/igra_monthly_ncei_usm00072250.txt');
interface Row { unit: string; ncei_means: number; matched: number; within1: number; median_abs: number; max_abs: number; same_count: number; threshold_met: Record<string, boolean> }
const comparison = JSON.parse(read('data/reports/c98_ncei_comparison.json')) as { meta: Record<string, unknown>; rows: Record<string, Row>; investigation: unknown[] };

it('C98 IGRA statistics carry their provenance and follow from the committed tool', () => {
  const m = stats.meta;
  expect(m.url).toBe('https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/access/data-por/USM00072250-data.txt.zip');
  expect(String(m.citation)).toContain('doi:10.7289/V5X63K0Q');
  expect(String(m.citation)).toContain('Accessed 2026-12-11');
  for (const k of ['zip_sha256_pinned', 'zip_sha256_used', 'window_sha256', 'generator_sha256']) expect(m[k], k).toMatch(/^[0-9a-f]{64}$/);
  expect(m.window_years).toEqual([2006, 2025]);
  const tool = read('tools/c98_igra.py');
  expect(m.generator_sha256, 'tools/c98_igra.py changed without rerunning it').toBe(sha(tool));
  expect(monthly.meta.generator_sha256).toBe(m.generator_sha256);
  expect(monthly.meta.window_sha256).toBe(m.window_sha256);
  expect(tool).toContain(String(m.window_sha256));
  expect(tool).toContain(String(m.zip_sha256_pinned));
  expect(monthly.meta.ncei_reference_sha256, 'NCEI extract edited by hand').toBe(sha(nceiText));
});

it('C98 recomputed monthly means against NCEI\'s own: coverage required, agreement reported (未解釋的系統差)', () => {
  const ncei = new Map<string, number>();
  for (const line of nceiText.split('\n')) {
    if (!line) continue;
    const [v, hh] = line.split(' ');
    const rec = line.slice(v.length + hh.length + 2);
    expect(rec.slice(0, 11)).toBe('USM00072250');
    const year = rec.slice(12, 16).trim();
    const month = rec.slice(17, 19).trim().padStart(2, '0');
    const level = Number(rec.slice(20, 24));
    const value = Number(rec.slice(25, 31));
    ncei.set(`${v}|${hh}|${year}|${month}|${level}`, value);
  }
  expect(comparison.meta.generator_sha256, 'tools/c98_ncei_compare.py changed without rerunning it').toBe(sha(read('tools/c98_ncei_compare.py')));
  expect(comparison.meta.ncei_reference_sha256).toBe(sha(nceiText));
  expect(comparison.meta.recomputed_generator_sha256).toBe(monthly.meta.generator_sha256);
  const report: Record<string, unknown> = {};
  let allMet = true;
  for (const v of ['ghgt', 'temp', 'uwnd', 'vwnd']) {
    const keys = [...ncei.keys()].filter((k) => k.startsWith(`${v}|`));
    expect(keys.length, v).toBeGreaterThan(1000);
    const diffs: number[] = [];
    for (const k of keys) {
      const mine = monthly.means[k];
      if (mine) diffs.push(Math.abs(mine[0] - (ncei.get(k) as number)));
    }
    diffs.sort((a, b) => a - b);
    const matched = diffs.length / keys.length;
    const within1 = diffs.filter((d) => d <= 1).length / diffs.length;
    const median = diffs[Math.floor(diffs.length / 2)];
    const max = diffs[diffs.length - 1];
    report[v] = { ncei: keys.length, matched, within1, median, max };
    // Required (threshold fixed before the first run, met).
    expect(matched, `${v} coverage`).toBeGreaterThanOrEqual(0.95);
    // Reported: the committed report states these numbers and verdicts.
    const row = comparison.rows[v];
    expect(row.ncei_means, v).toBe(keys.length);
    for (const [name, got] of [['matched', matched], ['within1', within1], ['median_abs', median], ['max_abs', max]] as const) {
      expect(Math.abs((row[name] as number) - got), `${v} ${name} in the report`).toBeLessThanOrEqual(1e-9 * Math.max(1, Math.abs(got)));
    }
    const met = { 'matched >= 0.95': matched >= 0.95, 'within1 >= 0.95': within1 >= 0.95, 'median_abs <= 0.5': median <= 0.5 };
    expect(row.threshold_met, v).toEqual(met);
    allMet &&= Object.values(met).every(Boolean);
  }
  // The flag stays exactly as long as a threshold is not met.
  expect(comparison.meta.flag === '未解釋的系統差', 'flag 未解釋的系統差 present exactly while a threshold is not met').toBe(!allMet);
  expect(comparison.investigation.length).toBeGreaterThanOrEqual(3);
  console.log('C98 NCEI monthly-means comparison (report only for within1 and median, 未解釋的系統差)', JSON.stringify(report));
});

it('C98 mean heights and temperatures satisfy the hypsometric equation', () => {
  const R = 8.31432e3 / 28.9644;
  const g0 = 9.80665;
  const std = stats.levels.filter((l) => l.pressure_pa !== null && l.pressure_pa >= 1000 && (l.all_months.gph?.n ?? 0) >= 1000);
  expect(std.map((l) => l.level)).toEqual(['1000 hPa', '925 hPa', '850 hPa', '700 hPa', '500 hPa', '400 hPa', '300 hPa', '250 hPa', '200 hPa', '150 hPa', '100 hPa', '70 hPa', '50 hPa', '30 hPa', '20 hPa', '10 hPa']);
  const rows: string[] = [];
  for (let i = 0; i + 1 < std.length; i++) {
    const [a, b] = [std[i], std[i + 1]];
    const dzObs = (b.all_months.gph as NonNullable<M>).mean - (a.all_months.gph as NonNullable<M>).mean;
    const tbar = ((a.all_months.t as NonNullable<M>).mean + (b.all_months.t as NonNullable<M>).mean) / 2;
    const dzHyp = ((R * tbar) / g0) * Math.log((a.pressure_pa as number) / (b.pressure_pa as number));
    const rel = dzHyp / dzObs - 1;
    rows.push(`${a.level}-${b.level}: ${rel.toFixed(4)}`);
    expect(Math.abs(rel), `${a.level} to ${b.level}`).toBeLessThanOrEqual(0.03);
  }
  console.log('C98 hypsometric relative errors', rows.join(', '));
});

it('C98 statistics are internally consistent and the window is nearly complete', () => {
  expect(stats.counts.soundings).toBeGreaterThanOrEqual(0.9 * 2 * 7305);
  for (const l of stats.levels) {
    const a = l.all_months;
    if (a.direction && a.direction.n_not_calm > 0) expect(a.direction.frequency.reduce((s, x) => s + x, 0)).toBeCloseTo(1, 12);
    if (a.speed) {
      const p = Object.values(a.speed.percentiles);
      for (let i = 1; i < p.length; i++) expect(p[i]).toBeGreaterThanOrEqual(p[i - 1]);
      expect(a.speed.max).toBeGreaterThanOrEqual(p[p.length - 1]);
    }
    for (const k of ['gph', 't', 'u', 'v'] as const) {
      const all = a[k];
      if (!all) continue;
      let n = 0;
      let s = 0;
      for (const m of l.by_month) {
        const x = m[k];
        if (x) {
          n += x.n;
          s += x.n * x.mean;
        }
      }
      expect(n, `${l.level} ${k}`).toBe(all.n);
      expect(Math.abs(s / n - all.mean), `${l.level} ${k}`).toBeLessThanOrEqual(1e-9 * Math.max(1, Math.abs(all.mean)));
    }
  }
});
