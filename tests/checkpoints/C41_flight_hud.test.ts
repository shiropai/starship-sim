// C41 — Flight display without made-up numbers (spec §13.3 C41, §1 data rule;
// ruling 2026-12-22-ab section 3 for the Ship's dry mass).
// Pass:
//  (1) with no snapshot, no loaded flight (phase 0) or NaN fields every live
//      value is "--", and the whole display then contains no digit: nothing on
//      it is written by hand;
//  (2) each live value is the snapshot field it is named after, converted to
//      the shown unit: changing that field alone changes that value alone;
//  (3) the results table shows the C138 report's runs at both ends of the dry
//      mass range the core gives and at the analog mass, for the scenario flown
//      and for full thrust, cell by cell, and "--" for a run or a value the
//      report does not have;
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
const report = JSON.parse(read('data/reports/c138_ship_to_seco.json'));
/** Numbers of one constant of the core's input table. */
const table = (name: string) => read('core/src/mission/v3_ascent_tables.rs').match(new RegExp(`pub const ${name}: [^=]*= ([^;]+);`))![1].match(/\d+(\.\d+)?/g)!.map(Number);
const [low] = table('SHIP_DRY_MASS_RANGE');
const [highHeld, highFull] = table('LARGEST_SHIP_DRY_MASS');
const [analog] = table('ANALOG_SHIP_DRY_MASS');
const coreInfo: AscentInfo = { shipDryRangeKg: [low, highHeld], shipDryRangeFullThrustKg: [low, highFull], shipDryAnalogKg: analog, flags: 'FLAG TEXT' };
/** Scenario and dry mass of every column, in the order of the page. */
const COLUMNS = [['hold, linear', low], ['hold, linear', analog], ['hold, linear', highHeld], ['full, linear', low], ['full, linear', analog], ['full, linear', highFull]] as const;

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

  it('with the lower bound on board, what is left in the Ship is not shown; the booster\'s propellant is', () => {
    const left = (phase: number, bound: boolean) => flightView(flying({ [SNAP.PHASE]: phase }), bound).values.find((v) => v.id === 'propellant')!.text;
    const shown = WANT.propellant[1](1000 + 137 * SNAP.PROPELLANT);
    expect([left(5, true), left(7, true), left(8, true), left(7, false), left(8, false)]).toEqual([shown, NO_DATA, NO_DATA, shown, shown]);
  });

  it('the flight ends with the Ship, not at hot staging', () => {
    const ended = Array.from({ length: 10 }, (_, i) => i + 1).filter((p) => flightView(flying({ [SNAP.PHASE]: p })).ended);
    expect(ended).toEqual([6, 8, 9, 10]);
  });

  it('clock and signs', () => {
    expect([-60, -59.5, -0.001, 0, 59.999, 141.018, 3725].map(formatClock)).toEqual(['T−00:01:00', 'T−00:01:00', 'T−00:00:01', 'T+00:00:00', 'T+00:00:59', 'T+00:02:21', 'T+01:02:05']);
    expect([formatNumber(-0.01, 1), formatNumber(-2.34, 1), formatNumber(Infinity, 1), formatNumber(null, 1)]).toEqual(['0.0', '−2.3', NO_DATA, NO_DATA]);
  });
});

