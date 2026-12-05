// C76 — entry-interface state from the official webcasts (spec §16.3 C76,
// §16.6 A10).
// Pass: for Flights 10, 11 (Block 2) and 13, 15 (V3), the state written in
// data/entry.yaml (interface_states) is reproduced from the stored overlay
// readings (data/reference/webcast/*_entry_overlay.json) by the method of
// tools/entry_interface.py: mission time = frame + median(clock − frame);
// quadratic least-squares fit of the 110–135 km altitude readings; crossing of
// interface_altitude (121.92 km, 400,000 ft); line fit of the speed within
// ±30 s; γ = asin(ḣ/v). Time within 0.1 s, speed within 0.05 m/s, ḣ within
// 0.05 m/s, γ within 0.0005°. The altitude-fit residual must be the 1 km
// display rounding (RMS 0.25–0.35 km), and each flight uses only its own
// webcast. The overlay speed must be shown to be Earth-relative (orbit check).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const doc = parse(readFileSync(root('data/entry.yaml'), 'utf8'));
const st = doc.interface_states;
type Row = { frame: number; speed: number | null; altitude: number | null; clock: number | null };

function lstsq(pts: [number, number][], deg: number) {
  const n = deg + 1;
  const t0 = pts[0][0];
  const a = Array.from({ length: n }, () => Array(n).fill(0));
  const b = Array(n).fill(0);
  for (const [t, y] of pts) {
    const x = t - t0;
    for (let i = 0; i < n; i++) {
      b[i] += y * x ** i;
      for (let j = 0; j < n; j++) a[i][j] += x ** (i + j);
    }
  }
  for (let i = 0; i < n; i++)
    for (let k = i + 1; k < n; k++) {
      const f = a[k][i] / a[i][i];
      for (let j = i; j < n; j++) a[k][j] -= f * a[i][j];
      b[k] -= f * b[i];
    }
  const c = Array(n).fill(0);
  for (let i = n - 1; i >= 0; i--) {
    let s = b[i];
    for (let j = i + 1; j < n; j++) s -= a[i][j] * c[j];
    c[i] = s / a[i][i];
  }
  const res = pts.map(([t, y]) => y - c.reduce((s, ci, i) => s + ci * (t - t0) ** i, 0));
  return { c, t0, rms: Math.sqrt(res.reduce((s, r) => s + r * r, 0) / (pts.length - n)) };
}

function interfaceState(file: string, eiKm: number) {
  const rows: Row[] = JSON.parse(readFileSync(root(file), 'utf8')).rows;
  const offs = rows.filter((r) => r.clock !== null).map((r) => (r.clock as number) - r.frame).sort((x, y) => x - y);
  const off = offs[Math.floor(offs.length / 2)];
  const pts = rows
    .filter((r) => r.altitude !== null && r.altitude >= 110 && r.altitude <= 135)
    .map((r) => [r.frame + off, r.altitude as number] as [number, number]);
  const h = lstsq(pts, 2);
  let t = h.t0;
  for (let k = 0; k < 50; k++) {
    const x = t - h.t0;
    t -= (h.c[0] + h.c[1] * x + h.c[2] * x * x - eiKm) / (h.c[1] + 2 * h.c[2] * x);
  }
  const hdot = (h.c[1] + 2 * h.c[2] * (t - h.t0)) * 1000;
  const sp = rows
    .filter((r) => r.speed !== null && Math.abs(r.frame + off - t) <= 30)
    .map((r) => [r.frame + off, r.speed as number] as [number, number]);
  const s = lstsq(sp, 1);
  const v = (s.c[0] + s.c[1] * (t - s.t0)) / 3.6;
  return { t, v, hdot, gamma: (Math.asin(hdot / v) * 180) / Math.PI, rms: h.rms };
}

const flights = { flight10: 'f10', flight11: 'f11', flight13: 'f13', flight15: 'f15' } as const;

describe('C76 entry-interface state from the webcasts', () => {
  for (const [key, f] of Object.entries(flights)) {
    it(`${key}: state reproduced from its own webcast readings`, () => {
      const e = st[key];
      const src = `${f.toUpperCase()}_WEBCAST`;
      for (const k of ['t_plus', 'speed', 'altitude_rate']) expect(e[k].sources).toEqual([src]);
      expect(doc.sources[src].title).toContain(`${f}_entry_overlay.json`);
      const r = interfaceState(`data/reference/webcast/${f}_entry_overlay.json`, st.interface_altitude.value / 1000);
      expect(Math.abs(r.t - e.t_plus.value)).toBeLessThan(0.1);
      expect(Math.abs(r.v - e.speed.value)).toBeLessThan(0.05);
      expect(Math.abs(r.hdot - e.altitude_rate.value)).toBeLessThan(0.05);
      expect(Math.abs(r.gamma - e.flight_path_angle.value)).toBeLessThan(0.0005);
      expect(r.rms).toBeGreaterThan(0.25);
      expect(r.rms).toBeLessThan(0.35);
    });
  }

  it('configurations follow §16.6 A10 (Block 2: 10, 11; V3: 13, 15)', () => {
    expect([st.flight10.config, st.flight11.config, st.flight13.config, st.flight15.config]).toEqual(['block2', 'block2', 'v3', 'v3']);
  });

  it('the overlay speed is not inertial (Flight 15 orbit check)', () => {
    const mu = 3.986004418e14;
    const r = 6371e3 + 259e3; // mean Earth radius, as in the note
    const v = 26433 / 3.6;
    const a = 1 / (2 / r - (v * v) / mu);
    expect(a / 1000).toBeCloseTo(6009, 0);
    expect(a).toBeLessThan(6371e3);
    expect(doc.sources.F15_WEBCAST.title).toContain('SPEED 26433 km/h, ALTITUDE 259 km');
  });

  it('interface altitude is 400,000 ft', () => {
    expect(st.interface_altitude.value).toBeCloseTo(400000 * 0.3048, 6);
  });
});
