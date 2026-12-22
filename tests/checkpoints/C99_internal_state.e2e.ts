// C99 / supervisor ruling 26 (MA-004) — the engine bench flags the internal
// pressures, pump powers and turbine pressure ratios.
// 介面測試（不驗物理）: compares the page with data/reports/c99_plausibility.json;
// the numbers themselves are checked by tests/checkpoints/C99_l1_plausibility.rs.
//
// Pass: every internal value is shown with the flag 「⚠ 模型調整（超出合理性門檻）」,
// the finding gives each flagged ratio with its gate and excess, thrust and
// specific impulse do not carry this flag, and the same check reports a
// problem on every page that was made wrong on purpose.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';

const rep = JSON.parse(readFileSync(fileURLToPath(new URL('../../data/reports/c99_plausibility.json', import.meta.url)), 'utf8')) as {
  internal_state: Record<string, number>;
  ratios: { value: number; gate: number; excess_percent: number; flagged: boolean }[];
};
const FLAG = '⚠ 模型調整（超出合理性門檻）';
const DIGITS = (key: string) => (key.endsWith('_bar') ? 0 : key.endsWith('_MW') ? 1 : 2);

async function problems(page: Page): Promise<string[]> {
  const shown = await page.getByTestId('internal-value').evaluateAll((els) => els.map((e) => [e.getAttribute('data-key') ?? '', e.textContent ?? ''] as const));
  const values = new Map(shown);
  const out: string[] = [];
  for (const [key, v] of Object.entries(rep.internal_state)) {
    const text = values.get(key) ?? '';
    if (!text.includes(`：${v.toFixed(DIGITS(key))} `)) out.push(`${key}: "${text}" lacks ${v}`);
    if (!text.includes(FLAG)) out.push(`${key}: no flag`);
  }
  const finding = (await page.getByTestId('plausibility-finding').allTextContents()).join('');
  for (const r of rep.ratios.filter((x) => x.flagged)) {
    const part = `${r.value.toFixed(2)}，超出門檻 ${r.gate.toFixed(2)} 達 ${r.excess_percent.toFixed(1)}%`;
    if (!finding.includes(part)) out.push(`finding lacks "${part}"`);
  }
  for (const path of ['raptor.raptor3.thrust_sl', 'raptor.raptor3.isp_sl']) {
    if (((await page.getByTestId(`readout-${path}`).textContent()) ?? '').includes(FLAG)) out.push(`${path} must not carry the flag`);
  }
  return out;
}

test('C99 介面測試（不驗物理）: internal pressures and powers are shown with the MA-004 flag', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByTestId('internal-state')).toBeVisible();
  expect(rep.ratios.some((r) => r.flagged)).toBe(true);
  expect(await problems(page)).toEqual([]);
});

const FIRST = `document.querySelector('[data-testid="internal-value"]')`;
const BREAK: [string, string][] = [
  ['a flag removed', `${FIRST}.textContent = ${FIRST}.textContent.replace('⚠', '')`],
  ['a value removed', `${FIRST}.remove()`],
  ['the finding removed', `document.querySelector('[data-testid="plausibility-finding"]').remove()`],
  ['the flag on thrust', `document.querySelector('[data-testid="readout-raptor.raptor3.thrust_sl"]').append('${FLAG}')`],
];

test('C99 counterexamples: a missing or misplaced flag is caught', async ({ page }) => {
  for (const [what, edit] of BREAK) {
    await page.goto('/');
    await expect(page.getByTestId('internal-state')).toBeVisible();
    await page.evaluate(edit);
    expect((await problems(page)).length, what).toBeGreaterThan(0);
  }
});
