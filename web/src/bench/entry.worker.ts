/// <reference lib="webworker" />
// The guided entry (C136) flown once, as fast as it goes: how long a guidance period of 2 s
// takes here, and the hash of every point, which is the same in every browser.
import init, { Sim } from '../wasm/pkg/starship_core.js';
import { ENTRY_ENDED, SNAP } from '../sim/protocol';

/** One guidance period in steps of 1 ms. */
const STEPS_PER_PERIOD = 2000;
/** More periods than the entry has. */
const MOST_PERIODS = 5000;

export interface EntryTiming {
  loadMs: number;
  meanMs: number;
  longestMs: number;
  /** How many times faster than real time the whole entry was worked out. */
  factor: number;
  /** The same for the 60 s that took longest. */
  slowestMinuteFactor: number;
  hash: string;
}

const PERIODS_PER_MINUTE = 30;
const S_PER_PERIOD = 2;
const MS_PER_S = 1000;

const ctx = self as unknown as DedicatedWorkerGlobalScope;
ctx.onmessage = async () => {
  await init();
  const sim = new Sim();
  const begun = performance.now();
  sim.load_entry();
  const loadMs = performance.now() - begun;
  const snap = new Float64Array(Sim.snapshot_len());
  const took: number[] = [];
  do {
    const t = performance.now();
    sim.step(STEPS_PER_PERIOD);
    took.push(performance.now() - t);
    sim.snapshot_into(snap);
  } while (snap[SNAP.PHASE] !== ENTRY_ENDED && took.length < MOST_PERIODS);
  const sum = (x: number[]) => x.reduce((a, b) => a + b, 0);
  const factor = (x: number[]) => (x.length * S_PER_PERIOD * MS_PER_S) / sum(x);
  const minutes = took.slice(PERIODS_PER_MINUTE - 1).map((_, i) => factor(took.slice(i, i + PERIODS_PER_MINUTE)));
  ctx.postMessage({
    loadMs, meanMs: sum(took) / took.length, longestMs: Math.max(...took), factor: factor(took),
    slowestMinuteFactor: Math.min(...minutes), hash: sim.entry_hash().toString(16).padStart(16, '0'),
  } satisfies EntryTiming);
};
