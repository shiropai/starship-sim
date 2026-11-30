import { SnapshotReader, channelBytes } from './channel';
import type { FromWorker, ToWorker } from './protocol';

/** Upper bound for the shared buffer; the worker reports the real length. */
const MAX_SNAPSHOT_LEN = 4096;

/** Render-thread handle to the physics Worker. */
export class SimClient {
  private worker: Worker;
  private reader: SnapshotReader | null = null;
  private buffer: SharedArrayBuffer | null = null;
  private latest: Float64Array | null = null;
  readonly ready: Promise<{ shared: boolean }>;

  constructor() {
    this.worker = new Worker(new URL('./sim.worker.ts', import.meta.url), { type: 'module' });
    const canShare = typeof SharedArrayBuffer !== 'undefined' && globalThis.crossOriginIsolated === true;
    this.buffer = canShare ? new SharedArrayBuffer(channelBytes(MAX_SNAPSHOT_LEN)) : null;
    this.ready = new Promise((resolve, reject) => {
      this.worker.onmessage = (ev: MessageEvent<FromWorker>) => {
        const m = ev.data;
        if (m.type === 'ready') {
          this.latest = new Float64Array(m.snapshotLen);
          if (m.shared && this.buffer) this.reader = new SnapshotReader(this.buffer, m.snapshotLen);
          resolve({ shared: m.shared });
        } else if (m.type === 'snapshot') {
          this.latest = m.data;
        } else if (m.type === 'error') {
          reject(new Error(m.message));
        }
      };
    });
    this.send({ type: 'init', buffer: this.buffer });
  }

  send(msg: ToWorker) {
    this.worker.postMessage(msg);
  }

  /** Latest snapshot, or null before the first publish. */
  snapshot(): Float64Array | null {
    if (this.reader && this.latest) {
      return this.reader.readLatest(this.latest) ? this.latest : null;
    }
    return this.latest;
  }

  dispose() {
    this.worker.terminate();
  }
}
