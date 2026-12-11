// C63 (M0, supervisor ruling 25 §3 and amendment y2/y3): run-time geometry
// budget for LOD planning, derived from the M4 Pro WebGPU fit
// (data/reports/c63_gpu_bench_m4pro.json, t = t0 + a N_tri + b N_draw over
// per-repetition medians) and the C39 scaling factor R (Iris Xe, the slower
// reference device; data/reference/gpu/c39_scaling.yaml). Analog (【類比】):
// no reference device was measured, so the budget is for planning only and
// cannot tick C39; the flag passes to every LOD and asset decision using it.
//
// Geometry budget on the reference device: 5.0 ms (ruling 25 §3, a design
// allocation, not a measurement). On the M4 Pro this is B = 5.0 / R ms. With
// k opaque passes over the same geometry (k = 1 colour only; k = 2 colour
// plus one shadow-map pass at full cost, an upper bound because a depth-only
// pass is cheaper) the triangle budget for N_draw draw calls per pass is
//   N_tri = (B - t0 - k b N_draw) / (k a).
// The draw-count grid is a planning grid, not a physical value. Report-only:
// the same with R_min (Iris Xe, the faster bound of the spread) and with each
// fit coefficient raised by one standard error.
// Pass: the committed report (data/reports/c63_lod_budget.json) equals the
// recomputation, every grid point lies inside the benchmarked range (100 to
// 10,000 draws, up to 20 M triangles), and the budget stays positive.
// Regenerate with UPDATE_C63_BUDGET=1 npx vitest run tests/checkpoints/C63_lod_budget.test.ts
import { readFileSync, writeFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const GEOMETRY_BUDGET_REFERENCE_MS = 5.0; // ruling 25 §3
const IRIS_XE_R_MIN = 4.37; // ruling 25 supplement (y3): Iris Xe lower ratio, report-only
const DRAW_GRID = [100, 200, 500, 1000, 2000];
const PASSES = [1, 2];

type Fit = { t0_ms: number; a_ms_per_million_tris: number; b_us_per_draw: number; se_t0_ms: number; se_a_ms_per_million_tris: number; se_b_us_per_draw: number; rms_residual_ms: number };
type Point = { draws: number; total_tris: number };
const bench = JSON.parse(readFileSync('data/reports/c63_gpu_bench_m4pro.json', 'utf8')) as { fit_frame: Fit; points: Point[] };
const scaling = parse(readFileSync('data/reference/gpu/c39_scaling.yaml', 'utf8'));

const round = (x: number, d: number) => Math.round(x * 10 ** d) / 10 ** d;

export function triangleBudget(budgetMs: number, t0: number, aMsPerMtri: number, bUsPerDraw: number, draws: number, passes: number) {
  return (budgetMs - t0 - passes * (bUsPerDraw / 1000) * draws) / (passes * aMsPerMtri);
}

function table(r: number, f: Fit, bump: boolean) {
  const t0 = f.t0_ms + (bump ? f.se_t0_ms : 0);
  const a = f.a_ms_per_million_tris + (bump ? f.se_a_ms_per_million_tris : 0);
  const b = f.b_us_per_draw + (bump ? f.se_b_us_per_draw : 0);
  const budget = GEOMETRY_BUDGET_REFERENCE_MS / r;
  return {
    budget_m4pro_ms: round(budget, 4),
    rows: PASSES.flatMap((k) => DRAW_GRID.map((n) => ({ passes: k, draws_per_pass: n, million_tris_per_pass: round(triangleBudget(budget, t0, a, b, n, k), 3) }))),
  };
}

export function lodBudget() {
  // R as in C39_scaling_factor.test.ts: the largest M4 Pro / reference-device ratio.
  const benches = Object.values(scaling.benchmarks) as Record<string, { median: number }>[];
  const r = Math.max(...benches.flatMap((s) => ['m1', 'iris_xe_96eu'].map((d) => s.m4_pro_16c.median / s[d].median)));
  const f = bench.fit_frame;
  return {
    note: 'C63 run-time geometry budget (ruling 25 §3, amendment y2, supplement y3). 【類比】 planning only: R is a public-benchmark scaling, not a reference-device measurement; cannot tick C39. Fit over per-repetition medians; the C39 gate is on the full-scene p95.',
    geometry_budget_reference_ms: GEOMETRY_BUDGET_REFERENCE_MS,
    r_max: round(r, 4),
    fit: { t0_ms: f.t0_ms, a_ms_per_million_tris: f.a_ms_per_million_tris, b_us_per_draw: f.b_us_per_draw, rms_residual_ms: f.rms_residual_ms },
    formula: 'N_tri = (5.0 / R - t0 - k b N_draw) / (k a); k = 1 colour pass, k = 2 adds a shadow pass at full cost (upper bound)',
    budget: table(r, f, false),
    report_only: {
      r_min_iris_xe: { r: IRIS_XE_R_MIN, ...table(IRIS_XE_R_MIN, f, false) },
      fit_plus_one_se: table(r, f, true),
      fit_residual_vs_budget: round(f.rms_residual_ms / (GEOMETRY_BUDGET_REFERENCE_MS / r), 3),
    },
  };
}

describe('C63 run-time geometry budget (ruling 25 §3)', () => {
  const report = lodBudget();
  const text = `${JSON.stringify(report, null, 2)}\n`;
  const path = 'data/reports/c63_lod_budget.json';
  if (process.env.UPDATE_C63_BUDGET) writeFileSync(path, text);

  it('committed report equals the recomputation', () => {
    expect(readFileSync(path, 'utf8')).toBe(text);
  });

  it('grid lies inside the benchmarked range and the budget is positive', () => {
    const maxDraws = Math.max(...bench.points.map((p) => p.draws));
    const minDraws = Math.min(...bench.points.map((p) => p.draws));
    const maxTris = Math.max(...bench.points.map((p) => p.total_tris)) / 1e6;
    for (const row of report.budget.rows) {
      expect(row.draws_per_pass).toBeGreaterThanOrEqual(minDraws);
      expect(row.draws_per_pass).toBeLessThanOrEqual(maxDraws);
      expect(row.million_tris_per_pass).toBeGreaterThan(0);
      expect(row.million_tris_per_pass).toBeLessThanOrEqual(maxTris);
    }
    const pick = (k: number, n: number) => report.budget.rows.find((x) => x.passes === k && x.draws_per_pass === n)!.million_tris_per_pass;
    console.log(`C63: geometry budget on M4 Pro ${report.budget.budget_m4pro_ms} ms (5.0 ms / R ${report.r_max}); 1 pass: ${pick(1, 100)} M tris at 100 draws, ${pick(1, 1000)} M at 1000; 2 passes: ${pick(2, 100)} / ${pick(2, 1000)} M per pass; fit RMS residual ${report.report_only.fit_residual_vs_budget} of the budget (report-only)`);
  });
});
