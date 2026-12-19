// C76 / C105 — space-weather inputs of Flights 7, 8, 9, 12 and 14 (Duet D-97;
// supervisor round 7 follow-up 3, D-86 review 1 R2).
// Pass (fixed before the values were written): for each of the five flights
//  - the flight day is the UTC day of liftoff, from the SpaceX flight page
//    quote in data/reference/clouds/products.yaml (these flights have no
//    entry interface state in entry.yaml, so there is no entry day);
//  - f107 equals F10.7_OBS of the day before, f107a F10.7_OBS_CENTER81 of the
//    day, ap AP_AVG of the day (the NRLMSISE-00 input definitions already used
//    for Flights 10, 11, 13 and 15), exactly, from the CelesTrak rows copied
//    to data/reference/space_weather/celestrak/sw_rows_d97.csv, every row of
//    data type OBS;
//  - the rows file is the one the manifest names (SHA-256), holds only the
//    flight days and their neighbours, and has CelesTrak's header;
//  - each value cites CelesTrak and the MSIS header.
// Counterexamples rejected by the same check: Flight 13's inputs (what the
// D-86 tests borrowed), F10.7 of the flight day instead of the day before,
// and the 1 AU adjusted flux in place of the observed one.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const dir = 'data/reference/space_weather/celestrak/';
const doc = parse(readFileSync(root('data/entry.yaml'), 'utf8'));
const clouds = parse(readFileSync(root('data/reference/clouds/products.yaml'), 'utf8'));
const manifest = parse(readFileSync(root(`${dir}manifest.yaml`), 'utf8'));
const rowsText = readFileSync(root(`${dir}sw_rows_d97.csv`), 'utf8');
const lines = rowsText.trim().split('\n');
const head = lines[0].split(',');
const rows = new Map(lines.slice(1).map((l) => {
  const c = l.split(',');
  return [c[0], Object.fromEntries(head.map((h, i) => [h, c[i]]))] as const;
}));
const FLIGHTS = ['flight7', 'flight8', 'flight9', 'flight12', 'flight14'];
const shift = (day: string, n: number) => new Date(Date.parse(`${day}T00:00:00Z`) + n * 86400000).toISOString().slice(0, 10);
const flightDay = (k: string) => new Date(Date.parse(clouds.flights[k].launch.utc)).toISOString().slice(0, 10);

type Sw = { f107: number; f107a: number; ap: number };
/** Errors of one flight's inputs against the CelesTrak rows of its flight day. */
function errors(k: string, sw: Sw, obs = 'F10.7_OBS'): string[] {
  const e: string[] = [];
  const day = flightDay(k), prev = shift(day, -1);
  const r = rows.get(day), p = rows.get(prev);
  if (!r || !p) return [`${k}: no CelesTrak row for ${prev} or ${day}`];
  if (sw.f107 !== Number(p[obs])) e.push(`${k}: f107 ${sw.f107} vs ${obs} of ${prev} ${p[obs]}`);
  if (sw.f107a !== Number(r['F10.7_OBS_CENTER81'])) e.push(`${k}: f107a ${sw.f107a} vs CENTER81 of ${day} ${r['F10.7_OBS_CENTER81']}`);
  if (sw.ap !== Number(r.AP_AVG)) e.push(`${k}: ap ${sw.ap} vs AP_AVG of ${day} ${r.AP_AVG}`);
  return e;
}
const stored = (k: string): Sw => ({ f107: doc.space_weather[k].f107.value, f107a: doc.space_weather[k].f107a.value, ap: doc.space_weather[k].ap.value });

describe('C76 space weather of Flights 7, 8, 9, 12, 14 (D-97)', () => {
  it('the rows file is the one the manifest names', () => {
    expect(createHash('sha256').update(rowsText).digest('hex')).toBe(manifest.rows_sha256);
    expect(manifest.file.url).toBe('https://celestrak.org/SpaceData/SW-All.csv');
    expect(manifest.file.sha256).toMatch(/^[0-9a-f]{64}$/);
    expect(head.slice(0, 3)).toEqual(['DATE', 'BSRN', 'ND']);
    for (const h of ['AP_AVG', 'F10.7_OBS', 'F10.7_ADJ', 'F10.7_DATA_TYPE', 'F10.7_OBS_CENTER81']) expect(head).toContain(h);
    const want = new Set(FLIGHTS.flatMap((k) => [-1, 0, 1].map((n) => shift(flightDay(k), n))));
    expect([...rows.keys()].sort()).toEqual([...want].sort());
    for (const [d, r] of rows) expect(r['F10.7_DATA_TYPE'], d).toBe('OBS');
    for (const k of FLIGHTS) expect(manifest.launch_days[k].launch_utc).toBe(clouds.flights[k].launch.utc);
  });

  for (const k of FLIGHTS) {
    it(`${k}: inputs of the flight day`, () => {
      // No entry interface state, so the launch UTC day is the flight day.
      expect(doc.interface_states?.[k]).toBeUndefined();
      expect(errors(k, stored(k))).toEqual([]);
      for (const x of ['f107', 'f107a', 'ap']) {
        const v = doc.space_weather[k][x];
        expect(v.status).toBe('sourced');
        expect(v.sources).toEqual(['CELESTRAK_SW', 'MSIS_FORTRAN']);
        expect(v.note).toContain('sw_rows_d97.csv');
      }
      console.log(`C76 D-97 ${k}: flight day ${flightDay(k)}, f107 ${stored(k).f107}, f107a ${stored(k).f107a}, ap ${stored(k).ap}`);
    });
  }

  it('counterexamples are rejected', () => {
    const f13 = stored('flight13');
    for (const k of FLIGHTS) {
      // Another day's inputs (Flight 13, borrowed by the D-86 tests).
      expect(errors(k, f13).length, `${k}: Flight 13 inputs accepted`).toBeGreaterThan(0);
      // F10.7 of the flight day itself instead of the day before.
      const r = rows.get(flightDay(k))!;
      expect(errors(k, { ...stored(k), f107: Number(r['F10.7_OBS']) }).length, `${k}: same-day F10.7 accepted`).toBeGreaterThan(0);
      // The adjusted flux in place of the observed one.
      expect(errors(k, stored(k), 'F10.7_ADJ').length, `${k}: adjusted flux accepted`).toBeGreaterThan(0);
    }
  });
});
