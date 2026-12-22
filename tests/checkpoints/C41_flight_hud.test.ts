// C41 — Flight display without made-up numbers (spec §13.3 C41, §1 data rule;
// ruling 2026-12-22-ab section 3 for the Ship's dry mass).
// Pass:
//  (1) with no snapshot, no loaded flight (phase 0) or NaN fields every live
//      value is "--", and the whole display then contains no digit: nothing on
//      it is written by hand;
//  (2) each live value is the snapshot field it is named after, converted to
//      the shown unit: changing that field alone changes that value alone;
//  (3) the results table shows the C112 report's runs at both ends of the dry
//      mass range the core gives, for the scenario flown and for full thrust,
//      cell by cell, and "--" for a run the report does not have;
//  (4) the worker loads the flight with the dry mass it is given, holds powered
//      flight to 10× (spec §2 item 4), confirms a load the core accepted and
//      reports a refused one without confirming it;
//  (5) next to the clock stands the dry mass of the flight in the core, not the
//      one selected, and a selection not yet flown is announced.
// Each check has a counterexample it must reject. Exact comparisons only.
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { FlightHud } from '../../web/src/hud/FlightHud';
import { FIELDS, NO_DATA, flightView, formatClock, formatNumber } from '../../web/src/hud/flight';
import { endRuns, SCENARIOS } from '../../web/src/hud/ends';
import { MAX_FLIGHT_TIME_SCALE, SNAP, type AscentInfo, type FromWorker } from '../../web/src/sim/protocol';
import { createSimWorker } from '../../web/src/sim/sim.worker';

const read = (p: string) => readFileSync(fileURLToPath(new URL(`../../${p}`, import.meta.url)), 'utf8');
const LEN = Math.max(...Object.values(SNAP)) + 1;
const report = JSON.parse(read('data/reports/c112_ascent.json'));
const coreRange = JSON.parse(read('core/src/mission/v3_ascent_tables.rs').match(/SHIP_DRY_MASS_RANGE: \[f64; 2\] = (\[[^\]]+\])/)![1].replace(/\.0\b/g, '')) as [number, number];

/** A snapshot of a loaded flight; every field its own value. */
function flying(change: Record<number, number> = {}): Float64Array {
  const s = Float64Array.from({ length: LEN }, (_, i) => 1000 + 137 * i);
  s[SNAP.PHASE] = 3;
  s[SNAP.MISSION_T] = 59;
  for (const [i, x] of Object.entries(change)) s[Number(i)] = x;
  return s;
}
const texts = (s: Float64Array | null) => Object.fromEntries(flightView(s).values.map((v) => [v.id, v.text]));

const render = (snap: Float64Array | null, ascent: AscentInfo | null, loadedKg: number | null = null) => renderToStaticMarkup(createElement(FlightHud, { snap, ascent, loadedKg, onLoad: () => {} }));
/** Digits in the visible text (tags and their attributes removed). */
const digits = (html: string) => html.replace(/<[^>]*>/g, ' ').match(/\d+/g) ?? [];

describe('C41 (1) no data shows --', () => {
  const none = new Float64Array(LEN).fill(NaN);
  none[SNAP.PHASE] = 0;
  const cases: [string, Float64Array | null][] = [
    ['no snapshot', null],
    ['no flight loaded', none],
    ['a snapshot without the flight fields', new Float64Array([2, 5, 5000, 1])],
    ['phase 0 with leftover numbers', flying({ [SNAP.PHASE]: 0 })],
    ['an unknown phase code', flying({ [SNAP.PHASE]: 99 })],
  ];
  it.each(cases)('%s', (_n, s) => {
    const v = flightView(s);
    expect([v.phase, v.clock, ...v.values.map((x) => x.text)]).toEqual(Array(FIELDS.length + 2).fill(NO_DATA));
    expect(digits(render(s, null))).toEqual([]);
  });

  it('one NaN field shows -- and leaves the others', () => {
    for (const f of FIELDS) {
      const t = texts(flying({ [f.index]: NaN }));
      expect(Object.keys(t).filter((k) => t[k] === NO_DATA)).toEqual([f.id]);
    }
  });

  it('counterexample: a number written into the display is found', () => {
    expect(digits(render(null, null).replace(NO_DATA, '1234'))).toEqual(['1234']);
  });
});

