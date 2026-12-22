// C76 — actual space-weather inputs for the entry of each flight.
// Pass: for Flights 10, 11, 13, 15 the entry UTC (launch UTC + the
// entry-interface mission time of interface_states) falls on the day whose
// CelesTrak row supplies f107a (F10.7_OBS_CENTER81) and ap (AP_AVG), and
// f107 is F10.7_OBS of the previous day (the NRLMSISE-00 input definitions,
// official Fortran header); values equal the stored CSV rows exactly; the
// indices depend on the launch time, which is sourced from the SpaceX
// mission page for Flights 10, 11, 13 and unofficial (GCAT) for Flight 15
// (C130, Gemini G-02). Flight 15's f107a is the exception (D-104, review
// D-104-1): its 81-day window reaches past the CelesTrak download, so it is
// the mean of F10.7_OBS over the observed (F10.7_DATA_TYPE = OBS) rows of
// data/reference/space_weather/celestrak/sw_rows_d104.csv, to the 0.05 sfu
// of its one printed decimal, not the CENTER81 column (which mixes in
// predicted days).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const doc = parse(readFileSync(root('data/entry.yaml'), 'utf8'));
const lines = readFileSync(root('data/reference/space_weather/celestrak_sw_rows.csv'), 'utf8').trim().split('\n');
const head = lines[0].split(',');
const rows = new Map(lines.slice(1).map((l) => {
  const c = l.split(',');
  return [c[0], Object.fromEntries(head.map((h, i) => [h, c[i]]))] as const;
}));
const d104Lines = readFileSync(root('data/reference/space_weather/celestrak/sw_rows_d104.csv'), 'utf8').trim().split('\n');
const d104Head = d104Lines[0].split(',');
const d104 = d104Lines.slice(1).map((l) => Object.fromEntries(l.split(',').map((c, i) => [d104Head[i], c])) as Record<string, string>);
const launchDate = { flight10: '2025-08-26', flight11: '2025-10-13', flight13: '2026-07-24', flight15: '2026-11-13' } as const;

describe('C76 space weather at entry', () => {
  for (const [k, d] of Object.entries(launchDate)) {
    it(`${k}: indices of the entry day`, () => {
      const sw = doc.space_weather[k];
      expect(sw.launch_utc_seconds_of_day.status).toBe(k === 'flight15' ? 'unofficial' : 'sourced');
      const ms = Date.parse(`${d}T00:00:00Z`) + (sw.launch_utc_seconds_of_day.value + doc.interface_states[k].t_plus.value) * 1000;
      const day = new Date(ms).toISOString().slice(0, 10);
      const prev = new Date(Date.parse(`${day}T00:00:00Z`) - 86400000).toISOString().slice(0, 10);
      const r = rows.get(day), p = rows.get(prev);
      expect(r, day).toBeDefined();
      expect(p, prev).toBeDefined();
      expect(sw.f107.value).toBe(Number(p!['F10.7_OBS']));
      if (k === 'flight15') {
        const obs = d104.filter((x) => x['F10.7_DATA_TYPE'] === 'OBS').map((x) => Number(x['F10.7_OBS']));
        expect(obs.length).toBeGreaterThan(0);
        const mean = obs.reduce((a, b) => a + b, 0) / obs.length;
        expect(Math.abs(sw.f107a.value - mean)).toBeLessThanOrEqual(0.05);
      } else {
        expect(sw.f107a.value).toBe(Number(r!['F10.7_OBS_CENTER81']));
      }
      expect(sw.ap.value).toBe(Number(r!['AP_AVG']));
      for (const x of ['f107', 'f107a', 'ap']) expect(sw[x].depends_on).toEqual([`space_weather.${k}.launch_utc_seconds_of_day`]);
    });
  }
});
