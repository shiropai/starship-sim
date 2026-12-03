// C86 — Flagged values on screen (spec §16.1 rule 7). Pass: the main page
// shows the always-visible list of unofficial/simulated values, and it holds
// exactly the values in data/reports/flagged_values.json for vehicle.yaml.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';

const report = JSON.parse(readFileSync(fileURLToPath(new URL('../../data/reports/flagged_values.json', import.meta.url)), 'utf8'));

test('C86 page lists every flagged vehicle value', async ({ page }) => {
  await page.goto('/');
  const list = page.getByTestId('flagged-list');
  await expect(list).toBeVisible();
  const want = report.values.filter((v: { file: string }) => v.file === 'data/vehicle.yaml').map((v: { path: string }) => v.path).sort();
  const got = (await list.getByTestId('flagged-item').evaluateAll((els) => els.map((e) => e.getAttribute('data-path')))).sort();
  expect(got).toEqual(want);
  expect(want.length).toBeGreaterThan(0);
});
