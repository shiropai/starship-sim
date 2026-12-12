// C82 / spec §16.1 rule 9 — the page shows every model adjustment.
// 介面測試（不驗物理）: this checks the always-visible "⚠ 模型調整" section
// against data/reports/model_adjustments.json; whether an adjustment is
// justified is checked by the checkpoint that triggered it.
//
// C129 part 3 (Duet D-19; external audit 2026-12-05 §4.2 item 5): besides the
// ids, each entry's text is now compared with the report (trigger checkpoint
// and change), the heading count with the number of entries, and the section
// must be visible without opening anything. The same check is run on pages
// where one of those things was made wrong on purpose, and must report it.
//
// Pass: the check finds no difference on the real page, and finds one for
// every counterexample.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';

const rep = JSON.parse(readFileSync(fileURLToPath(new URL('../../data/reports/model_adjustments.json', import.meta.url)), 'utf8')) as {
  adjustments: { id: string; change: string; trigger_checkpoint: string }[];
};

type Shown = { heading: string; items: { id: string | null; text: string }[] };

async function readSection(page: Page): Promise<Shown> {
  return page.getByTestId('model-adjustments').evaluate((el) => ({
    heading: (el.querySelector('h2')?.textContent ?? '').trim(),
    items: Array.from(el.querySelectorAll('[data-testid="model-adjustment"]')).map((li) => ({ id: li.getAttribute('data-id'), text: (li.textContent ?? '').trim() })),
  }));
}

/** Every difference between the section and the report; empty when they agree. */
function problems(s: Shown): string[] {
  const out: string[] = [];
  const n = rep.adjustments.length;
  if (!s.heading.includes('⚠ 模型調整')) out.push(`heading "${s.heading}" lacks ⚠ 模型調整`);
  const m = /（(\d+) 項）/.exec(s.heading);
  if (!m || Number(m[1]) !== n) out.push(`heading "${s.heading}" does not give the count ${n}`);
  const ids = s.items.map((i) => i.id ?? '');
  if (JSON.stringify([...ids].sort()) !== JSON.stringify(rep.adjustments.map((a) => a.id).sort())) out.push(`ids ${JSON.stringify(ids)} ≠ report`);
  for (const a of rep.adjustments) {
    const item = s.items.find((i) => i.id === a.id);
    if (!item) continue;
    for (const part of [a.id, a.trigger_checkpoint, a.change]) if (!item.text.includes(part)) out.push(`${a.id}: text lacks "${part}"`);
  }
  return out;
}

test('C82 介面測試（不驗物理）: the page lists every model adjustment as in the report', async ({ page }) => {
  await page.goto('/');
  const box = page.getByTestId('model-adjustments');
  await expect(box).toBeVisible();
  expect(rep.adjustments.length).toBeGreaterThan(0);
  expect(problems(await readSection(page))).toEqual([]);
});

// Counterexamples: each edit puts one wrong thing on the page.
const LI = '[data-testid="model-adjustments"] [data-testid="model-adjustment"]';
const BREAK: [string, string][] = [
  ['an adjustment missing', `document.querySelector('${LI}').remove()`],
  ['an adjustment with a wrong id', `document.querySelector('${LI}').setAttribute('data-id', 'MA-999')`],
  ['the change text dropped', `(() => { const li = document.querySelector('${LI}'); li.textContent = li.getAttribute('data-id'); })()`],
  ['a wrong count in the heading', `document.querySelector('[data-testid="model-adjustments"] h2').textContent = '⚠ 模型調整（99 項）'`],
];

test('C82 counterexamples: a missing or wrong adjustment on the page is caught', async ({ page }) => {
  for (const [what, edit] of BREAK) {
    await page.goto('/');
    await expect(page.getByTestId('model-adjustments')).toBeVisible();
    await page.evaluate(edit);
    expect(problems(await readSection(page)).length, what).toBeGreaterThan(0);
  }
});
