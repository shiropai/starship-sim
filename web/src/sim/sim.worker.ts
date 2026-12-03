/// <reference lib="webworker" />
import init, { Sim } from '../wasm/pkg/starship_core.js';
import { SnapshotWriter, channelBytes } from './channel';
import type { FromWorker, ToWorker } from './protocol';

const ctx = self as unknown as DedicatedWorkerGlobalScope;
const PUBLISH_MS = 16; // spec §2.2: one snapshot every 16 ms
const DT_MS = 1; // spec §2.2: fixed 1 ms physics step
const MAX_STEPS_PER_TICK = 200_000; // guard against a stalled tab catching up

let sim: Sim | null = null;
let writer: SnapshotWriter | null = null;
let fallbackBuf: Float64Array | null = null;
let timeScale = 1;
let paused = false;
let owedMs = 0;
let last = 0;

function post(msg: FromWorker, transfer: Transferable[] = []) {
  ctx.postMessage(msg, transfer);
}

function tick() {
  if (!sim) return;
  const now = performance.now();
  const realMs = now - last;
  last = now;
  if (!paused) {
    // Time acceleration changes how many fixed steps run, never dt.
    owedMs += realMs * timeScale;
    const n = Math.min(Math.floor(owedMs / DT_MS), MAX_STEPS_PER_TICK);
    owedMs -= n * DT_MS;
    if (n > 0) sim.step(n);
  }
  if (writer) {
    sim.snapshot_into(writer.nextSlot());
    writer.publish();
  } else if (fallbackBuf) {
    sim.snapshot_into(fallbackBuf);
    const copy = fallbackBuf.slice();
    post({ type: 'snapshot', data: copy }, [copy.buffer]);
  }
}

ctx.onmessage = async (ev: MessageEvent<ToWorker>) => {
  const msg = ev.data;
  try {
    if (msg.type === 'init') {
      await init();
      sim = new Sim();
      const len = Sim.snapshot_len();
      if (msg.buffer && msg.buffer.byteLength >= channelBytes(len)) {
        writer = new SnapshotWriter(msg.buffer, len);
      } else {
        fallbackBuf = new Float64Array(len);
      }
      last = performance.now();
      setInterval(tick, PUBLISH_MS);
      post({ type: 'ready', snapshotLen: len, shared: writer !== null });
    } else if (msg.type === 'setTimeScale') {
      timeScale = msg.scale;
    } else if (msg.type === 'pause') {
      paused = msg.paused;
    } else if (msg.type === 'setConfig') {
      if (!sim?.set_config(msg.config)) post({ type: 'error', message: `unknown config ${msg.config}` });
    }
  } catch (e) {
    post({ type: 'error', message: String(e) });
  }
};
