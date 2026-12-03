// C58 — Engine panel shows the calibrated chamber pressure with its
// assumptions (spec §15.4). Pass: the readout shows the value, labels it as a
// calibrated model value (not measured), and lists the 2019-throat assumption;
// the accessible structure matches the snapshot (platform-independent).
import { expect, test } from '@playwright/test';

test('C58 engine panel shows Pc with its assumptions', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('config-v3').click(); // Raptor 3 bench (V2 is the default since C83)
  const pc = page.getByTestId('readout-raptor.raptor3.l1.chamber_pressure_100');
  await expect(pc.getByTestId('value')).toHaveText('357.0');
  await expect(pc.getByTestId('status')).toHaveText('校準值（模型推導，非實測）');
  await expect(pc.getByTestId('assumptions')).toContainText('throat: analog of the 2019 booster engine');
  // No-data rule: an unverified value renders "--".
  await expect(page.getByTestId('readout-raptor.raptor3.isp_sl').getByTestId('value')).toHaveText('--');
  await expect(pc).toMatchAriaSnapshot(`
    - region "燃燒室壓力（100% 節流）":
      - strong: "357.0"
      - text: /校準值/
      - list:
        - listitem: /throat. analog of the 2019 booster engine/
        - listitem: /area ratio. analog/
        - listitem: /c\\* efficiency. analog/
        - listitem: /CF efficiency. analog/
        - listitem: /Family O\\/F/
        - listitem: /nozzle-inlet stagnation pressure/
  `);
});
