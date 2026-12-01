/// <reference lib="webworker" />
import init, { CoastStep, PoweredStep } from '../wasm/pkg/starship_core.js';

const ctx = self as unknown as DedicatedWorkerGlobalScope;
ctx.onmessage = async (ev: MessageEvent<{ params: number[] }>) => {
  await init();
  const p = new PoweredStep(new Float64Array(ev.data.params));
  p.run(500); // warm-up
  const samples: number[] = [];
  for (let k = 0; k < 7; k++) {
    const t0 = performance.now();
    p.run(1000);
    samples.push(((performance.now() - t0) * 1000) / 1000); // µs per step
  }
  samples.sort((a, b) => a - b);
  const c = new CoastStep();
  c.run(1000);
  const t1 = performance.now();
  c.run(20000); // 1000 s of simulated coast at 50 ms
  const coastFactor = 1000 / ((performance.now() - t1) / 1000);
  ctx.postMessage({ poweredUs: samples[3], coastFactor });
};
