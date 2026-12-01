// C48 — Performance budget (spec §13.6).
// Pass: one powered-flight physics step (42 Raptor L0 engines, atmosphere,
// aero tables, J2 gravity, 4 slosh pendulums, 6DOF RK4, ten 0.1 ms contact
// sub-steps) costs ≤ 80 µs in the WASM build — measured (median of 7) in
// Chromium, Firefox and WebKit (Safari's engine), taking the slowest — and the
// 50 ms coast step sustains ≥ 100× real time. Budgets are design values (§2.2).
import { chromium, expect, firefox, test, webkit } from '@playwright/test';

test('C48 powered step ≤ 80 µs and coast ≥ 100× in three browser engines', async () => {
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
  expect(slowest).toBeLessThanOrEqual(80);
  expect(minCoast).toBeGreaterThanOrEqual(100);
});
