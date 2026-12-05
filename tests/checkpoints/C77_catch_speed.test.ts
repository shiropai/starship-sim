// C77 part 1 — booster speed through the Flight 7 tower catch, from the
// official webcast overlay (spec §16.3 C77, §16.6 A11).
// Pass: the values in data/tower.yaml `measured` are reproduced from the
// stored overlay readings by the method of tools/catch_speed.py (least-squares
// line with iterative 3σ clipping on T+399–409 and T+411–413.3; zero time =
// first 0 km/h reading followed by ≤ 1 km/h for 1 s; mean speed of the 1.5 s
// before it): decelerations within 0.001 m/s², zero time within 0.01 s, final
// speed within 0.01 m/s; the fit residuals stay within the 1 km/h display
// step (RMS < 1 km/h) once misreads are clipped; ≥ 90 % of frames were read.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const tower = parse(readFileSync(root('data/tower.yaml'), 'utf8'));
const d = JSON.parse(readFileSync(root('data/reference/webcast/f7_catch_speed_overlay.json'), 'utf8'));
const pts: [number, number][] = d.rows.filter((r: { speed_kmh: number | null }) => r.speed_kmh !== null).map((r: { t_video: number; speed_kmh: number }) => [r.t_video + d.offset_s, r.speed_kmh]);

function fit(p: [number, number][]) {
  for (;;) {
    const n = p.length;
    const mt = p.reduce((s, [t]) => s + t, 0) / n;
    const ms = p.reduce((s, [, v]) => s + v, 0) / n;
    const sxx = p.reduce((s, [t]) => s + (t - mt) ** 2, 0);
    const b = p.reduce((s, [t, v]) => s + (t - mt) * (v - ms), 0) / sxx;
    const a = ms - b * mt;
    const rms = Math.sqrt(p.reduce((s, [t, v]) => s + (v - a - b * t) ** 2, 0) / (n - 2));
    const keep = p.filter(([t, v]) => Math.abs(v - a - b * t) <= 3 * rms);
    if (keep.length === n) return { decel: -b / 3.6, rms };
    p = keep;
  }
}

describe('C77 Flight 7 booster catch speed', () => {
  const m = tower.measured;
  it('enough frames were read', () => {
    expect(pts.length / d.rows.length).toBeGreaterThanOrEqual(0.9);
  });
  it('decelerations reproduced', () => {
    const a = fit(pts.filter(([t]) => t >= 399 && t <= 409));
    const b = fit(pts.filter(([t]) => t >= 411 && t <= 413.3));
    expect(Math.abs(a.decel - m.flight7_decel_3_engine.value)).toBeLessThan(0.001);
    expect(Math.abs(b.decel - m.flight7_decel_final.value)).toBeLessThan(0.001);
    expect(a.rms).toBeLessThan(1);
    expect(b.rms).toBeLessThan(1);
  });
  it('zero time and final approach speed reproduced', () => {
    const z = pts.find(([t, v]) => v === 0 && pts.every(([tt, x]) => tt < t || tt > t + 1 || x <= 1));
    expect(z).toBeDefined();
    expect(Math.abs(z![0] - m.flight7_speed_zero_time.value)).toBeLessThan(0.01);
    const last = pts.filter(([t]) => t >= z![0] - 1.5 && t < z![0]).map(([, v]) => v);
    const mean = last.reduce((s, v) => s + v, 0) / last.length / 3.6;
    expect(Math.abs(mean - m.flight7_final_approach_speed.value)).toBeLessThan(0.01);
  });
});
