/// <reference lib="webworker" />
import { SnapshotWriter, channelBytes } from './channel';
import { checkTimeScale, MAX_ENTRY_TIME_SCALE, MAX_FLIGHT_TIME_SCALE, MAX_TIME_SCALE, payOwedTime, type AscentInfo, type EntryInfo, type FromWorker, type ToWorker } from './protocol';

export const PUBLISH_MS = 16; // spec §2.2: one snapshot every 16 ms
export const DT_MS = 1; // spec §2.2: fixed 1 ms physics step
export const MAX_STEPS_PER_TICK = 200_000; // guard against a stalled tab catching up

/** The main throttle scenario of C112: Flight 7's held acceleration. */
const HOLD_ACCELERATION = true;

/** The part of the wasm `Sim` the worker uses. */
export interface WorkerSim {
  step(n: number): void;
  snapshot_into(out: Float64Array): void;
  set_config(code: number): boolean;
  load_ascent(shipDryKg: number | null | undefined, hold: boolean): void;
  load_entry(): void;
}

/** What the worker needs from its surroundings; injected so tests can drive it (C93). */
export interface WorkerEnv {
  loadSim(): Promise<{ sim: WorkerSim; snapshotLen: number; ascent?: AscentInfo; entry?: EntryInfo }>;
  post(msg: FromWorker, transfer?: Transferable[]): void;
  now(): number;
  every(ms: number, fn: () => void): () => void;
}

/**
 * The physics worker's message handler and tick loop (C93):
 * - time owed is capped per tick and the excess dropped (payOwedTime);
 * - setTimeScale refuses NaN, ±Infinity, negative and > MAX_TIME_SCALE with an
 *   error message and keeps the previous scale;
 * - an exception in the tick loop is posted as an error and stops the loop,
 *   instead of being thrown inside setInterval where the main thread never sees it.
 */
export function createSimWorker(env: WorkerEnv) {
  let sim: WorkerSim | null = null;
  let writer: SnapshotWriter | null = null;
  let fallbackBuf: Float64Array | null = null;
  let timeScale = 1;
  let maxScale = MAX_TIME_SCALE;
  let paused = false;
  let owedMs = 0;
  let last = 0;
  let stop: (() => void) | null = null;

  const fail = (e: unknown) => env.post({ type: 'error', message: e instanceof Error ? `${e.name}: ${e.message}` : String(e) });

  function tick() {
    if (!sim) return;
    try {
      const now = env.now();
      const realMs = now - last;
      last = now;
      if (!paused) {
        // Time acceleration changes how many fixed steps run, never dt.
        const r = payOwedTime(owedMs, realMs, timeScale, DT_MS, MAX_STEPS_PER_TICK);
        owedMs = r.owedMs;
        if (r.steps > 0) sim.step(r.steps);
      }
      if (writer) {
        sim.snapshot_into(writer.nextSlot());
        writer.publish();
      } else if (fallbackBuf) {
        sim.snapshot_into(fallbackBuf);
        const copy = fallbackBuf.slice();
        env.post({ type: 'snapshot', data: copy }, [copy.buffer]);
      }
    } catch (e) {
      stop?.();
      stop = null;
      sim = null;
      fail(e);
    }
  }

  /** A flight was just loaded: its largest time scale holds, and the time that loading took is not owed. */
  function begin(largest: number) {
    maxScale = largest;
    timeScale = Math.min(timeScale, maxScale);
    owedMs = 0;
    last = env.now();
  }

  async function onMessage(msg: ToWorker) {
    try {
      if (msg.type === 'init') {
        const loaded = await env.loadSim();
        sim = loaded.sim;
        const len = loaded.snapshotLen;
        if (msg.buffer && msg.buffer.byteLength >= channelBytes(len)) {
          writer = new SnapshotWriter(msg.buffer, len);
        } else {
          fallbackBuf = new Float64Array(len);
        }
        last = env.now();
        stop = env.every(PUBLISH_MS, tick);
        env.post({ type: 'ready', snapshotLen: len, shared: writer !== null, ascent: loaded.ascent, entry: loaded.entry });
      } else if (msg.type === 'setTimeScale') {
        const c = checkTimeScale(msg.scale, maxScale);
        if (c.ok) timeScale = c.scale;
        else env.post({ type: 'error', message: c.message });
      } else if (msg.type === 'pause') {
        paused = msg.paused;
      } else if (msg.type === 'setConfig') {
        if (!sim) env.post({ type: 'error', message: 'setConfig before init' });
        else if (!sim.set_config(msg.config)) env.post({ type: 'error', message: `unknown config ${msg.config}` });
        else maxScale = MAX_TIME_SCALE; // set_config drops a loaded flight
      } else if (msg.type === 'loadAscent') {
        if (!sim) env.post({ type: 'error', message: 'loadAscent before init' });
        else {
          sim.load_ascent(msg.shipDryKg, HOLD_ACCELERATION);
          begin(MAX_FLIGHT_TIME_SCALE);
          env.post({ type: 'ascentLoaded', shipDryKg: msg.shipDryKg });
        }
      } else if (msg.type === 'loadEntry') {
        if (!sim) env.post({ type: 'error', message: 'loadEntry before init' });
        else {
          sim.load_entry();
          begin(MAX_ENTRY_TIME_SCALE);
          env.post({ type: 'entryLoaded' });
        }
      }
    } catch (e) {
      fail(e);
    }
  }

  return { onMessage, tick, state: () => ({ owedMs, timeScale, paused, running: stop !== null }) };
}

// Wire the handler to the real worker scope (absent when a test imports this module).
if (typeof WorkerGlobalScope !== 'undefined' && self instanceof WorkerGlobalScope) {
  const ctx = self as unknown as DedicatedWorkerGlobalScope;
  const w = createSimWorker({
    loadSim: async () => {
      const { default: init, Sim } = await import('../wasm/pkg/starship_core.js');
      await init();
      const range = (hold: boolean): [number, number] => {
        const [low, high] = Sim.ship_dry_mass_range(hold);
        return [low, high];
      };
      return { sim: new Sim(), snapshotLen: Sim.snapshot_len(), ascent: { shipDryRangeKg: range(HOLD_ACCELERATION), shipDryRangeFullThrustKg: range(!HOLD_ACCELERATION), shipDryAnalogKg: Sim.ship_dry_mass_analog(), flags: Sim.ascent_flags() }, entry: { label: Sim.entry_label(), explanation: Sim.entry_explanation() } };
    },
    post: (msg, transfer = []) => ctx.postMessage(msg, transfer),
    now: () => performance.now(),
    every: (ms, fn) => {
      const id = setInterval(fn, ms);
      return () => clearInterval(id);
    },
  });
  ctx.onmessage = (ev: MessageEvent<ToWorker>) => void w.onMessage(ev.data);
  // Errors outside the handlers (e.g. a failed module load) also reach the main thread.
  ctx.addEventListener('error', (ev) => ctx.postMessage({ type: 'error', message: ev.message } satisfies FromWorker));
  ctx.addEventListener('unhandledrejection', (ev) => ctx.postMessage({ type: 'error', message: String(ev.reason) } satisfies FromWorker));
}
