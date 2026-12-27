// C76 — actual space-weather inputs for the entry of each flight (D-111: GFZ).
// Pass: for Flights 10, 11, 13, 15 the entry UTC (launch UTC + the
// entry-interface mission time of interface_states) falls on the msis_day,
// and the inputs equal those recomputed from the GFZ Potsdam rows in
// data/reference/space_weather/gfz/kp_ap_f107_rows_d111.csv by
// tools/c44_gfz_compare.mjs msisInputs: f107 the observed F10.7 (not the 1 AU
// adjusted one) of the previous day and ap the daily Ap of the day, exactly;
// f107a the mean observed F10.7 over the 81 days centred on the day, to the
// 0.05 sfu of its one printed decimal, every one of the 81 days observed (the
// NRLMSISE-00 input definitions, official Fortran header). The indices depend
// on the launch time, sourced from the SpaceX mission page for Flights 10, 11,
// 13 and unofficial (GCAT) for Flight 15 (C130, Gemini G-02). Flights 10,
// 11 and 15 also carry their liftoff-day inputs (flight<N>_liftoff; supervisor
// test-review-2026-12-22-b section 16, ruling 109), on the UTC day of liftoff.
// Counterexamples: inputs of the day after the entry day, and the 1 AU
// adjusted flux, are rejected by the same check.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
// @ts-expect-error untyped .mjs tool
import { gfzRows, GFZ_ROWS_D111, msisInputs, shiftDay } from '../../tools/c44_gfz_compare.mjs';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const doc = parse(readFileSync(root('data/entry.yaml'), 'utf8'));
const gfz = gfzRows(root(GFZ_ROWS_D111));
const launchDate = { flight10: '2025-08-26', flight11: '2025-10-13', flight13: '2026-07-24', flight15: '2026-11-13' } as const;

type Sw = { f107: number; f107a: number; ap: number };
const stored = (k: string): Sw => ({ f107: doc.space_weather[k].f107.value, f107a: doc.space_weather[k].f107a.value, ap: doc.space_weather[k].ap.value });
/** Errors of the inputs against GFZ for `day`; `rows` may be altered for a counterexample. */
function errors(day: string, sw: Sw, rows = gfz): string[] {
  let g;
  try {
    g = msisInputs(day, rows);
  } catch (err) {
    return [String(err)];
  }
  const e: string[] = [];
  if (g.observed_days !== 81) e.push(`${day}: ${g.observed_days} observed days`);
  if (sw.f107 !== g.f107) e.push(`${day}: f107 ${sw.f107} vs ${g.f107}`);
  if (Math.abs(sw.f107a - g.f107a) > 0.05) e.push(`${day}: f107a ${sw.f107a} vs ${g.f107a}`);
  if (sw.ap !== g.ap) e.push(`${day}: ap ${sw.ap} vs ${g.ap}`);
  return e;
}

describe('C76 space weather at entry (GFZ)', () => {
  for (const [k, d] of Object.entries(launchDate)) {
    it(`${k}: indices of the entry day`, () => {
      const sw = doc.space_weather[k];
      expect(sw.launch_utc_seconds_of_day.status).toBe(k === 'flight15' ? 'unofficial' : 'sourced');
      const ms = Date.parse(`${d}T00:00:00Z`) + (sw.launch_utc_seconds_of_day.value + doc.interface_states[k].t_plus.value) * 1000;
      const day = new Date(ms).toISOString().slice(0, 10);
      expect(String(sw.msis_day)).toBe(day);
      expect(errors(day, stored(k))).toEqual([]);
      for (const x of ['f107', 'f107a', 'ap']) {
        expect(sw[x].depends_on).toEqual([`space_weather.${k}.launch_utc_seconds_of_day`]);
        expect(sw[x].sources).toEqual(['GFZ_KP_AP_F107', 'MSIS_FORTRAN']);
      }
      // Counterexample: the next day's inputs.
      expect(errors(shiftDay(day, 1), stored(k)).length).toBeGreaterThan(0);
    });
  }

  for (const k of ['flight10', 'flight11', 'flight15'] as const) {
    it(`${k}_liftoff: indices of the liftoff day`, () => {
      const sw = doc.space_weather[`${k}_liftoff`];
      const ms = Date.parse(`${launchDate[k]}T00:00:00Z`) + doc.space_weather[k].launch_utc_seconds_of_day.value * 1000;
      const day = new Date(ms).toISOString().slice(0, 10);
      expect(String(sw.msis_day)).toBe(day);
      expect(day).not.toBe(String(doc.space_weather[k].msis_day));
      expect(errors(day, stored(`${k}_liftoff`))).toEqual([]);
      for (const x of ['f107', 'f107a', 'ap']) expect(sw[x].depends_on).toEqual([`space_weather.${k}.launch_utc_seconds_of_day`]);
    });
  }

  it('counterexample: the 1 AU adjusted flux is rejected', () => {
    const adjusted = new Map([...gfz].map(([d, r]) => [d, { ...r, F107obs: r.F107adj }]));
    for (const k of Object.keys(launchDate)) expect(errors(String(doc.space_weather[k].msis_day), stored(k), adjusted).length, k).toBeGreaterThan(0);
  });
});
