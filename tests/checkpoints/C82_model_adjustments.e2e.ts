// C82 / spec §16.1 rule 9 — the page shows every model adjustment.
// Pass: the always-visible "⚠ 模型調整" section lists exactly the ids in
// data/reports/model_adjustments.json.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';

const rep = JSON.parse(readFileSync(fileURLToPath(new URL('../../data/reports/model_adjustments.json', import.meta.url)), 'utf8'));

test('C82 page lists every model adjustment', async ({ page }) => {
  await page.goto('/');
  const box = page.getByTestId('model-adjustments');
  await expect(box).toContainText('⚠ 模型調整');
  const ids = await box.getByTestId('model-adjustment').evaluateAll((els) => els.map((e) => e.getAttribute('data-id')));
  expect(ids.sort()).toEqual(rep.adjustments.map((a: { id: string }) => a.id).sort());
});
