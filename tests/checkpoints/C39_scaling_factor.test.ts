// C39 / C63 scaling factor R (supervisor ruling 25 amendment, 2026-12-11):
// R = M4 Pro 16-core score / reference-device score for each independent
// graphics benchmark and each reference device (Apple M1 8-core, Intel Iris
// Xe 96 EU); C39 uses the largest R. Analog (【類比】): no reference device
// was measured. The file and the choice of tests are fixed before any
// full-scene result; this test recomputes R and the spreads from the data
// so a change to the data cannot silently change R.
// Pass: at least two independent graphics benchmarks with results for all
// three GPUs; R equals the largest ratio (236.4 / 43.7). Whether C39 itself
// passes is judged later on the full scene (p95 <= 16.7 ms / R).
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

type Scores = Record<'m4_pro_16c' | 'm1' | 'iris_xe_96eu', { median: number }>;
const doc = parse(readFileSync('data/reference/gpu/c39_scaling.yaml', 'utf8')) as { benchmarks: Record<string, Scores> };

export function scalingFactors(benchmarks: Record<string, Scores>) {
  const rows = Object.entries(benchmarks).flatMap(([name, s]) =>
    (['m1', 'iris_xe_96eu'] as const).map((dev) => ({ name, dev, r: s.m4_pro_16c.median / s[dev].median })));
  const rs = rows.map((x) => x.r);
  const perDevice = (dev: string) => rows.filter((x) => x.dev === dev).map((x) => x.r);
  const spread = (a: number[]) => Math.max(...a) / Math.min(...a);
  return { rows, rMax: Math.max(...rs), spreadAll: spread(rs), spreadM1: spread(perDevice('m1')), spreadIrisXe: spread(perDevice('iris_xe_96eu')) };
}

describe('C39 scaling factor R (ruling 25 amendment)', () => {
  it('uses at least two independent benchmarks with all three GPUs', () => {
    expect(Object.keys(doc.benchmarks).length).toBeGreaterThanOrEqual(2);
    for (const s of Object.values(doc.benchmarks))
      for (const dev of ['m4_pro_16c', 'm1', 'iris_xe_96eu'] as const) expect(s[dev].median).toBeGreaterThan(0);
  });
  it('R is the largest ratio, set by Iris Xe on GFXBench Aztec High', () => {
    const f = scalingFactors(doc.benchmarks);
    console.log(`C39: R ${f.rows.map((x) => `${x.name}/${x.dev} ${x.r.toFixed(3)}`).join(', ')}; R max ${f.rMax.toFixed(3)}; spread all ${f.spreadAll.toFixed(3)}, M1 ${f.spreadM1.toFixed(3)}, Iris Xe ${f.spreadIrisXe.toFixed(3)}; C39 frame p95 gate on M4 Pro ${(16.7 / f.rMax).toFixed(3)} ms`);
    expect(f.rMax).toBeCloseTo(236.4 / 43.7, 10);
  });
});
