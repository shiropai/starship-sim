export type ToWorker =
  | { type: 'init'; buffer: SharedArrayBuffer | null }
  | { type: 'setTimeScale'; scale: number }
  | { type: 'pause'; paused: boolean }
  | { type: 'setConfig'; config: number }
  /** Put the booster flight on the pad (C112). The Ship's dry mass is not public: the page must choose one. */
  | { type: 'loadAscent'; shipDryKg: number }
  /** Put the Ship at the entry interface (C136): a segment of its own, not the flight of the ascent. */
  | { type: 'loadEntry' };

/** What the core says about the booster flight, for the display (C41). */
export interface AscentInfo {
  /** Lower and upper end of the possible Ship dry mass [kg] in the scenario flown; not estimates. */
  shipDryRangeKg: readonly [number, number];
  /** The same at full thrust all the way, where the upper end is another. */
  shipDryRangeFullThrustKg: readonly [number, number];
  /** Dry mass of DLR's V2 Ship model [kg]: analog, not an estimate of V3. */
  shipDryAnalogKg: number;
  /** Text that must stand next to the flight's numbers. */
  flags: string;
}

/** What must stand next to the guided entry, in the core's words (C136). */
export interface EntryInfo {
  label: string;
  explanation: string;
}

export type FromWorker =
  | { type: 'ready'; snapshotLen: number; shared: boolean; ascent?: AscentInfo; entry?: EntryInfo }
  | { type: 'snapshot'; data: Float64Array }
  /** The core accepted this flight; a refused one gives 'error' instead. */
  | { type: 'ascentLoaded'; shipDryKg: number }
  | { type: 'entryLoaded' }
  | { type: 'error'; message: string };

/** Snapshot field indices (must match core/src/lib.rs SNAPSHOT layout v5). */
export const SNAP = {
  VERSION: 0, T: 1, STEPS: 2, CONFIG: 3,
  // Booster flight (C112), then the Ship (C138, from phase 7 on). PHASE 0: none loaded, the fields after it are NaN.
  PHASE: 4, MISSION_T: 5, RX: 6, RY: 7, RZ: 8, VX: 9, VY: 10, VZ: 11, MASS: 12, PROPELLANT: 13,
  HEIGHT: 14, GROUND_SPEED: 15, FLIGHT_PATH: 16, PITCH: 17, ALPHA: 18, MACH: 19, DYNAMIC_PRESSURE: 20,
  THROTTLE: 21, ENGINES: 22, THRUST: 23,
  // Only of the guided entry (C136, phases 11 and 12), whose fields 6 to 13, 16, 17 and 20 to 23 are NaN.
  BANK: 24, DISTANCE: 25, FIX: 26, KEPT: 27,
} as const;
export const SNAPSHOT_VERSION = 5;
/** Phase codes of the guided entry (core/src/lib.rs). */
export const ENTRY_FLYING = 11;
export const ENTRY_ENDED = 12;
/** Config codes (core/src/lib.rs CONFIG_*), C83. */
export const CONFIG_CODE: Record<string, number> = { block2: 0, v3: 1 };

/**
 * Largest time scale the worker accepts. Spec §2 item 4: powered and
 * atmospheric flight run at most 10×, 100× only in coast. The flight
 * (C112, C138) is powered from start to end.
 */
export const MAX_TIME_SCALE = 100;
export const MAX_FLIGHT_TIME_SCALE = 10;
/**
 * The guided entry (C136) works out its next 2 s in the browser while it flies. This is
 * what the slowest browser keeps up with (1.7 times real time in the slowest minute, on
 * GitHub); the guidance is never made simpler for speed.
 */
export const MAX_ENTRY_TIME_SCALE = 1;

/**
 * Check a requested time scale (C93). Returns the scale, or an error text for
 * a value the worker must refuse: not a number, NaN, ±Infinity, negative, or
 * above `max`. 0 is valid and runs no steps (like pause).
 */
export function checkTimeScale(scale: unknown, max: number = MAX_TIME_SCALE): { ok: true; scale: number } | { ok: false; message: string } {
  if (typeof scale !== 'number' || !Number.isFinite(scale) || scale < 0 || scale > max)
    return { ok: false, message: `setTimeScale: ${String(scale)} is not a number in [0, ${max}]` };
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
