// C98 (ruling 151, section 3): the top 18 ERA5 model levels at the launch site, about
// 41 to 77 km, at the two hours around each lift-off of Flights 7 to 14
// (data/reference/era5/flight_day_model_levels.csv).
//
// Pass:
//  1. The table is the one of its report, made with the committed extraction tool,
//     and holds the hours of flight_day_profiles.csv with 18 levels each.
//  2. At 1 and 2 hPa the wind, linear in ln p, is within 0.5 m/s of the pressure
//     levels (ruling 151, fixed before the table was made).
//  3. Heights rise, and each thickness is that of the temperatures of its two
//     levels by the equation with which the IFS places its levels (documentation,
//     part III, eqs. 2.21-2.23), within 1e-4. Budget 2e-5: heights to 0.01 m over at
//     least 1.3 km 0.8e-5, temperatures to 0.001 K 0.3e-5, water vapour left out
//     0.3e-5, gas constant 0.1e-5. (A first look had found 0.5e-5.)
//  4. Counterexamples: levels in the reverse order, heights one level off, winds one
//     level off and a changed table are each found.
//  5. Every month of 2021-2025 (climatology_monthly_model_levels.csv): made with the
//     same extraction tool, the hours of the monthly pressure levels, every one of them
//     within 0.5 m/s at 1 hPa by the report; and the mean wind of each month, which does
//     not need the report, within 0.5 m/s of the table of the pressure levels there.
//  6. In the monthly table itself (review 2027-01-02-e): the mean heights rise and fit the
//     mean temperatures within the same 1e-4 (the equation is linear in both); percentiles
//     in order, the mean between the 5th and the 95th, a spread above zero. A level with
//     the height of its neighbour and two percentiles exchanged are found.
// Not covered: a wind that is wrong in the same way at every level above 1 hPa. The
// supervisor found the table again from the whole global files for February of all five
// years and for two hours of other months (the same review, section 1).
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const root = new URL('../../', import.meta.url).pathname;
const text = (path: string) => readFileSync(root + path, 'utf8');
const sha = (s: string) => createHash('sha256').update(s).digest('hex');
type Row = Record<string, string>;
const table = (csv: string): Row[] => {
  const [head, ...lines] = csv.trim().split('\n').map((l) => l.split(','));
  return lines.map((l) => Object.fromEntries(head.map((k, i) => [k, l[i]])));
};
const MONTHS = 'data/reference/era5/climatology_monthly_model_levels.csv';
const FLIGHTS = 'data/reference/era5/flight_day_model_levels.csv';
const report = JSON.parse(text('data/reports/c98_era5_model_levels_flights.json')) as {
  extraction_tool_sha256: string; table_sha256: string; face_pressure_pa: number[]; hours: number;
};
const monthly = JSON.parse(text('data/reports/c98_era5_model_levels.json')) as {
  extraction_tool_sha256: string; table_sha256: string; face_pressure_pa: number[]; hours: number; months: Record<string, { files: number }>;
  largest_difference_at_1_hpa: Record<'u_ms' | 'v_ms', { value: number }>; hours_with_heights_out_of_order: number; largest_hydrostatic_difference: number;
};
const WIND_TOLERANCE = 0.5;
const THICKNESS_TOLERANCE = 1e-4;
const R_DRY = 287.06;
const G0 = 9.80665;

interface Level { p: number; zh: number; t: number; u: number; v: number }
type Hours = Map<string, Level[]>;
const hoursOf = (rows: Row[], pressure: (r: Row) => number): Hours => {
  const out: Hours = new Map();
  for (const r of rows) {
    const key = `${r.flight} ${r.valid_time_utc}`;
    out.set(key, [...(out.get(key) ?? []), { p: pressure(r), zh: Number(r.zh_m), t: Number(r.t_K), u: Number(r.u_ms), v: Number(r.v_ms) }]);
  }
  return out;
};
const top = hoursOf(table(text(FLIGHTS)), (r) => Number(r.p_Pa));
const below = hoursOf(table(text('data/reference/era5/flight_day_profiles.csv')), (r) => 100 * Number(r.level_hPa));

