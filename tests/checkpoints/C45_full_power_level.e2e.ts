// C45 / supervisor ruling 4 — the engine bench shows the full-power-level point.
// Pass: the section shows the ox-rich temperature with both differences
// (932 K demonstrated, 800 K Soviet design maximum), the ⚠ 模型調整 label and
// every power-limited O/F point, and the margin of the design temperature to
// the design-point fold (ruling 7), as in data/reports/operable_of_range.json.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';

const rep = JSON.parse(readFileSync(fileURLToPath(new URL('../../data/reports/operable_of_range.json', import.meta.url)), 'utf8'));

test('C45 full-power-level point is shown with both ox-rich differences', async ({ page }) => {
  await page.goto('/');
  const box = page.getByTestId('full-power-level');
  await expect(box).toContainText('⚠ 模型調整');
  const f = rep.full_power_level;
  await expect(box.getByTestId('fpl-ox')).toContainText(`${f.ox_rich_K.toFixed(1)} K`);
  await expect(box.getByTestId('fpl-ox')).toContainText(`932 K +${f.ox_rich_minus_932K.toFixed(1)} K`);
  await expect(box.getByTestId('fpl-ox')).toContainText(`800 K 設計上限 +${f.ox_rich_minus_800K.toFixed(1)} K`);
  await expect(box.getByTestId('design-fold')).toContainText(`只差 ${rep.design_point.margin_to_fold_K.toFixed(2)} K`);
  await expect(box.getByTestId('design-finding')).toContainText('超出類比不確定度');
  await expect(box.getByTestId('model-limits')).toContainText('模型限制');
  for (const p of rep.power_limited) await expect(box.getByTestId('fpl-limited')).toContainText(p.engine_of.toFixed(1));
});
