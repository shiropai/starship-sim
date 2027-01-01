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
const FLIGHTS = 'data/reference/era5/flight_day_model_levels.csv';
const report = JSON.parse(text('data/reports/c98_era5_model_levels_flights.json')) as {
  extraction_tool_sha256: string; table_sha256: string; face_pressure_pa: number[]; hours: number;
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