function windProblems(hours: Hours): string[] {
  return [...hours].flatMap(([key, levels]) => [100, 200].flatMap((p) => {
    const k = levels.findIndex((l, i) => i + 1 < levels.length && l.p >= p && p >= levels[i + 1].p);
    const there = below.get(key)?.find((l) => l.p === p);
    if (k < 0 || !there) return [`${key} ${p} Pa: not there`];
    const [a, b] = [levels[k], levels[k + 1]];
    const s = Math.log(p / a.p) / Math.log(b.p / a.p);
    const off = Math.max(Math.abs(a.u + s * (b.u - a.u) - there.u), Math.abs(a.v + s * (b.v - a.v) - there.v));
    return off <= WIND_TOLERANCE ? [] : [`${key} ${p} Pa: ${off.toFixed(2)} m/s`];
  }));
}

// Height of model level k (1 at the top) over the lower face of its layer, in units of R T.
const face = report.face_pressure_pa;
const overLowerFace = (k: number): number => (k === 1 ? Math.log(2) : 1 - (face[k - 1] / (face[k] - face[k - 1])) * Math.log(face[k] / face[k - 1]));

function heightProblems(hours: Hours): string[] {
  return [...hours].flatMap(([key, levels]) => levels.slice(1).flatMap((up, i) => {
    const low = levels[i];
    const k = levels.length - 1 - i;
    const fits = (R_DRY / G0) * (overLowerFace(k) * up.t + (Math.log(face[k + 1] / face[k]) - overLowerFace(k + 1)) * low.t);
    return up.zh > low.zh && Math.abs((up.zh - low.zh) / fits - 1) <= THICKNESS_TOLERANCE ? [] : [`${key} level ${k}`];
  }));
}

const changed = (f: (levels: Level[]) => Level[]): Hours => new Map([...top].map(([k, l]) => [k, f(l)]));

describe('C98 ERA5 model levels at the lift-offs', () => {
  it('belong to their report and hold the hours of the pressure levels', () => {
    expect(sha(text(FLIGHTS))).toBe(report.table_sha256);
    expect(sha(text('tools/c98_era5_model_levels.py')), 'the tool changed without running it again').toBe(report.extraction_tool_sha256);
    expect([...top.keys()]).toEqual([...below.keys()]);
    expect([top.size, report.hours, face.length]).toEqual([16, 16, 19]);
    for (const levels of top.values()) {
      expect(levels).toHaveLength(18);
      levels.forEach((l, i) => expect(l.p).toBeCloseTo((face[17 - i] + face[18 - i]) / 2, 3));
    }
  });

  it('have the wind of the pressure levels at 1 and 2 hPa', () => expect(windProblems(top)).toEqual([]));

  it('have heights that rise and fit the temperatures', () => expect(heightProblems(top)).toEqual([]));

  it('counterexamples are found', () => {
    expect(heightProblems(changed((l) => [...l].reverse())).length).toBe(16 * 17);
    expect(windProblems(changed((l) => [...l].reverse())).length).toBe(32);
    const shift = (key: 'zh' | 'u', l: Level[]): Level[] => l.map((x, i) => ({ ...x, [key]: l[Math.min(i + 1, l.length - 1)][key] }));
    expect(heightProblems(changed((l) => shift('zh', l))).length).toBeGreaterThan(16 * 15);
    expect(windProblems(changed((l) => shift('u', l))).length).toBeGreaterThan(16);
    expect(sha(text(FLIGHTS).replace('6.545', '6.546'))).not.toBe(report.table_sha256);
  });
});

/** Largest difference [m/s] of the mean winds of a month at 1 hPa between the two tables, month by month. */
function monthlyGaps(levels: Row[]): number[] {
  const fixed = table(text('data/reference/era5/climatology_monthly_levels.csv')).filter((r) => r.level_hPa === '1');
  return fixed.map((there) => {
    const own = levels.filter((r) => r.month === there.month);
    const k = own.findIndex((r, i) => i + 1 < own.length && Number(r.p_Pa) >= 100 && Number(own[i + 1].p_Pa) <= 100);
    const s = Math.log(100 / Number(own[k].p_Pa)) / Math.log(Number(own[k + 1].p_Pa) / Number(own[k].p_Pa));
    return Math.max(...['u_ms_mean', 'v_ms_mean'].map((c) => Math.abs(Number(own[k][c]) + s * (Number(own[k + 1][c]) - Number(own[k][c])) - Number(there[c]))));
  });
}

/** Rows of a month whose numbers cannot be a mean, a spread and percentiles of the same values. */
function spreadProblems(rows: Row[]): string[] {
  return rows.flatMap((r) => ['t_K', 'u_ms', 'v_ms'].flatMap((c) => {
    const [mean, std, low, middle, high] = ['mean', 'std', 'p05', 'p50', 'p95'].map((k) => Number(r[`${c}_${k}`]));
    return std > 0 && low < middle && middle < high && low < mean && mean < high ? [] : [`month ${r.month} level ${r.model_level} ${c}`];
  }));
}