describe('C41 (2) every value is its own snapshot field', () => {
  // Written here a second time, so a wrong field or unit in the display differs.
  const WANT: Record<string, [number, (x: number) => string]> = {
    speed: [SNAP.GROUND_SPEED, (x) => (x * 3.6).toFixed(0)],
    height: [SNAP.HEIGHT, (x) => (x / 1000).toFixed(1)],
    engines: [SNAP.ENGINES, (x) => x.toFixed(0)],
    throttle: [SNAP.THROTTLE, (x) => (x * 100).toFixed(0)],
    thrust: [SNAP.THRUST, (x) => (x / 1e6).toFixed(1)],
    propellant: [SNAP.PROPELLANT, (x) => (x / 1000).toFixed(0)],
    mass: [SNAP.MASS, (x) => (x / 1000).toFixed(0)],
    'dynamic-pressure': [SNAP.DYNAMIC_PRESSURE, (x) => (x / 1000).toFixed(1)],
    mach: [SNAP.MACH, (x) => x.toFixed(2)],
    pitch: [SNAP.PITCH, (x) => ((x * 180) / Math.PI).toFixed(1)],
    'flight-path': [SNAP.FLIGHT_PATH, (x) => ((x * 180) / Math.PI).toFixed(1)],
    alpha: [SNAP.ALPHA, (x) => ((x * 180) / Math.PI).toFixed(1)],
  };
  it('covers every field shown', () => expect(Object.keys(WANT).sort()).toEqual(FIELDS.map((f) => f.id).sort()));

  it.each(Object.entries(WANT))('%s', (id, [index, want]) => {
    const x = 7654321.5;
    const [before, after] = [texts(flying()), texts(flying({ [index]: x }))];
    expect(after[id]).toBe(want(x));
    expect(Object.keys(after).filter((k) => after[k] !== before[k])).toEqual([id]);
  });

  it('clock and signs', () => {
    expect([-60, -59.5, -0.001, 0, 59.999, 141.018, 3725].map(formatClock)).toEqual(['T−00:01:00', 'T−00:01:00', 'T−00:00:01', 'T+00:00:00', 'T+00:00:59', 'T+00:02:21', 'T+01:02:05']);
    expect([formatNumber(-0.01, 1), formatNumber(-2.34, 1), formatNumber(Infinity, 1), formatNumber(null, 1)]).toEqual(['0.0', '−2.3', NO_DATA, NO_DATA]);
  });
});

describe('C41 (3) both scenarios at both ends of the Ship dry mass', () => {
  const ascent: AscentInfo = { shipDryRangeKg: coreRange, flags: 'FLAG TEXT' };
  const html = render(null, ascent);
  const row = (id: string) => html.match(new RegExp(`data-testid="ends-${id}".*?</tr>`))![0].replace(/<[^>]*>/g, ' ').match(/\d+(\.\d+)?/g)!.map(Number);

  it('the table is the report: held acceleration then full thrust, lower then upper end', () => {
    const runs = ['hold, linear', 'full, linear'].flatMap((s) => coreRange.map((m) => report.runs.find((r: { scenario: string; ship_dry_mass_kg: number }) => r.scenario === s && r.ship_dry_mass_kg === m)));
    expect(new Set(runs.map((r) => r?.meco.t_plus_s)).size).toBe(4); // a swapped column would show
    expect(runs.every(Boolean)).toBe(true);
    expect(row('meco-time')).toEqual(runs.map((r) => Number(r.meco.t_plus_s.toFixed(1))));
    expect(row('meco-height')).toEqual(runs.map((r) => Number((r.meco.height_m / 1000).toFixed(1))));
    expect(row('staging-time')).toEqual(runs.map((r) => Number(r.hot_staging.t_plus_s.toFixed(1))));
    expect(row('staging-height')).toEqual(runs.map((r) => Number((r.hot_staging.height_m / 1000).toFixed(1))));
    expect(row('staging-speed')).toEqual(runs.map((r) => Number((r.hot_staging.ground_speed_mps * 3.6).toFixed(0))));
  });

  it('says which scenario is flown, that it is an analog, and that full thrust is the bound', () => {
    const heads = html.match(/<thead>.*?<\/thead>/)![0];
    expect(heads.indexOf('主要情境【類比】：加速度平台取自 Flight 7')).toBeGreaterThan(0);
    expect(heads.indexOf('上限情境：全程 100 % 推力')).toBeGreaterThan(heads.indexOf('主要情境【類比】'));
    expect(html).toContain('上方的飛行畫面只用主要情境');
  });

  it('starts at the upper end, says it is not an estimate, and shows the core\'s flags', () => {
    expect(html).toMatch(/data-testid="dry-mass-upper"[^>]*checked=""/);
    expect(html).toContain('乾重未公開；這是可能範圍的上端，不是估計值');
    expect(html).toContain('FLAG TEXT');
  });

  it('calls the lower end a bound for the calculation, not a possible Ship (ruling 29 section 2)', () => {
    expect(render(null, ascent)).not.toContain('計算用下界');
    expect(read('web/src/hud/FlightHud.tsx')).toMatch(/id: 'lower'.*計算用下界，只計六具引擎、箭體當 0，不是可能的乾重/);
  });

  it('counterexample: a report without one scenario gives nothing for it', () => {
    const only = report.runs.filter((r: { scenario: string }) => r.scenario !== 'full, linear');
    expect(SCENARIOS.map((s) => endRuns(coreRange, s.name, only).map((r) => r === null))).toEqual([[false, false], [true, true]]);
  });

  it('counterexample: a range the report was not made for shows --', () => {
    const other: [number, number] = [coreRange[0] + 1, coreRange[1]];
    expect(endRuns(other, 'hold, linear')[0]).toBeNull();
    expect(render(null, { ...ascent, shipDryRangeKg: other }).match(/data-testid="ends-meco-time".*?<\/tr>/)![0]).toContain(NO_DATA);
  });
});