describe('C41 (3) both scenarios at the three dry masses of the Ship', () => {
  const html = render(null, coreInfo);
  /** The cells of one row of the table, the row's name left out. */
  const cells = (id: string, page = html) => [...page.match(new RegExp(`data-testid="ends-${id}".*?</tr>`))![0].matchAll(/<td[^>]*>(.*?)<\/td>/g)].slice(1).map((m) => m[1]);
  type Run = { scenario: string; ship_dry_mass_kg: number; meco: Record<string, number>; hot_staging: Record<string, number>; cutoff: Record<string, number | null>; largest_acceleration_mps2: number };
  const runs = COLUMNS.map(([s, m]) => report.runs.find((r: Run) => r.scenario === s && r.ship_dry_mass_kg === m) as Run);
  // Written here a second time, so a wrong field or unit in the table differs.
  const WANT: Record<string, (r: Run) => string> = {
    'meco-time': (r) => `${r.meco.t_plus_s.toFixed(1)} s`,
    'meco-height': (r) => `${(r.meco.height_m / 1000).toFixed(1)} km`,
    'staging-time': (r) => `${r.hot_staging.t_plus_s.toFixed(1)} s`,
    'staging-height': (r) => `${(r.hot_staging.height_m / 1000).toFixed(1)} km`,
    'staging-speed': (r) => `${(r.hot_staging.ground_speed_mps * 3.6).toFixed(0)} km/h`,
    'seco-time': (r) => `${r.cutoff.t_plus_s!.toFixed(1)} s`,
    'seco-height': (r) => `${(r.cutoff.height_m! / 1000).toFixed(1)} km`,
    'seco-speed': (r) => `${(r.cutoff.inertial_speed_mps! * 3.6).toFixed(0)} km/h`,
    'seco-propellant': (r) => (r.cutoff.propellant_left_kg === null ? `${NO_DATA} t` : `${(r.cutoff.propellant_left_kg / 1000).toFixed(1)} t`),
    'largest-acceleration': (r) => `${r.largest_acceleration_mps2.toFixed(1)} m/s²`,
  };

  it('every cell is the report', () => {
    expect(runs.every(Boolean)).toBe(true);
    expect(new Set(runs.map((r) => r.cutoff.t_plus_s)).size).toBe(COLUMNS.length); // a swapped column would show
    expect([...html.matchAll(/data-testid="ends-([^"]+)"/g)].map((m) => m[1]).sort()).toEqual(Object.keys(WANT).sort());
    for (const [id, want] of Object.entries(WANT)) expect(cells(id), id).toEqual(runs.map(want));
  });

  it('what is left at the lower end is not shown as propellant (ruling 29 section 2)', () => {
    expect(cells('seco-propellant').map((x) => x.startsWith(NO_DATA))).toEqual([true, false, false, true, false, false]);
  });

  it('says which scenario is flown, that it is an analog, that full thrust is the bound, and each mass', () => {
    const heads = html.match(/<thead>.*?<\/thead>/)![0];
    expect(heads.indexOf('主要情境【類比】：加速度平台取自 Flight 7')).toBeGreaterThan(0);
    expect(heads.indexOf('上限情境：全程 100 % 推力')).toBeGreaterThan(heads.indexOf('主要情境【類比】'));
    expect(html).toContain('上方的飛行畫面只用主要情境');
    expect([...heads.matchAll(/<br\/>([\d.]+) t/g)].map((m) => m[1])).toEqual(COLUMNS.map(([, m]) => (m / 1000).toFixed(1)));
  });

  it('starts at the upper end, says it is not an estimate, and shows the core\'s flags', () => {
    expect(html).toMatch(/data-testid="dry-mass-upper"[^>]*checked=""/);
    expect(html).toContain('乾重未公開；這是可能範圍的上端，不是估計值');
    expect(html).toContain('FLAG TEXT');
  });

  it('calls the lower end a bound for the calculation, and the analog no estimate of V3', () => {
    expect(html).not.toContain('計算用下界');
    const source = read('web/src/hud/FlightHud.tsx');
    expect(source).toMatch(/id: 'lower'.*計算用下界，只計六具引擎、箭體當 0，不是可能的乾重/);
    expect(source).toMatch(/id: 'analog'.*DLR 論文的 V2 模型【類比】，不是 V3 的估計值/);
  });

  it('counterexample: a report without one scenario gives nothing for it', () => {
    const only = report.runs.filter((r: Run) => r.scenario !== 'full, linear');
    expect(SCENARIOS.map((s) => endRuns([low, analog], s.name, only).map((r) => r === null))).toEqual([[false, false], [true, true]]);
  });

  it('counterexample: a mass the report was not made for shows --', () => {
    const other = render(null, { ...coreInfo, shipDryRangeKg: [low + 1, highHeld] });
    expect(endRuns([low + 1], 'hold, linear')[0]).toBeNull();
    expect(cells('meco-time', other)).toEqual([`${NO_DATA} s`, ...cells('meco-time').slice(1)]);
  });
});

describe('C41 (4) loading the flight in the worker', () => {
  function harness(load: (m: number | null | undefined, hold: boolean) => void = () => {}) {
    const posted: FromWorker[] = [];
    const w = createSimWorker({
      loadSim: async () => ({ sim: { step: () => {}, snapshot_into: () => {}, set_config: () => true, load_ascent: load, load_entry: () => {} }, snapshotLen: LEN }),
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
  const line = (html: string, id: string) => html.match(new RegExp(`data-testid="${id}"[^>]*>(.*?)</span>`))?.[1] ?? null;
  const tonnes = (kg: number) => (kg / 1000).toFixed(1);

  it('nothing is named before the core has confirmed a flight', () => {
    const html = render(null, coreInfo);
    expect([line(html, 'flown-dry-mass'), line(html, 'pending-dry-mass')]).toEqual([null, null]);
    expect(html).toContain('開始倒數');
  });

  it('the selected end is flown: no notice', () => {
    const html = render(flying(), coreInfo, highHeld);
    expect(line(html, 'flown-dry-mass')).toBe(`這次飛行：Ship 乾重上端 ${tonnes(highHeld)} t`);
    expect(line(html, 'pending-dry-mass')).toBeNull();
  });

  it('counterexample: the other end is in the core: its mass is named and the selection is announced', () => {
    const html = render(flying(), coreInfo, low);
    expect(html).toMatch(/data-testid="dry-mass-upper"[^>]*checked=""/);
    expect(line(html, 'flown-dry-mass')).toBe(`這次飛行：Ship 乾重下端 ${tonnes(low)} t`);
    expect(line(html, 'pending-dry-mass')).toBe('選項已改，按「重新開始」才會套用');
  });
});
