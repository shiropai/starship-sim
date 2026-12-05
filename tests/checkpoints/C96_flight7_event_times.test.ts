// C96 (part 1, P0) — Flight 7 event times from the official webcast (spec
// §16.9 C96; external audit §2.3 item 1, supervisor verification #15).
// Pass: (1) no Flight 7 event time is `sourced` on Wikipedia (S6) or on the
// timeline-less SpaceX page (S6a); every sourced one cites F7_WEBCAST;
// (2) each webcast value equals the engine-icon transition in
// data/reports/f7_engine_events.json it is defined by (to 0.01 s), and the
// catch time equals the C77 speed-zero time in tower.yaml; (3) the events are
// in flight order; (4) the values the webcast cannot show stay unofficial
// with a search log. Remaining C96 items (pad coordinates, UTC launch times,
// planned timelines, Flight 11 orbit, perigee range, space weather) follow.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
const v = parse(readFileSync(`${root}data/vehicle.yaml`, 'utf8'));
const tower = parse(readFileSync(`${root}data/tower.yaml`, 'utf8'));
const ev = v.flights.flight7.events as Record<string, { value: number; status: string; sources: string[]; search_log?: string }>;
const rep = JSON.parse(readFileSync(`${root}data/reports/f7_engine_events.json`, 'utf8')).videos;
const asc = rep['f7_ascent_1080.mp4'];
const cat = rep['f7_catch_1080.mp4'];
type Tr = { from: number; to: number; t_plus_s: number; accepted: boolean };
const find = (list: Tr[], from: number, to: number) => {
  const e = list.find((x) => x.accepted && x.from === from && x.to === to);
  expect(e, `transition ${from} -> ${to}`).toBeDefined();
  return e!.t_plus_s;
};

describe('C96 Flight 7 event times', () => {
  it('no event time is sourced on Wikipedia or on the page without a timeline', () => {
    for (const [k, e] of Object.entries(ev)) {
      if (e.status === 'sourced') expect(e.sources, k).toEqual(['F7_WEBCAST']);
      else {
        expect(e.status, k).toBe('unofficial');
        expect(e.search_log?.length ?? 0, k).toBeGreaterThan(0);
      }
    }
    expect(v.sources.F7_WEBCAST.kind).toBe('primary');
  });

  it('webcast values equal the engine-icon transitions they are defined by', () => {
    expect(asc.booster_dots).toBe(33);
    expect(asc.ship_dots).toBe(6);
    const near = (a: number, b: number) => expect(Math.abs(a - b)).toBeLessThanOrEqual(0.01);
    // Re-audit #28: debounced clock, tick count within 5 % of the expected one.
    for (const r of [asc, cat]) expect(Math.abs(r.clock.missing_or_extra)).toBeLessThanOrEqual(0.05 * r.clock.expected_ticks);
    // Re-audit #29: implausible icon readings are rejected, never used.
    const rejected = [...asc.ship, ...asc.booster, ...cat.booster].filter((e: Tr) => !e.accepted);
    expect(rejected.some((e: Tr) => e.t_plus_s > 97 && e.t_plus_s < 99)).toBe(true); // background through the hollow Ship icon
    expect(rejected.some((e: Tr) => e.t_plus_s > 419)).toBe(true); // icons fading after the catch
    for (const e of [...asc.ship, ...asc.booster, ...cat.booster] as Tr[]) if (e.accepted) expect([0, 3, 6, 12, 13, 33]).toContain(e.to);
    near(ev.meco.value, find(asc.booster, 33, 3));
    near(ev.boostback_start.value, find(asc.booster, 3, 12));
    near(ev.boostback_end.value, find(asc.booster, 3, 0));
    expect(Math.abs(ev.hot_staging.value - find(asc.ship, 0, 6))).toBeLessThanOrEqual(0.05);
    expect((ev.hot_staging as unknown as { uncertainty: string }).uncertainty).toContain('-1.7 s / +0.2 s');
    near(ev.booster_landing_burn_start.value, find(cat.booster, 0, 13));
    near(ev.booster_catch.value, tower.measured.flight7_speed_zero_time.value);
    // The clock offset of the catch section agrees with the one C77 used (T = t_video + 360.6 s, +/-0.1 s).
    expect(Math.abs(cat.offset_s - 360.6)).toBeLessThanOrEqual(0.1);
  });

  it('events are in flight order', () => {
    const order = ['meco', 'hot_staging', 'boostback_start', 'boostback_end', 'hot_stage_jettison', 'booster_transonic', 'booster_landing_burn_start', 'booster_catch'];
    for (let i = 1; i < order.length; i++) expect(ev[order[i]].value, order[i]).toBeGreaterThan(ev[order[i - 1]].value);
    console.log(`C96: Flight 7 webcast events ${order.map((k) => `${k} ${ev[k].value} (${ev[k].status})`).join(', ')}`);
  });
});
