// C58 — Engine panel shows the calibrated chamber pressure with its
// assumptions (spec §15.4). Pass: the readout shows the value, labels it as a
// calibrated model value (not measured), and lists the 2019-throat assumption;
// the accessible structure matches the snapshot (platform-independent).
import { expect, test } from '@playwright/test';

test('C58 engine panel shows Pc with its assumptions', async ({ page }) => {
  await page.goto('/');
  const pc = page.getByTestId('readout-raptor.raptor3.l1.chamber_pressure_100');
  await expect(pc.getByTestId('value')).toHaveText('344.2');
  await expect(pc.getByTestId('status')).toHaveText('校準值（模型推導，非實測）');
  await expect(pc.getByTestId('assumptions')).toContainText('2019 booster-engine throat');
  // No-data rule: an unverified value renders "--".
  await expect(page.getByTestId('readout-raptor.raptor3.isp_sl').getByTestId('value')).toHaveText('--');
  await expect(pc).toMatchAriaSnapshot(`
    - region "燃燒室壓力（100% 節流）":
      - strong: "344.2"
      - text: /校準值/
      - list:
        - listitem: /2019 booster-engine throat/
        - listitem: /area ratio/
        - listitem: /c\\* efficiency/
        - listitem: /thrust coefficient/
        - listitem: /O\\/F 3\\.6/
  `);
});
