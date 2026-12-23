// C130 — launch times, planned timelines and the Flight 11 orbit (spec §16.9
// C130; Gemini G-02, supervisor review G-02-review-1).
// Pass: (1) the launch UTC of Flights 10, 11 and 13 is sourced on the SpaceX
// mission page (primary, read in the browser) and equals the stated CT time
// + 5 h (CDT) to the second; Flight 15 stays unofficial (GCAT) with a search
// log; no Wikipedia source remains; (2) the Flight 11 apogee and inclination
// are unofficial on JSR #850 (an independent post-flight estimate, not a
// planned value) and the inclination is 26.4 deg (GCAT) with an uncertainty
// covering 26.0-26.5 deg; the guidance target is Flight 10's (JSR #849,
// ruling 37 section 6), unofficial, and its perigee is simulated so the flag
// passes on; (3) every event of the Flight 11, 12, 13 and 15
// timelines (labelled 'All Times Approximate') is marked planned and none
// cites Wikipedia; (4) every Flight 7 event measured from the webcast, and the
// loss of telemetry (which nobody plans), is marked not planned (G-27 review 1).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const v = parse(readFileSync(root('data/vehicle.yaml'), 'utf8'));
const e = parse(readFileSync(root('data/entry.yaml'), 'utf8'));
const a = parse(readFileSync(root('data/ascent.yaml'), 'utf8'));

describe('C130 launch times and Flight 11 orbit', () => {
  it('launch times: SpaceX pages for Flights 10, 11, 13; GCAT (unofficial) for Flight 15', () => {
    const ct: Record<string, [number, number]> = { flight10: [18, 30], flight11: [18, 23], flight13: [17, 51] };
    for (const [k, [h, m]] of Object.entries(ct)) {
      const x = e.space_weather[k].launch_utc_seconds_of_day;
      expect(x.status, k).toBe('sourced');
      expect(x.value, k).toBe(((h + 5) * 3600 + m * 60) % 86400);
      expect(e.sources[x.sources[0]].kind, k).toBe('primary');
      expect(e.sources[x.sources[0]].url, k).toMatch(/^https:\/\/www\.spacex\.com\/launches\/starship-flight-1[013]$/);
    }
    const f15 = e.space_weather.flight15.launch_utc_seconds_of_day;
    expect(f15.status).toBe('unofficial');
    expect(f15.search_log.length).toBeGreaterThan(0);
    for (const id of Object.keys(e.sources)) expect(id.startsWith('WIKI_'), id).toBe(false);
  });

  it('Flight 11 orbit is the unofficial JSR #850 estimate; the guidance target is that of Flight 10', () => {
    const o = v.flights.flight11.orbit;
    for (const k of ['apogee_altitude', 'inclination']) {
      expect(o[k].status, k).toBe('unofficial');
      expect(o[k].sources, k).toEqual(['S5b']);
    }
    expect(v.sources.S5b.kind).toBe('unofficial');
    expect(o.inclination.value).toBe(26.4);
    expect(o.inclination.note).toContain('26.0-26.5');
    const target = v.flights.flight10.orbit;
    for (const k of ['apogee_altitude', 'inclination']) {
      expect(target[k].status, k).toBe('unofficial');
      expect(target[k].sources, k).toEqual(['JSR849']);
    }
    expect([target.apogee_altitude.value, target.inclination.value]).toEqual([192_000, 26.5]);
    for (const k of ['perigee_min', 'perigee_max']) {
      expect(a.target[k].sources, k).toEqual(['JSR849']);
      expect(a.target[k].status, k).toBe('unofficial');
      expect(a.target[k].note, k).not.toContain('planned initial');
    }
    expect(a.target.perigee_min.value).toBe(-5000);
    expect(a.target.perigee_max.value).toBe(9000);
    expect(a.target.perigee_altitude.status).toBe('simulated');
    expect(a.sources.S5).toBeUndefined();
  });

  it('every published timeline event is marked planned', () => {
    let n = 0;
    for (const fl of ['flight11', 'flight12', 'flight13', 'flight15']) {
      const ev = v.flights[fl].events as Record<string, { planned?: boolean; sources: string[] }>;
      for (const [k, x] of Object.entries(ev)) {
        expect(x.planned, `${fl}.${k}`).toBe(true);
        expect(x.sources.includes('S5'), `${fl}.${k}`).toBe(false);
        n++;
      }
    }
    expect(e.interface_states.flight15_spacex_entry_event.planned).toBe(true);
    console.log(`C130: ${n} timeline events marked planned`);
    expect(n).toBeGreaterThan(40);
  });

  it('Flight 7 measured events are not marked planned', () => {
    type Events = Record<string, { planned?: boolean; sources: string[] }>;
    const ACTUAL_ONLY = ['ship_loss_of_telemetry'];
    const wrong = (ev: Events) => Object.entries(ev)
      .filter(([k, x]) => (x.sources.includes('F7_WEBCAST') || ACTUAL_ONLY.includes(k)) && x.planned !== false)
      .map(([k]) => k);
    const ev = v.flights.flight7.events as Events;
    expect(Object.values(ev).filter((x) => x.sources.includes('F7_WEBCAST'))).toHaveLength(6);
    expect(wrong(ev)).toEqual([]);
    // Counterexample: a measured time marked planned is caught.
    expect(wrong({ ...ev, meco: { ...ev.meco, planned: true } })).toEqual(['meco']);
  });
});
