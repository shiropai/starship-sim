// C93 — Web Worker clean-up (spec §16.9 C93; external audit 2026-12-05 #14).
// Pass: each item has a test that fails on the old worker and passes on the fixed one:
// (1) owed time: after a tick that hits MAX_STEPS_PER_TICK (a tab asleep for
//     hours) the next 16 ms tick runs 16 steps, not the cap again;
// (2) setTimeScale: 0 runs no steps and owes nothing; negative, NaN, ±Infinity,
//     a non-number and > MAX_TIME_SCALE are refused with an error message and
//     the previous scale is kept;
// (3) an exception thrown by the simulation inside the tick loop reaches the
//     main thread as an error message and stops the loop;
// (4) snapshot sequence wrap: the channel still hands over every snapshot after
//     its 32-bit sequence counter passes 2^31 (negative) and 2^32 (back to 0).
// (5) worker errors after ready, uncaught worker exceptions and undecodable
//     messages all reach the main thread (client.ts).
// Thresholds are exact counts, fixed before running.
import { describe, expect, it } from 'vitest';
import { SLOTS, SnapshotReader, SnapshotWriter, channelBytes } from '../../web/src/sim/channel';
import { MAX_TIME_SCALE, checkTimeScale, payOwedTime, type FromWorker } from '../../web/src/sim/protocol';
import { SimClient, type WorkerLike } from '../../web/src/sim/client';
import { DT_MS, MAX_STEPS_PER_TICK, PUBLISH_MS, createSimWorker, type WorkerSim } from '../../web/src/sim/sim.worker';

const LEN = 4;

/** A fake environment: manual clock, manual ticks, recorded messages and steps. */
function harness(sim: Partial<WorkerSim> = {}) {
  let clock = 0;
  const posted: FromWorker[] = [];
  const steps: number[] = [];
  let ticker: (() => void) | null = null;
  const fake: WorkerSim = {
    step: (n) => void steps.push(n),
    snapshot_into: (out) => out.fill(1),
    set_config: (c) => c === 0 || c === 1,
    load_ascent: () => {},
    load_entry: () => {},
    ...sim,
  };
  const w = createSimWorker({
    loadSim: async () => ({ sim: fake, snapshotLen: LEN }),
    post: (m) => void posted.push(m),
    now: () => clock,
    every: (_ms, fn) => {
      ticker = fn;
      return () => {
        ticker = null;
      };
    },
  });
  return {
    w,
    posted,
    steps,
    errors: () => posted.filter((m) => m.type === 'error'),
    /** Advance the clock by `ms` and run one tick (if the loop is running). */
    advance(ms: number) {
      clock += ms;
      ticker?.();
    },
    running: () => ticker !== null,
  };
}

describe('C93 owed time is capped per tick', () => {
  it('a tick at the cap drops the rest of the debt', async () => {
    const h = harness();
    await h.w.onMessage({ type: 'init', buffer: null });
    h.advance(10 * 3600e3); // ten hours asleep
    h.advance(PUBLISH_MS);
    console.log(`C93: steps after a 10 h gap ${h.steps[0]}, next tick ${h.steps[1]}`);
    expect(h.steps[0]).toBe(MAX_STEPS_PER_TICK);
    expect(h.steps[1]).toBe(PUBLISH_MS / DT_MS);
    expect(h.w.state().owedMs).toBeLessThan(DT_MS);
  });

  it('payOwedTime keeps the fraction of a step and ignores bad elapsed times', () => {
    expect(payOwedTime(0.4, 16.3, 1, 1, 100)).toEqual({ steps: 16, owedMs: expect.closeTo(0.7, 12), droppedMs: 0 });
    expect(payOwedTime(0, 1e6, 1, 1, 100).steps).toBe(100);
    expect(payOwedTime(0, 1e6, 1, 1, 100).owedMs).toBe(0);
    expect(payOwedTime(0, 1e6, 1, 1, 100).droppedMs).toBe(1e6 - 100);
    for (const bad of [NaN, -5, Infinity, -Infinity]) expect(payOwedTime(0.25, bad, 1, 1, 100)).toEqual({ steps: 0, owedMs: 0.25, droppedMs: 0 });
  });
});