describe('C41 (4) loading the flight in the worker', () => {
  function harness(load: (m: number | null | undefined, hold: boolean) => void = () => {}) {
    const posted: FromWorker[] = [];
    const w = createSimWorker({
      loadSim: async () => ({ sim: { step: () => {}, snapshot_into: () => {}, set_config: () => true, load_ascent: load }, snapshotLen: LEN }),
      post: (m) => void posted.push(m),
      now: () => 0,
      every: () => () => {},
    });
    const of = (type: FromWorker['type']) => posted.filter((m) => m.type === type);
    return { w, errors: () => of('error').length, loaded: () => of('ascentLoaded') };
  }

  it('passes the given dry mass on and limits powered flight to 10×', async () => {
    const calls: unknown[] = [];
    const h = harness((...a) => void calls.push(a));
    await h.w.onMessage({ type: 'init', buffer: null });
    await h.w.onMessage({ type: 'setTimeScale', scale: 100 });
    await h.w.onMessage({ type: 'loadAscent', shipDryKg: 123 });
    expect(calls).toEqual([[123, true]]);
    expect(h.loaded()).toEqual([{ type: 'ascentLoaded', shipDryKg: 123 }]);
    expect(h.w.state().timeScale).toBe(MAX_FLIGHT_TIME_SCALE);
    await h.w.onMessage({ type: 'setTimeScale', scale: MAX_FLIGHT_TIME_SCALE + 1 });
    expect([h.w.state().timeScale, h.errors()]).toEqual([MAX_FLIGHT_TIME_SCALE, 1]);
  });

  it('a load before init, or one the core refuses, is reported', async () => {
    const early = harness();
    await early.w.onMessage({ type: 'loadAscent', shipDryKg: 1 });
    const refused = harness(() => {
      throw new Error('OutOfDomain');
    });
    await refused.w.onMessage({ type: 'init', buffer: null });
    await refused.w.onMessage({ type: 'loadAscent', shipDryKg: -1 });
    expect([early.errors(), refused.errors()]).toEqual([1, 1]);
    expect([early.loaded(), refused.loaded()]).toEqual([[], []]);
  });
});

describe('C41 (5) which flight is shown', () => {
  const ascent: AscentInfo = { shipDryRangeKg: coreRange, flags: '' };
  const line = (html: string, id: string) => html.match(new RegExp(`data-testid="${id}"[^>]*>(.*?)</span>`))?.[1] ?? null;
  const tonnes = (kg: number) => (kg / 1000).toFixed(1);

  it('nothing is named before the core has confirmed a flight', () => {
    const html = render(null, ascent);
    expect([line(html, 'flown-dry-mass'), line(html, 'pending-dry-mass')]).toEqual([null, null]);
    expect(html).toContain('開始倒數');
  });

  it('the selected end is flown: no notice', () => {
    const html = render(flying(), ascent, coreRange[1]);
    expect(line(html, 'flown-dry-mass')).toBe(`這次飛行：Ship 乾重上端 ${tonnes(coreRange[1])} t`);
    expect(line(html, 'pending-dry-mass')).toBeNull();
  });

  it('counterexample: the other end is in the core: its mass is named and the selection is announced', () => {
    const html = render(flying(), ascent, coreRange[0]);
    expect(html).toMatch(/data-testid="dry-mass-upper"[^>]*checked=""/);
    expect(line(html, 'flown-dry-mass')).toBe(`這次飛行：Ship 乾重下端 ${tonnes(coreRange[0])} t`);
    expect(line(html, 'pending-dry-mass')).toBe('選項已改，按「重新開始」才會套用');
  });
});
