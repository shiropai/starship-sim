// C136 — what the page shows of the guided entry and how the worker starts it
// (review 2027-01-02-h, section 3). C136 itself is not ticked by this.
// Pass, fixed before running:
//  (1) every shown number is the snapshot's field in its unit; without an entry, or in a
//      field the core left out (NaN), there is "--";
//  (2) without a fix the page says 「沒有定位」; a cycle that kept the command of the one
//      before is said with its count, and only then;
//  (3) the ascent's display shows nothing of an entry and the entry's nothing of an ascent;
//  (4) the worker starts the entry at no more than MAX_ENTRY_TIME_SCALE, refuses a larger
//      scale, does not owe the time that loading took, and passes an error of the core on;
//      an ascent or another configuration afterwards has its own largest scale again;
//  (5) the label and the explanation the core gives say what the review asks for, word by word.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from 'vitest';
import { entryView } from '../../web/src/hud/entry';
import { flightView, NO_DATA } from '../../web/src/hud/flight';
import { ENTRY_ENDED, ENTRY_FLYING, MAX_ENTRY_TIME_SCALE, MAX_FLIGHT_TIME_SCALE, MAX_TIME_SCALE, SNAP, type FromWorker } from '../../web/src/sim/protocol';
import { createSimWorker, type WorkerSim } from '../../web/src/sim/sim.worker';

const LENGTH = 28;
const ASCENT_PHASE = 3;

function snapshot(fields: Partial<Record<keyof typeof SNAP, number>>): Float64Array {
  const snap = new Float64Array(LENGTH).fill(NaN);
  for (const [name, x] of Object.entries(fields)) snap[SNAP[name as keyof typeof SNAP]] = x;
  return snap;
}

const FLYING = {
  PHASE: ENTRY_FLYING, MISSION_T: 62.4, HEIGHT: 81_440, GROUND_SPEED: 7_000, MACH: 24.126,
  BANK: -Math.PI / 3, ALPHA: (64 * Math.PI) / 180, DISTANCE: 5_432_100, FIX: 0, KEPT: 0,
};
const texts = (snap: Float64Array | null) => Object.fromEntries(entryView(snap).values.map((v) => [v.id, v.text]));

test('the numbers are those of the snapshot, and nothing else is shown', () => {
  expect(texts(snapshot(FLYING))).toEqual({ height: '81.4', speed: '25200', mach: '24.13', bank: '−60.0', alpha: '64.0', distance: '5432.1', kept: '0' });
  expect(entryView(snapshot(FLYING)).clock).toBe('T+00:01:02');
  for (const nothing of [null, snapshot({ PHASE: 0 }), snapshot({ ...FLYING, PHASE: ASCENT_PHASE })]) {
    const view = entryView(nothing);
    expect(new Set([view.phase, view.clock, view.fix, ...view.values.map((v) => v.text)])).toEqual(new Set([NO_DATA]));
  }
  expect(texts(snapshot({ ...FLYING, MACH: NaN })).mach).toBe(NO_DATA);
});

test('a missing fix and a kept command are said, and only then', () => {
  expect(entryView(snapshot(FLYING))).toMatchObject({ fix: '沒有定位', kept: null, ended: false });
  expect(entryView(snapshot({ ...FLYING, FIX: 1, KEPT: 23 }))).toMatchObject({ fix: '有定位', kept: '導引沒有解，沿用上一個命令（23 次）' });
  expect(entryView(snapshot({ ...FLYING, PHASE: ENTRY_ENDED })).ended).toBe(true);
});

test("the ascent's display shows nothing of an entry", () => {
  const view = flightView(snapshot(FLYING));
  expect(new Set([view.phase, view.clock, ...view.values.map((v) => v.text)])).toEqual(new Set([NO_DATA]));
});

/** The worker with a core that takes `loadMs` to load an entry. */
async function started(over: Partial<WorkerSim> = {}, loadMs = 0) {
  let clock = 0;
  const posted: FromWorker[] = [];
  const steps: number[] = [];
  const sim: WorkerSim = {
    step: (n) => void steps.push(n),
    snapshot_into: () => {},
    set_config: () => true,
    load_ascent: () => {},
    load_entry: () => void (clock += loadMs),
    ...over,
  };
  const w = createSimWorker({ loadSim: async () => ({ sim, snapshotLen: LENGTH }), post: (m) => void posted.push(m), now: () => clock, every: () => () => {} });
  await w.onMessage({ type: 'init', buffer: null });
  const tick = (ms: number) => {
    clock += ms;
    w.tick();
  };
  return { w, posted, steps, tick, errors: () => posted.filter((m) => m.type === 'error').length };
}

test('the entry begins at its own largest scale and does not owe its loading', async () => {
  const LOAD_MS = 1_600;
  const { w, posted, steps, tick, errors } = await started({}, LOAD_MS);
  await w.onMessage({ type: 'setTimeScale', scale: MAX_TIME_SCALE });
  await w.onMessage({ type: 'loadEntry' });
  expect(posted.at(-1)).toEqual({ type: 'entryLoaded' });
  expect(w.state().timeScale).toBe(MAX_ENTRY_TIME_SCALE);
  tick(16);
  expect(steps).toEqual([16 * MAX_ENTRY_TIME_SCALE]);
  await w.onMessage({ type: 'setTimeScale', scale: MAX_FLIGHT_TIME_SCALE });
  expect([errors(), w.state().timeScale]).toEqual([1, MAX_ENTRY_TIME_SCALE]);
  await w.onMessage({ type: 'loadAscent', shipDryKg: 1 });
  await w.onMessage({ type: 'setTimeScale', scale: MAX_FLIGHT_TIME_SCALE });
  expect([errors(), w.state().timeScale]).toEqual([1, MAX_FLIGHT_TIME_SCALE]);
  await w.onMessage({ type: 'setConfig', config: 1 });
  await w.onMessage({ type: 'setTimeScale', scale: MAX_TIME_SCALE });
  expect([errors(), w.state().timeScale]).toEqual([1, MAX_TIME_SCALE]);
});

test('an entry the core refuses, or an error in flight, reaches the page', async () => {
  const fails = () => {
    throw new Error('mach');
  };
  const refused = await started({ load_entry: fails });
  await refused.w.onMessage({ type: 'loadEntry' });
  expect(refused.posted.at(-1)).toEqual({ type: 'error', message: 'Error: mach' });
  const inFlight = await started({ step: fails });
  await inFlight.w.onMessage({ type: 'loadEntry' });
  inFlight.tick(16);
  expect(inFlight.posted.at(-1)).toEqual({ type: 'error', message: 'Error: mach' });
  expect(inFlight.w.state().running).toBe(false);
});

test('the label and the explanation are those of the review', () => {
  const core = readFileSync(fileURLToPath(new URL('../../core/src/mission/entry.rs', import.meta.url)), 'utf8');
  const text = (name: string) => core.match(new RegExp(`pub const ${name}: &str = "([^"]+)"`))?.[1];
  expect(text('LABEL')).toBe('沒通過檢查（第五批 501 條裡 24 條沒過）・沒有風・沒有證明配得平・沒有證明襟翼做得到這個攻角・81 公里以下要收得到定位');
  expect(text('EXPLANATION')).toContain('不是同一趟飛行的延續');
  expect(text('EXPLANATION')).toContain('81.4 到 21.3 公里一直收不到定位時，115 條裡 110 條沒過、飛不完或出錯。');
});
