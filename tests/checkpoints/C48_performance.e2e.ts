// C48 — Performance budget (spec §13.6).
// Pass: one powered-flight physics step (42 Raptor L0 engines, atmosphere,
// aero tables, J2 gravity, 4 slosh pendulums, 6DOF RK4, ten 0.1 ms contact
// sub-steps) costs ≤ 80 µs in the WASM build — measured (median of 7) in
// Chromium, Firefox and WebKit (Safari's engine), taking the slowest — and the
// 50 ms coast step sustains ≥ 100× real time. Budgets are design values (§2.2).
// C129 part 2 (external audit 2026-12-05 §4.2 item 5): those budgets left a
// 26× and a 6,400× margin over what CI measures, for a benchmark that is a
// reduced model and discards the contact result. Tightened gates (【推導】):
//  * powered step ≤ 40 µs: half the §2.2 budget of 80 µs, so the work the
//    benchmark leaves out (full contact handling, the rest of the vehicle
//    model) can take as much again and the full step still fits the budget
//    that keeps 10× real time at 1 kHz (§2.2 item 4).
//  * coast ≥ 1250×: a 50 ms coast step does a subset of a powered step's work
//    (no engines, no contact sub-steps), so it may cost at most the powered
//    gate: 50 ms / 40 µs = 1250×.
// The SPEC (§11) says these are numerical settings to be recalibrated after
// measurement. The slowest values seen in nine CI runs before setting the
// gates were 15.44 µs and 74,516× (Firefox), so the gates were chosen after
// seeing results; the margin is 2.6× and 60× against those.
import { chromium, expect, firefox, test, webkit } from '@playwright/test';

test('C48 powered step ≤ 40 µs and coast ≥ 1250× in three browser engines (spec budget 80 µs, 100×)', async () => {
  test.setTimeout(180_000);
  const results: Record<string, { us: number; coast: number }> = {};
  for (const [name, type] of [['chromium', chromium], ['firefox', firefox], ['webkit', webkit]] as const) {
    const browser = await type.launch();
    const page = await browser.newPage();
    await page.goto('http://localhost:4173/bench.html');
    const us = page.getByTestId('powered-us');
    await expect(us).not.toHaveText('--', { timeout: 120_000 });
    results[name] = { us: Number(await us.textContent()), coast: Number(await page.getByTestId('coast-factor').textContent()) };
    await browser.close();
  }
  const slowest = Math.max(...Object.values(results).map((r) => r.us));
  const minCoast = Math.min(...Object.values(results).map((r) => r.coast));
  console.log(`C48: ${JSON.stringify(results)} → slowest powered step ${slowest} µs, slowest coast ${minCoast}×`);
  expect(budgetProblems(results)).toEqual([]);
  // Deliberately broken results (as in C95) must be rejected by the same check.
  // The broken values are fixed multiples of the gates, not of what this run
  // measured, so the control does not depend on how fast the CI machine is.
  const broken: [string, Record<string, { us: number; coast: number }>][] = [
    ['powered step at twice the gate', { ...results, firefox: { ...results.firefox, us: 2 * POWERED_US } }],
    ['coast at half the gate', { ...results, webkit: { ...results.webkit, coast: COAST_FACTOR / 2 } }],
    ['no measurement', { ...results, chromium: { us: NaN, coast: NaN } }],
  ];
  for (const [name, b] of broken) expect(budgetProblems(b).length, name).toBeGreaterThan(0);
});

const POWERED_US = 40;
const COAST_FACTOR = 50_000 / POWERED_US; // 50 ms coast step at the powered gate

function budgetProblems(r: Record<string, { us: number; coast: number }>): string[] {
  const out: string[] = [];
  for (const [name, x] of Object.entries(r)) {
    if (!(x.us <= POWERED_US)) out.push(`${name}: powered step ${x.us} µs > ${POWERED_US} µs`);
    if (!(x.coast >= COAST_FACTOR)) out.push(`${name}: coast ${x.coast}× < ${COAST_FACTOR}×`);
  }
  return out;
}
