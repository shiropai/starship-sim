// C92 — an error inside the core becomes a JS exception and reaches the main
// thread (spec §16.9 C92; Duet D-15, supervisor D-15 review 1, item 1).
// Pass: the wasm export Sim.load_ascent throws for a Ship dry mass of NaN, 0,
// −1 or undefined, with a message naming ship_dry, and does not throw for a
// legal value (an end of Sim.ship_dry_mass_range); in the worker
// (createSimWorker, the C93 harness) that exception is posted to the main
// thread as one { type: 'error' } message naming ship_dry and the loop stops;
// a legal value posts no error (counterexample).
//
// What this does not show: no existing wasm export lets an illegal state reach
// the RK4 step itself, so the Err of try_rk4_step and plane_contact is covered
// by the Rust test C92_integrator.rs. This file shows the path that every such
// Err takes out of the core: Result<_, JsError> in the export, a thrown JS
// exception, the worker's error message to the main thread.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { beforeAll, describe, expect, it } from 'vitest';
import init, { Sim } from '../../web/src/wasm/pkg/starship_core.js';
import type { FromWorker } from '../../web/src/sim/protocol';
import { PUBLISH_MS, createSimWorker, type WorkerSim } from '../../web/src/sim/sim.worker';

beforeAll(async () => {
  const wasm = readFileSync(fileURLToPath(new URL('../../web/src/wasm/pkg/starship_core_bg.wasm', import.meta.url)));
  await init({ module_or_path: wasm });
});

const message = (f: () => unknown): string => {
  try {
    f();
  } catch (e) {
    return e instanceof Error ? e.message : String(e);
  }
  return '';
};

describe('C92 wasm export: the core error is thrown', () => {
  it('load_ascent throws for NaN, 0, −1 and undefined, naming ship_dry', () => {
    for (const bad of [NaN, 0, -1, undefined]) {
      const sim = new Sim();
      const m = message(() => sim.load_ascent(bad, true));
      console.log(`C92: load_ascent(${bad}) threw: ${m}`);
      expect(m, `load_ascent(${bad})`).toContain('ship_dry');
      sim.free();
    }
  });

  it('load_ascent does not throw for a legal Ship dry mass (counterexample)', () => {
    const [low, high] = Sim.ship_dry_mass_range(true);
    for (const ok of [low, high]) {
      const sim = new Sim();
      expect(() => sim.load_ascent(ok, true)).not.toThrow();
      sim.free();
    }
  });
});

/** The C93 fake environment around the real wasm Sim: manual clock and ticks. */
function harness(sim: WorkerSim) {
  let clock = 0;
  const posted: FromWorker[] = [];
  let ticker: (() => void) | null = null;
  const w = createSimWorker({
    loadSim: async () => ({ sim, snapshotLen: Sim.snapshot_len() }),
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
    errors: () => posted.filter((m) => m.type === 'error') as { type: 'error'; message: string }[],
    advance(ms: number) {
      clock += ms;
      ticker?.();
    },
    running: () => ticker !== null,
  };
}

/** The real wasm Sim, whose step first loads the ascent with the given Ship dry mass. */
function simLoadingInStep(shipDry: number | undefined): WorkerSim {
  const real = new Sim();
  let loaded = false;
  return {
    step: (n) => {
      if (!loaded) {
        loaded = true;
        real.load_ascent(shipDry, true);
      }
      real.step(n);
    },
    snapshot_into: (out) => real.snapshot_into(out),
    set_config: (c) => real.set_config(c),
    load_ascent: (kg, hold) => real.load_ascent(kg ?? undefined, hold),
    load_entry: () => real.load_entry(),
  };
}

describe('C92 the wasm exception reaches the main thread through the worker', () => {
  it('an illegal Ship dry mass in step is one error message naming ship_dry and stops the loop', async () => {
    const h = harness(simLoadingInStep(NaN));
    await h.w.onMessage({ type: 'init', buffer: null });
    expect(h.running()).toBe(true);
    h.advance(PUBLISH_MS);
    console.log(`C92: worker error message: ${h.errors()[0]?.message}`);
    expect(h.errors().length).toBe(1);
    expect(h.errors()[0].message).toContain('ship_dry');
    expect(h.running()).toBe(false);
    h.advance(PUBLISH_MS);
    expect(h.errors().length).toBe(1);
  });

  it('a legal Ship dry mass posts no error and the loop keeps running (counterexample)', async () => {
    const [low] = Sim.ship_dry_mass_range(true);
    const h = harness(simLoadingInStep(low));
    await h.w.onMessage({ type: 'init', buffer: null });
    h.advance(PUBLISH_MS);
    h.advance(PUBLISH_MS);
    expect(h.errors()).toEqual([]);
    expect(h.running()).toBe(true);
  });
});
