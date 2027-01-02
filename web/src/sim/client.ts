import { SnapshotReader, channelBytes } from './channel';
import type { AscentInfo, EntryInfo, FromWorker, ToWorker } from './protocol';

/** Upper bound for the shared buffer; the worker reports the real length. */
const MAX_SNAPSHOT_LEN = 4096;

/** The part of a Worker the client uses (lets tests pass a fake). */
export interface WorkerLike {
  onmessage: ((ev: MessageEvent<FromWorker>) => void) | null;
  onerror: ((ev: ErrorEvent | Event) => void) | null;
  onmessageerror: ((ev: MessageEvent) => void) | null;
  postMessage(msg: ToWorker): void;
  terminate(): void;
}

function defaultWorker(): WorkerLike {
  return new Worker(new URL('./sim.worker.ts', import.meta.url), { type: 'module' }) as unknown as WorkerLike;
}

/**
 * Render-thread handle to the physics Worker.
 *
 * C93: a worker failure reaches the main thread on every path. Before, an
 * `error` message after `ready` was dropped (the promise was already settled),
 * and an uncaught worker exception (`onerror`) or an undecodable message
 * (`onmessageerror`) was not listened to at all. Now each one rejects `ready`
 * if it is still pending, is kept in `error`, and is passed to every
 * `onError` listener.
 */
export class SimClient {
  private worker: WorkerLike;
  private reader: SnapshotReader | null = null;
  private buffer: SharedArrayBuffer | null = null;
  private latest: Float64Array | null = null;
  private listeners: ((message: string) => void)[] = [];
  private loadedListeners: ((shipDryKg: number) => void)[] = [];
  private entryListeners: (() => void)[] = [];
  /** First error reported by the worker, or null. */
  error: string | null = null;
  readonly ready: Promise<{ shared: boolean; ascent?: AscentInfo; entry?: EntryInfo }>;

  constructor(makeWorker: () => WorkerLike = defaultWorker) {
    this.worker = makeWorker();
    const canShare = typeof SharedArrayBuffer !== 'undefined' && globalThis.crossOriginIsolated === true;
    this.buffer = canShare ? new SharedArrayBuffer(channelBytes(MAX_SNAPSHOT_LEN)) : null;
    let rejectReady: (e: Error) => void = () => {};
    this.ready = new Promise((resolve, reject) => {
      rejectReady = reject;
      this.worker.onmessage = (ev: MessageEvent<FromWorker>) => {
        const m = ev.data;
        if (m.type === 'ready') {
          this.latest = new Float64Array(m.snapshotLen);
          if (m.shared && this.buffer) this.reader = new SnapshotReader(this.buffer, m.snapshotLen);
          resolve({ shared: m.shared, ascent: m.ascent, entry: m.entry });
        } else if (m.type === 'snapshot') {
          this.latest = m.data;
        } else if (m.type === 'ascentLoaded') {
          for (const fn of this.loadedListeners) fn(m.shipDryKg);
        } else if (m.type === 'entryLoaded') {
          for (const fn of this.entryListeners) fn();
        } else if (m.type === 'error') {
          this.fail(m.message, rejectReady);
        }
      };
    });
    // Callers that only use onError must not see an unhandled rejection.
    this.ready.catch(() => {});
    this.worker.onerror = (ev) => {
      const msg = 'message' in ev && typeof ev.message === 'string' && ev.message ? ev.message : 'worker error';
      this.fail(msg, rejectReady);
    };
    this.worker.onmessageerror = () => this.fail('worker message could not be decoded', rejectReady);
    this.send({ type: 'init', buffer: this.buffer });
  }

  private fail(message: string, rejectReady: (e: Error) => void) {
    if (this.error === null) this.error = message;
    rejectReady(new Error(message));
    for (const fn of this.listeners) fn(message);
  }

  /** Call `fn` for every error the worker reports from now on. */
  onError(fn: (message: string) => void) {
    this.listeners.push(fn);
  }

  /** Call `fn` each time the core has accepted a flight. */
  onAscentLoaded(fn: (shipDryKg: number) => void) {
    this.loadedListeners.push(fn);
  }

  /** Call `fn` each time the core has put the Ship at the entry interface. */
  onEntryLoaded(fn: () => void) {
    this.entryListeners.push(fn);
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