describe('C93 setTimeScale boundaries', () => {
  it('0 runs no steps and owes nothing', async () => {
    const h = harness();
    await h.w.onMessage({ type: 'init', buffer: null });
    await h.w.onMessage({ type: 'setTimeScale', scale: 0 });
    for (let i = 0; i < 10; i++) h.advance(PUBLISH_MS);
    expect(h.steps).toEqual([]);
    expect(h.w.state().owedMs).toBe(0);
    expect(h.errors()).toEqual([]);
  });

  it.each([[-1], [NaN], [Infinity], [-Infinity], [MAX_TIME_SCALE + 1], ['2' as unknown as number]])('refuses %s and keeps the previous scale', async (bad) => {
    const h = harness();
    await h.w.onMessage({ type: 'init', buffer: null });
    await h.w.onMessage({ type: 'setTimeScale', scale: 10 });
    await h.w.onMessage({ type: 'setTimeScale', scale: bad });
    expect(h.errors().length).toBe(1);
    expect(h.w.state().timeScale).toBe(10);
    h.advance(PUBLISH_MS);
    expect(h.steps).toEqual([10 * PUBLISH_MS]);
  });

  it('accepts the range ends', () => {
    expect(checkTimeScale(0)).toEqual({ ok: true, scale: 0 });
    expect(checkTimeScale(MAX_TIME_SCALE)).toEqual({ ok: true, scale: MAX_TIME_SCALE });
  });
});

describe('C93 errors in the tick loop reach the main thread', () => {
  it('a throwing step is posted as an error and stops the loop', async () => {
    let calls = 0;
    const h = harness({
      step: () => {
        calls++;
        throw new Error('RuntimeError: unreachable');
      },
    });
    await h.w.onMessage({ type: 'init', buffer: null });
    expect(() => h.advance(PUBLISH_MS)).not.toThrow();
    expect(h.errors().length).toBe(1);
    expect((h.errors()[0] as { message: string }).message).toContain('unreachable');
    expect(h.running()).toBe(false);
    h.advance(PUBLISH_MS);
    expect(calls).toBe(1);
  });

  it('setConfig before init is reported, not thrown', async () => {
    const h = harness();
    await h.w.onMessage({ type: 'setConfig', config: 1 });
    expect(h.errors().length).toBe(1);
  });
});

describe('C93 snapshot sequence wraps without losing a snapshot', () => {
  // Start the 32-bit counter just before each wrap point instead of publishing 2^31 times.
  it.each([
    ['2^31 (signed overflow)', 2 ** 31 - 3],
    ['2^32 (back to 0)', -3],
  ])('across %s', (_name, start) => {
    const buf = new SharedArrayBuffer(channelBytes(LEN));
    const w = new SnapshotWriter(buf, LEN);
    const r = new SnapshotReader(buf, LEN);
    new Int32Array(buf, 0, 1)[0] = start | 0;
    const out = new Float64Array(LEN);
    for (let i = 1; i <= 2 * SLOTS; i++) {
      const slot = w.nextSlot();
      expect(slot.length, `publish ${i}: slot view`).toBe(LEN);
      slot.fill(i);
      w.publish();
      out.fill(0);
      expect(r.readLatest(out), `publish ${i}: read`).toBe(true);
      expect(Array.from(out), `publish ${i}: value`).toEqual(new Array(LEN).fill(i));
    }
  });
});

describe('C93 worker errors reach the main thread (client.ts)', () => {
  /** A fake Worker the test drives by hand. */
  function fakeWorker() {
    const w: WorkerLike & { sent: unknown[] } = {
      onmessage: null,
      onerror: null,
      onmessageerror: null,
      sent: [],
      postMessage(m) {
        this.sent.push(m);
      },
      terminate() {},
    };
    return w;
  }
  const msg = (data: FromWorker) => ({ data }) as MessageEvent<FromWorker>;

  it('an error message after ready is kept and passed to listeners', async () => {
    const w = fakeWorker();
    const c = new SimClient(() => w);
    const seen: string[] = [];
    c.onError((m) => seen.push(m));
    w.onmessage!(msg({ type: 'ready', snapshotLen: 4, shared: false }));
    await expect(c.ready).resolves.toEqual({ shared: false });
    w.onmessage!(msg({ type: 'error', message: 'step failed' }));
    expect(c.error).toBe('step failed');
    expect(seen).toEqual(['step failed']);
  });

  it('an uncaught worker exception rejects ready and is reported', async () => {
    const w = fakeWorker();
    const c = new SimClient(() => w);
    const seen: string[] = [];
    c.onError((m) => seen.push(m));
    expect(w.onerror).not.toBeNull();
    w.onerror!({ message: 'wasm trap' } as ErrorEvent);
    await expect(c.ready).rejects.toThrow('wasm trap');
    expect(c.error).toBe('wasm trap');
    expect(seen).toEqual(['wasm trap']);
  });

  it('an undecodable message is reported', () => {
    const w = fakeWorker();
    const c = new SimClient(() => w);
    expect(w.onmessageerror).not.toBeNull();
    w.onmessageerror!({} as MessageEvent);
    expect(c.error).toBe('worker message could not be decoded');
  });
});