const meansOf = (rows: Row[]): Hours => hoursOf(
  rows.map((r) => ({ flight: 'month', valid_time_utc: r.month, zh_m: r.zh_mean_m, t_K: r.t_K_mean, u_ms: r.u_ms_mean, v_ms: r.v_ms_mean, p_Pa: r.p_Pa })),
  (r) => Number(r.p_Pa),
);

describe('C98 ERA5 model levels month by month, 2021 to 2025', () => {
  const rows = table(text(MONTHS));

  it('the mean heights fit the mean temperatures, and every spread is one', () => {
    expect(meansOf(rows).size).toBe(12);
    expect(heightProblems(meansOf(rows))).toEqual([]);
    expect(spreadProblems(rows)).toEqual([]);
  });

  it('counterexamples are found: the height of the neighbour, percentiles exchanged, no spread', () => {
    const at = (month: string, level: string, change: (r: Row, i: number) => Row) => rows.map((r, i) => (r.month === month && r.model_level === level ? change(r, i) : r));
    for (const level of ['2', '9', '17']) {
      const found = heightProblems(meansOf(at('7', level, (r, i) => ({ ...r, zh_mean_m: rows[i + 1].zh_mean_m }))));
      expect(found.length).toBeGreaterThanOrEqual(1);
      expect(found.every((x) => x.startsWith('month 7 '))).toBe(true);
    }
    expect(spreadProblems(at('7', '3', (r) => ({ ...r, u_ms_p05: r.u_ms_p50, u_ms_p50: r.u_ms_p05 })))).toEqual(['month 7 level 3 u_ms']);
    expect(spreadProblems(at('7', '3', (r) => ({ ...r, v_ms_std: '0' })))).toEqual(['month 7 level 3 v_ms']);
  });

  it('belong to their report: all hours, one tool, the same layers as the lift-offs', () => {
    expect(sha(text(MONTHS))).toBe(monthly.table_sha256);
    expect(monthly.extraction_tool_sha256).toBe(report.extraction_tool_sha256);
    expect(monthly.face_pressure_pa).toEqual(face);
    expect(Object.keys(monthly.months)).toHaveLength(60);
    expect(rows).toHaveLength(12 * 18);
    const hours = table(text('data/reference/era5/climatology_monthly_levels.csv')).filter((r) => r.level_hPa === '1').map((r) => r.n);
    expect(rows.filter((r) => r.model_level === '18').map((r) => r.n)).toEqual(hours);
    expect(hours.reduce((a, n) => a + Number(n), 0)).toBe(monthly.hours);
  });

  it('every hour has the wind of 1 hPa, rising heights and thicknesses that fit', () => {
    expect(Math.max(monthly.largest_difference_at_1_hpa.u_ms.value, monthly.largest_difference_at_1_hpa.v_ms.value)).toBeLessThanOrEqual(WIND_TOLERANCE);
    expect(monthly.hours_with_heights_out_of_order).toBe(0);
    expect(monthly.largest_hydrostatic_difference).toBeLessThanOrEqual(THICKNESS_TOLERANCE);
  });

  it('the mean of each month is that of the pressure levels at 1 hPa', () => expect(Math.max(...monthlyGaps(rows))).toBeLessThanOrEqual(WIND_TOLERANCE));

  it('counterexamples are found: levels in the reverse order, one level off, another month', () => {
    const levels = [...new Set(rows.map((r) => r.month))].map((m) => rows.filter((r) => r.month === m));
    const wind = (r: Row) => ({ u_ms_mean: r.u_ms_mean, v_ms_mean: r.v_ms_mean });
    const reversed = levels.flatMap((l) => l.map((r, i) => ({ ...r, ...wind(l[17 - i]) })));
    const off = levels.flatMap((l) => l.map((r, i) => ({ ...r, ...wind(l[Math.min(i + 1, 17)]) })));
    const later = levels.flatMap((l, m) => l.map((r, i) => ({ ...r, ...wind(levels[(m + 1) % 12][i]) })));
    for (const wrong of [reversed, off, later]) expect(Math.max(...monthlyGaps(wrong))).toBeGreaterThan(WIND_TOLERANCE);
  });
});
