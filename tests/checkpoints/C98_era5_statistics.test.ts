// C98 part 2: the monthly ERA5 statistics at the launch site (2021-2025,
// 00/06/12/18 UTC), data/reference/era5/climatology_monthly_*.csv.
//
// Pass (fixed before this test was first run; the recomputation had been run once before):
//  1. The report of the recomputation from the raw files
//     (tools/c98_era5_recompute.py, written apart from the program that made the
//     tables) belongs to the committed tables and the committed tool, used the raw
//     files of the manifest, and no number of the tables differs by more than one
//     unit of its last digit.
//  2. Every month has all its analyses: days of 2021-2025 times four.
//  3. Percentiles increase, and the mean is between the 5th and the 95th.
//  4. Physics, independent of both programs: between adjacent levels the
//     difference of the mean heights is the hypsometric thickness
//     (R/g0) Tv ln(p1/p2), with Tv = T (1 + 0.608 q) the mean of the two levels,
//     within 1.5 %. Budget: the mean of the ends instead of the mean over ln p,
//     T curved by up to 10 K inside a layer, 10/8/220 = 0.6 %; the mean of a
//     product instead of the product of the means, below 0.1 %; twice that.
//  5. Counterexamples: a changed table, one number moved by two last digits, a
//     month with an analysis less and heights of another month are each found.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = new URL('../../', import.meta.url).pathname;
const text = (path: string) => readFileSync(root + path, 'utf8');
const sha = (s: string) => createHash('sha256').update(s).digest('hex');
type Row = Record<string, number>;
const table = (csv: string): Row[] => {
  const [head, ...lines] = csv.trim().split('\n').map((l) => l.split(','));
  return lines.map((l) => Object.fromEntries(head.map((k, i) => [k, Number(l[i])])));
};
const FOLDER = 'data/reference/era5/';
const FILES = { levels: 'climatology_monthly_levels.csv', surface: 'climatology_monthly_surface.csv' };
const csv = { levels: text(FOLDER + FILES.levels), surface: text(FOLDER + FILES.surface) };
interface Worst { in_last_places: number }
const report = JSON.parse(text('data/reports/c98_era5_recompute.json')) as {
  tool: string; tool_sha256: string; tables_sha256: Record<string, string>; raw_files: { count: number; match_the_manifest: boolean };
  largest_difference: Record<'levels' | 'surface', Record<string, Worst>>;
};
const LAST_PLACES = 1;
const R_DRY = 287.053;
const G0 = 9.80665;
const THICKNESS_TOLERANCE = 0.015;

function reportProblems(tables: typeof csv, r: typeof report): string[] {
  const out: string[] = [];
  for (const k of ['levels', 'surface'] as const) {
    if (sha(tables[k]) !== r.tables_sha256[FILES[k]]) out.push(`${k}: not the table of the report`);
    const columns = tables[k].split('\n')[0].split(',').filter((c) => !['month', 'level_hPa', 'n'].includes(c));
    for (const c of columns) {
      const off = r.largest_difference[k][c]?.in_last_places;
      if (!(off <= LAST_PLACES)) out.push(`${k} ${c}: ${off}`);
    }
  }
  return out;
}

const analyses = (month: number) => [2021, 2022, 2023, 2024, 2025].reduce((n, y) => n + 4 * new Date(Date.UTC(y, month, 0)).getUTCDate(), 0);
const countProblems = (rows: Row[]) => rows.filter((r) => r.n !== analyses(r.month)).map((r) => `month ${r.month}: ${r.n}`);

function orderProblems(rows: Row[]): string[] {
  const names = Object.keys(rows[0]).filter((k) => k.endsWith('_p05')).map((k) => k.slice(0, -4));
  return rows.flatMap((r) => names.filter((n) => !(r[`${n}_p05`] <= r[`${n}_p50`] && r[`${n}_p50`] <= r[`${n}_p95`] && r[`${n}_p05`] <= r[`${n}_mean`] && r[`${n}_mean`] <= r[`${n}_p95`] && r[`${n}_std`] >= 0))
    .map((n) => `month ${r.month}, ${r.level_hPa} hPa, ${n}`));
}

function thicknesses(rows: Row[]): { place: string; off: number }[] {
  return rows.slice(1).flatMap((up, i) => {
    const low = rows[i];
    if (up.month !== low.month) return [];
    const virtual = (r: Row) => r.t_K_mean * (1 + 0.608 * r.q_kgkg_mean);
    const expected = (R_DRY / G0) * 0.5 * (virtual(low) + virtual(up)) * Math.log(low.level_hPa / up.level_hPa);
    return [{ place: `month ${up.month}, ${low.level_hPa}-${up.level_hPa} hPa`, off: (up.zh_mean_m - low.zh_mean_m) / expected - 1 }];
  });
}
const thick = (rows: Row[]) => thicknesses(rows).filter((t) => !(Math.abs(t.off) <= THICKNESS_TOLERANCE)).map((t) => t.place);

describe('C98 ERA5 monthly statistics', () => {
  const [levels, surface] = [table(csv.levels), table(csv.surface)];

  it('follow from the raw files: a second program finds the same numbers', () => {
    expect(report.tool_sha256, 'the tool changed without running it again').toBe(sha(text(report.tool)));
    const manifest = parse(text(`${FOLDER}manifest.yaml`));
    expect(report.raw_files).toEqual({ count: manifest.raw_inputs_not_in_git.length, match_the_manifest: true });
    for (const k of ['levels', 'surface'] as const) expect(manifest.outputs[FILES[k]]).toBe(sha(csv[k]));
    expect(reportProblems(csv, report)).toEqual([]);
  });

  it('hold every analysis of five years at 37 levels', () => {
    expect([levels.length, surface.length]).toEqual([12 * 37, 12]);
    expect([...countProblems(levels), ...countProblems(surface)]).toEqual([]);
  });

  it('are in order, and the heights fit the temperatures', () => {
    expect([...orderProblems(levels), ...orderProblems(surface)]).toEqual([]);
    console.log(`C98 largest thickness difference ${Math.max(...thicknesses(levels).map((t) => Math.abs(t.off))).toFixed(5)}`);
    expect(thick(levels)).toEqual([]);
  });

  it('counterexamples are found', () => {
    expect(reportProblems({ ...csv, levels: csv.levels.replace('290.0957', '290.0959') }, report)).toHaveLength(1);
    const moved = structuredClone(report);
    moved.largest_difference.surface.t2m_K_mean.in_last_places = 2;
    expect(reportProblems(csv, moved)).toHaveLength(1);
    expect(countProblems(surface.map((r) => (r.month === 2 ? { ...r, n: r.n - 1 } : r)))).toHaveLength(1);
    expect(orderProblems(surface.map((r) => (r.month === 2 ? { ...r, t2m_K_p05: 300 } : r)))).toHaveLength(1);
    expect(thick(levels.map((r) => (r.level_hPa === 500 ? { ...r, zh_mean_m: r.zh_mean_m + 50 } : r))).length).toBeGreaterThan(0);
  });
});
