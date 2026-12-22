// C78 — ascent inputs from physics and the same flight (spec C78).
// Pass: data/ascent.yaml passes the data audit with no violations, holds no
// stand-in value (no `value: null` entry), labels no physical quantity design, takes thrust and Isp from
// the L1 engine model (simulated, with method and inputs) and the separation
// state from the Flight 10 webcast (sourced, F10_WEBCAST).
import { auditDataFile } from '../support/data_audit';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';

const text: string = readFileSync(fileURLToPath(new URL('../../data/ascent.yaml', import.meta.url)), 'utf8');
const doc = parse(text);
const file = (rel: string): string => readFileSync(fileURLToPath(new URL(`../../${rel}`, import.meta.url)), 'utf8');

it('C78 ascent inputs have a physical basis', () => {
  const r = auditDataFile('ascent', doc);
  expect(r.errors).toEqual([]);
  expect(r.violations).toEqual([]);
  // Every parameter has a value and no stand-in key (walk the parsed object,
  // not the raw text, so quoting or other spellings cannot slip through).
  const bad: string[] = [];
  const walk = (n: unknown, path: string) => {
    if (n && typeof n === 'object' && !Array.isArray(n)) {
      const o = n as Record<string, unknown>;
      if ('value' in o && (o.value === null || o.value === undefined)) bad.push(`${path}: value is null`);
      if (['place', 'holder'].join('') in o) bad.push(`${path}: stand-in key`);
      for (const [k, v] of Object.entries(o)) walk(v, path ? `${path}.${k}` : k);
    }
  };
  walk(doc, '');
  expect(bad).toEqual([]);
  for (const v of ['vehicle', 'vehicle_v3']) {
    for (const k of ['thrust', 'isp_vac']) {
      expect(doc[v][k].status, `${v}.${k}`).toBe('simulated');
      expect(String(doc[v][k].method).length).toBeGreaterThan(20);
    }
  }
  for (const k of ['altitude', 'speed']) {
    expect(doc.initial_state[k].status).toBe('sourced');
    expect(doc.initial_state[k].sources).toContain('F10_WEBCAST');
  }
  expect(doc.target.cutoff_altitude.sources).toContain('F10_WEBCAST');
});

// Ruling 37 sections 5 and 6. Pass: the start state and the cutoff altitude
// follow from the stored Flight 10 readings (last sample with both numbers
// before separation; first second in which the speed no longer rises), and the
// launch azimuth is the south-east solution of sin(az) = cos(i) / cos(phi0),
// with an FAA document as the source of the side. The north-east solution and
// the Flight 11 state must be rejected.
type Row = { speed: number | null; altitude: number | null; clock: number };
const overlay = JSON.parse(file('data/reference/webcast/f10_ascent_end_overlay.json')) as { separation: { rows: Row[] }; seco: { rows: Row[] } };
const rad = Math.PI / 180;

function startProblems(state: { altitude: number; speed: number; flightPath: number; cutoffAltitude: number }): string[] {
  const read = overlay.separation.rows.filter((r) => r.speed !== null && r.altitude !== null) as { speed: number; altitude: number; clock: number }[];
  const last = read[read.length - 1];
  const before = read.find((r) => r.clock === last.clock - 6)!;
  const speed = last.speed / 3.6;
  const climb = ((last.altitude - before.altitude) * 1000) / (last.clock - before.clock);
  const seco = overlay.seco.rows.find((r, k, all) => k > 0 && r.speed !== null && all.slice(k + 1).every((x) => x.speed === null || x.speed <= r.speed!))!;
  const out: string[] = [];
  if (Math.abs(state.altitude - last.altitude * 1000) > 1e-6) out.push('altitude');
  if (Math.abs(state.speed - speed) > 0.05) out.push('speed');
  if (Math.abs(state.flightPath - Math.asin(climb / speed) / rad) > 0.05) out.push('flight path');
  if (state.cutoffAltitude !== seco.altitude! * 1000) out.push('cutoff altitude');
  return out;
}

it('C78 the start state and cutoff altitude are the stored Flight 10 readings', () => {
  const s = doc.initial_state;
  const state = { altitude: s.altitude.value, speed: s.speed.value, flightPath: s.flight_path.value, cutoffAltitude: doc.target.cutoff_altitude.value };
  expect(startProblems(state)).toEqual([]);
  expect(startProblems({ ...state, altitude: 58000, speed: 1273.9, flightPath: 35.1 })).toEqual(['altitude', 'speed', 'flight path']);
});

function azimuthProblems(azimuth: number, latitude: number): string[] {
  const vehicle = parse(file('data/vehicle.yaml'));
  const inclination = vehicle.flights.flight10.orbit.inclination.value * rad;
  const pad = vehicle.launch_site.starbase_latitude.value as number;
  const southEast = 180 - Math.asin(Math.cos(inclination) / Math.cos(pad * rad)) / rad;
  const downrange = 70_000 / 6_371_000 / rad;
  const out: string[] = [];
  if (Math.abs(azimuth - southEast) > 1e-3) out.push('azimuth');
  if (Math.abs(latitude - (pad + downrange * Math.cos(azimuth * rad))) > 1e-3) out.push('latitude');
  return out;
}

it('C78 the launch azimuth is the sourced south-east solution', () => {
  const az = doc.target.launch_azimuth;
  expect(az.sources).toContain('FAA_TEA2026');
  expect(doc.sources.FAA_TEA2026.kind).toBe('primary');
  expect(azimuthProblems(az.value, doc.initial_state.latitude.value)).toEqual([]);
  expect(azimuthProblems(180 - az.value, doc.initial_state.latitude.value)).toEqual(['azimuth', 'latitude']);
});
