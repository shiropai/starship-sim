// C86 — Flagged values on screen (spec §16.1 rule 7). 介面測試（不驗物理）:
// this checks that the main page's always-visible list of unofficial and
// simulated values holds exactly the vehicle.yaml entries of
// data/reports/flagged_values.json; whether a value should be flagged is
// decided by the data audit (C86 vitest), not here.
//
// C129 part 3 (Duet D-19; external audit 2026-12-05 §4.2 item 5): besides the
// paths, each entry's label is now compared with its status in the report
// (自行模擬 / 非正規來源 / 繼承標記 with the values it rests on), and the
// heading count with the number of entries. The same check is run on pages
// where one of those things was made wrong on purpose, and must report it.
//
// Pass: the check finds no difference on the real page, and finds one for
// every counterexample.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';

const report = JSON.parse(readFileSync(fileURLToPath(new URL('../../data/reports/flagged_values.json', import.meta.url)), 'utf8')) as {
  values: { file: string; path: string; status: string; via: string[] }[];
};
const want = report.values.filter((v) => v.file === 'data/vehicle.yaml');

/** The label the page promises for a report status (spec §16.1 rule 7). */
function label(v: { status: string; via: string[] }): string {
  if (v.status.startsWith('simulated')) return '自行模擬';
  if (v.status.startsWith('unofficial')) return '非正規來源';
  return `繼承標記（${v.via.join('、')}）`;
}

type Shown = { heading: string; items: { path: string | null; text: string }[] };

async function readList(page: Page): Promise<Shown> {
  return page.getByTestId('flagged-list').evaluate((el) => ({
    heading: (el.querySelector('h2')?.textContent ?? '').trim(),
    items: Array.from(el.querySelectorAll('[data-testid="flagged-item"]')).map((li) => ({ path: li.getAttribute('data-path'), text: (li.textContent ?? '').trim() })),
  }));
}

/** Every difference between the list and the report; empty when they agree. */
function problems(s: Shown): string[] {
  const out: string[] = [];
  const m = /（(\d+) 筆）/.exec(s.heading);
  if (!s.heading.includes('⚠') || !m || Number(m[1]) !== want.length) out.push(`heading "${s.heading}" does not give ⚠ and the count ${want.length}`);
  const got = s.items.map((i) => i.path ?? '').sort();
  if (JSON.stringify(got) !== JSON.stringify(want.map((v) => v.path).sort())) out.push(`paths ${JSON.stringify(got)} ≠ report`);
  for (const v of want) {
    const item = s.items.find((i) => i.path === v.path);
    if (item && item.text !== `${v.path}：${label(v)}`) out.push(`${v.path}: shows "${item.text}", report status ${v.status} → "${label(v)}"`);
  }
  return out;
}

test('C86 介面測試（不驗物理）: the page lists every flagged vehicle value with its label', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByTestId('flagged-list')).toBeVisible();
  expect(want.length).toBeGreaterThan(0);
  expect(problems(await readList(page))).toEqual([]);
});

// Counterexamples: each edit puts one wrong thing on the page. The relabel
// edit needs a simulated entry, which the report has (checked first).
const LI = '[data-testid="flagged-list"] [data-testid="flagged-item"]';
const sim = want.find((v) => v.status.startsWith('simulated'));
const BREAK: [string, string][] = [
  ['an entry missing', `document.querySelector('${LI}').remove()`],
  ['an extra entry', `(() => { const li = document.querySelector('${LI}').cloneNode(true); li.setAttribute('data-path', 'ship.not_flagged'); document.querySelector('[data-testid="flagged-list"] ul').appendChild(li); })()`],
  ['a simulated value labelled as unofficial', `document.querySelector('${LI}[data-path="${sim?.path ?? ''}"]').textContent = '${sim?.path ?? ''}：非正規來源'`],
  ['a wrong count in the heading', `document.querySelector('[data-testid="flagged-list"] h2').textContent = '⚠ 使用中的非正規／模擬數據（1 筆）'`],
];

test('C86 counterexamples: a missing, extra or mislabelled flagged value is caught', async ({ page }) => {
  expect(sim, 'report has a simulated vehicle value').toBeDefined();
  for (const [what, edit] of BREAK) {
    await page.goto('/');
    await expect(page.getByTestId('flagged-list')).toBeVisible();
    await page.evaluate(edit);
    expect(problems(await readList(page)).length, what).toBeGreaterThan(0);
  }
});
