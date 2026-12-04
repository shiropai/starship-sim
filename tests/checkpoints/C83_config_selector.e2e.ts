// C83 — V3 only on the page (spec §16.7, Nicholas 12/4). Pass: the page loads
// V3 (Raptor 3 engine bench, vehicle table v3, core reports config 1), has no
// V2 option anywhere, and always shows the "推估：由 V2 數據推算" banner with
// the number of estimated and missing values.
import { expect, test } from '@playwright/test';

test('C83 page shows V3 only with the estimate banner', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByTestId('hud-config')).toHaveAttribute('data-config', 'v3');
  await expect(page.getByTestId('hud-config')).toHaveAttribute('data-sim-config', '1');
  await expect(page.getByTestId('engine-panel')).toHaveAttribute('data-engine', 'raptor3');
  await expect(page.getByTestId('vehicle-roles')).toHaveAttribute('data-config', 'v3');
  await expect(page.getByTestId('config-block2')).toHaveCount(0);
  await expect(page.getByRole('button', { name: /V2|Block 2/ })).toHaveCount(0);
  const banner = page.getByTestId('estimate-banner');
  await expect(banner).toContainText('推估：由 V2 數據推算');
  const n = Number(await banner.getByTestId('estimate-count').textContent());
  const miss = Number(await banner.getByTestId('missing-count').textContent());
  await expect(banner.getByTestId('estimate-item')).toHaveCount(n);
  await expect(banner.getByTestId('missing-item')).toHaveCount(miss);
  expect(n + miss).toBeGreaterThan(0);
});
