// C83 — Configuration selector in the page (spec §16.7). Pass: the page opens
// in V2 (Raptor 2 engine bench, no estimate banner, core reports config 0);
// choosing V3 switches the vehicle table, the engine bench (Raptor 3) and the
// core (config 1) together and shows the persistent "推估：由 V2 數據推算"
// banner with the number of estimated values; switching back hides it.
import { expect, test } from '@playwright/test';

test('C83 V2 default, V3 selectable with estimate banner', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByTestId('hud-config')).toHaveAttribute('data-config', 'block2');
  await expect(page.getByTestId('hud-config')).toHaveAttribute('data-sim-config', '0');
  await expect(page.getByTestId('engine-panel')).toHaveAttribute('data-engine', 'raptor2');
  await expect(page.getByTestId('estimate-banner')).toHaveCount(0);

  await page.getByTestId('config-v3').click();
  await expect(page.getByTestId('hud-config')).toHaveAttribute('data-config', 'v3');
  await expect(page.getByTestId('hud-config')).toHaveAttribute('data-sim-config', '1');
  await expect(page.getByTestId('engine-panel')).toHaveAttribute('data-engine', 'raptor3');
  await expect(page.getByTestId('vehicle-roles')).toHaveAttribute('data-config', 'v3');
  const banner = page.getByTestId('estimate-banner');
  await expect(banner).toContainText('推估：由 V2 數據推算');
  const n = Number(await banner.getByTestId('estimate-count').textContent());
  const miss = Number(await banner.getByTestId('missing-count').textContent());
  await expect(banner.getByTestId('estimate-item')).toHaveCount(n);
  await expect(banner.getByTestId('missing-item')).toHaveCount(miss);
  expect(n + miss).toBeGreaterThan(0); // V3 still lacks published dry masses (C85)

  await page.getByTestId('config-block2').click();
  await expect(page.getByTestId('estimate-banner')).toHaveCount(0);
  await expect(page.getByTestId('hud-config')).toHaveAttribute('data-sim-config', '0');
});
