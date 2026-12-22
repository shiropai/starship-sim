export type ToWorker =
  | { type: 'init'; buffer: SharedArrayBuffer | null }
  | { type: 'setTimeScale'; scale: number }
  | { type: 'pause'; paused: boolean }
  | { type: 'setConfig'; config: number };

export type FromWorker =
  | { type: 'ready'; snapshotLen: number; shared: boolean }
  | { type: 'snapshot'; data: Float64Array }
  | { type: 'error'; message: string };

/** Snapshot field indices (must match core/src/lib.rs SNAPSHOT layout v3). */
export const SNAP = {
  VERSION: 0, T: 1, STEPS: 2, CONFIG: 3,
  // Booster flight (C112). PHASE 0: none loaded, the fields after it are NaN.
  PHASE: 4, MISSION_T: 5, RX: 6, RY: 7, RZ: 8, VX: 9, VY: 10, VZ: 11, MASS: 12, PROPELLANT: 13,
  HEIGHT: 14, GROUND_SPEED: 15, FLIGHT_PATH: 16, PITCH: 17, ALPHA: 18, MACH: 19, DYNAMIC_PRESSURE: 20,
  THROTTLE: 21, ENGINES: 22, THRUST: 23,
} as const;
export const SNAPSHOT_VERSION = 4;
/** Config codes (core/src/lib.rs CONFIG_*), C83. */
export const CONFIG_CODE: Record<string, number> = { block2: 0, v3: 1 };

/**
 * Largest time scale the worker accepts. Spec §2 item 4: powered and
 * atmospheric flight run at most 10×, 100× only in coast; the worker does not
 * know the phase, so it enforces the overall 100× ceiling.
 */
export const MAX_TIME_SCALE = 100;

/**
 * Check a requested time scale (C93). Returns the scale, or an error text for
 * a value the worker must refuse: not a number, NaN, ±Infinity, negative, or
 * above MAX_TIME_SCALE. 0 is valid and runs no steps (like pause).
 */
export function checkTimeScale(scale: unknown): { ok: true; scale: number } | { ok: false; message: string } {
  if (typeof scale !== 'number' || !Number.isFinite(scale) || scale < 0 || scale > MAX_TIME_SCALE)
    return { ok: false, message: `setTimeScale: ${String(scale)} is not a number in [0, ${MAX_TIME_SCALE}]` };
  return { ok: true, scale };
}

/**
 * Time owed to the physics after one worker tick (C93). Real time elapsed,
 * times the time scale, is added to the debt; whole fixed steps are paid out,
 * at most `maxSteps` of them. When the cap is reached (a throttled or sleeping
 * tab) the rest of the debt is dropped instead of carried, so the simulation
 * resumes at real-time pace rather than running at the cap for ever.
 * A non-finite or negative elapsed time adds nothing.
 */
export function payOwedTime(owedMs: number, realMs: number, timeScale: number, dtMs: number, maxSteps: number): { steps: number; owedMs: number; droppedMs: number } {
  const add = Number.isFinite(realMs) && realMs > 0 ? realMs * timeScale : 0;
  let owed = owedMs + add;
  const due = Math.floor(owed / dtMs);
  const steps = Math.min(due, maxSteps);
  owed -= steps * dtMs;
  let droppedMs = 0;
  if (due > maxSteps) {
    droppedMs = owed - (owed % dtMs);
    owed %= dtMs;
  }
  return { steps, owedMs: owed, droppedMs };
}
