export type ToWorker =
  | { type: 'init'; buffer: SharedArrayBuffer | null }
  | { type: 'setTimeScale'; scale: number }
  | { type: 'pause'; paused: boolean }
  | { type: 'setConfig'; config: number };

export type FromWorker =
  | { type: 'ready'; snapshotLen: number; shared: boolean }
  | { type: 'snapshot'; data: Float64Array }
  | { type: 'error'; message: string };

/** Snapshot field indices (must match core/src/lib.rs SNAPSHOT layout v2). */
export const SNAP = { VERSION: 0, T: 1, STEPS: 2, CONFIG: 3 } as const;
export const SNAPSHOT_VERSION = 2;
/** Config codes (core/src/lib.rs CONFIG_*), C83. */
export const CONFIG_CODE: Record<string, number> = { block2: 0, v3: 1 };
