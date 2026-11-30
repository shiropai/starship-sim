// C02 — Snapshot channel: simulation time computed in the Worker reaches the
// page (spec §13.3). Pass: end-to-end test reads strictly increasing time.
import { expect, test } from '@playwright/test';

test('C02 worker sim time reaches the page and increases monotonically', async ({ page }) => {
  await page.goto('/');
  const el = page.getByTestId('sim-time');
  await expect(el).not.toHaveAttribute('data-t', '', { timeout: 15_000 });

  // The production build is served with COOP/COEP, so the SAB path must be used.
  await expect(page.getByTestId('channel-mode')).toHaveText('SharedArrayBuffer');

  const samples: number[] = [];
  for (let i = 0; i < 6; i++) {
    samples.push(Number(await el.getAttribute('data-t')));
    await page.waitForTimeout(250);
  }
  for (let i = 1; i < samples.length; i++) {
    expect(samples[i]).toBeGreaterThan(samples[i - 1]);
  }
  // Real-time pacing at 1×: ~1.25 s of wall clock should advance sim time by
  // roughly that much (loose bound; this is a channel test, not a timing test).
  const advanced = samples[samples.length - 1] - samples[0];
  expect(advanced).toBeGreaterThan(0.5);
  expect(advanced).toBeLessThan(5);
});
