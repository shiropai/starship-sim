export type ToWorker =
  | { type: 'init'; buffer: SharedArrayBuffer | null }
  | { type: 'setTimeScale'; scale: number }
  | { type: 'pause'; paused: boolean };

export type FromWorker =
  | { type: 'ready'; snapshotLen: number; shared: boolean }
  | { type: 'snapshot'; data: Float64Array }
  | { type: 'error'; message: string };

/** Snapshot field indices (must match core/src/lib.rs SNAPSHOT layout v1). */
export const SNAP = { VERSION: 0, T: 1, STEPS: 2 } as const;
export const SNAPSHOT_VERSION = 1;
