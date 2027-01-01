// C45 / supervisor rulings 3, 4 and 7 — the engine bench shows the
// full-power-level point.
// 介面測試（不驗物理）: this checks that the "全功率點" section shows, number by
// number, what data/reports/operable_of_range.json holds. The physics behind
// those numbers is checked by tests/checkpoints/C45_raptor_selftest.rs, which
// also fails when the report differs from what the running core computes.
//
// C129 part 5 (Duet D-38; supervisor D-19 review 1): the old version matched
// a few strings and looped over power_limited, which is empty, so it checked
// no O/F list at all. Now every displayed value is read off the page and
// compared with the report (and the reference temperatures 932 K, 800 K and
// 1111.1 K with the report's differences), both O/F lists are compared as
// lists ("無" when empty), the ⚠ 模型調整 label must name an adjustment that
// data/reports/model_adjustments.json lists, and the section must be visible
// without opening anything. The same check is run on pages where one thing
// was made wrong on purpose, and must report it.
//
// Pass: the check finds no difference on the real page, and finds one for
// every counterexample.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';

const read = (p: string) => JSON.parse(readFileSync(fileURLToPath(new URL(`../../data/reports/${p}`, import.meta.url)), 'utf8'));
const rep = read('operable_of_range.json') as {
  design_point: { fuel_rich_design_K: number; fold_K: number; margin_to_fold_K: number; analog_K: number; above_analog_K: number; analog_uncertainty_K: number | null; exceeds_analog_uncertainty: boolean };
  full_power_level: {
    pc_over_rated: number;
    ox_rich_K: number;
    fuel_rich_K: number;
    ox_rich_minus_932K: number;
    ox_rich_minus_800K: number;
    fuel_rich_minus_1111K: number;
  };
  power_limited: { engine_of: number }[];
  high_pressure_branch: { engine_of: number; loop_gain: number }[];
};
const adjustments = (read('model_adjustments.json') as { adjustments: { id: string }[] }).adjustments.map((a) => a.id);

const IDS = ['header', 'design-fold', 'design-finding', 'fpl-ox', 'fpl-fuel', 'fpl-limited', 'fpl-branch', 'model-limits'] as const;
type Shown = Record<(typeof IDS)[number], string>;

async function readSection(page: Page): Promise<Shown> {
  return page.getByTestId('full-power-level').evaluate((el, ids) => {
    const text = (id: string) => (id === 'header' ? el.firstElementChild?.textContent : el.querySelector(`[data-testid="${id}"]`)?.textContent) ?? '';
    return Object.fromEntries(ids.map((id) => [id, text(id).trim()]));
  }, IDS as unknown as string[]) as Promise<Shown>;
}

const sign = (x: number) => `${x >= 0 ? '+' : ''}${x.toFixed(1)}`;
const list = (xs: { engine_of: number }[]) => (xs.length ? xs.map((x) => x.engine_of.toFixed(1)) : ['無']);

/** Every difference between the section and the reports; empty when they agree. */
function problems(s: Shown): string[] {
  const out: string[] = [];
  const need = (id: keyof Shown, part: string) => {
    if (!s[id].includes(part)) out.push(`${id}: "${s[id]}" lacks "${part}"`);
  };
  const f = rep.full_power_level;
  const d = rep.design_point;
  // Header: power level and the adjustment label, which must name a listed adjustment.
  need('header', `${(f.pc_over_rated * 100).toFixed(0)}% 額定燃燒室壓力`);
  const ma = /⚠ 模型調整 (MA-\d+)/.exec(s.header);
  if (!ma) out.push(`header "${s.header}" lacks ⚠ 模型調整 MA-xxx`);
  else if (!adjustments.includes(ma[1])) out.push(`header names ${ma[1]}, not in model_adjustments.json`);
  // Design point and its fold (ruling 7).
  need('design-fold', `富燃設計溫度 ${d.fuel_rich_design_K.toFixed(2)} K`);
  need('design-fold', `折返點 ${d.fold_K.toFixed(2)} K`);
  need('design-fold', `只差 ${d.margin_to_fold_K.toFixed(2)} K`);
  need('design-finding', '⚠ 模型調整');
  // Ruling 8 item 4.3 / ruling 26 E-2: the page says so exactly when C75 does.
  if (s['design-finding'].includes('（超出類比不確定度）') !== d.exceeds_analog_uncertainty) out.push('design-finding: 超出類比不確定度 does not follow the report');
  const uncertainty = d.analog_uncertainty_K === null ? '類比不確定度沒有上界' : `類比不確定度 ${d.analog_uncertainty_K.toFixed(1)} K`;
  need('design-finding', uncertainty);
  need('model-limits', uncertainty);
  need('design-finding', `富燃渦輪需要 ${d.fuel_rich_design_K.toFixed(0)} K`);
  need('design-finding', `比 SSME 類比高 ${d.above_analog_K.toFixed(0)} K`);
  // Full-power-level temperatures with both ox-rich references (ruling 4).
  need('fpl-ox', `富氧渦輪入口 ${f.ox_rich_K.toFixed(1)} K`);
  need('fpl-ox', `已展示的 932 K ${sign(f.ox_rich_minus_932K)} K`);
  need('fpl-ox', `蘇聯 800 K 設計上限 ${sign(f.ox_rich_minus_800K)} K`);
  need('fpl-fuel', `富燃渦輪入口 ${f.fuel_rich_K.toFixed(1)} K`);
  need('fpl-fuel', `1111.1 K 研究準則 ${sign(f.fuel_rich_minus_1111K)} K`);
  // O/F lists compared as lists.
  const lim = /O\/F：(.*)$/.exec(s['fpl-limited']);
  if (!lim || JSON.stringify(lim[1].split('、')) !== JSON.stringify(list(rep.power_limited)))
    out.push(`fpl-limited "${s['fpl-limited']}" ≠ ${list(rep.power_limited).join('、')}`);
  const br = /O\/F：(.*?)（/.exec(s['fpl-branch']);
  if (!br || JSON.stringify(br[1].split('、')) !== JSON.stringify(list(rep.high_pressure_branch)))
    out.push(`fpl-branch "${s['fpl-branch']}" ≠ ${list(rep.high_pressure_branch).join('、')}`);
  // Model limits repeat the two margins at 0.01 K.
  need('model-limits', '模型限制');
  need('model-limits', `只有 ${d.margin_to_fold_K.toFixed(2)} K`);
  need('model-limits', `高 ${d.above_analog_K.toFixed(2)} K`);
  return out;
}

test('C45 介面測試（不驗物理）: the report is self-consistent', () => {
  // The differences shown next to each reference are the report's own; they
  // must be the temperature minus that reference, or the page would show a
  // wrong difference even when it copies the report faithfully.
  const f = rep.full_power_level;
  const d = rep.design_point;
  expect(Math.abs(f.ox_rich_K - 932 - f.ox_rich_minus_932K)).toBeLessThanOrEqual(1e-3);
  expect(Math.abs(f.ox_rich_K - 800 - f.ox_rich_minus_800K)).toBeLessThanOrEqual(1e-3);
  expect(Math.abs(f.fuel_rich_K - 1111.1 - f.fuel_rich_minus_1111K)).toBeLessThanOrEqual(1e-3);
  expect(Math.abs(d.fuel_rich_design_K - d.fold_K - d.margin_to_fold_K)).toBeLessThanOrEqual(0.005);
  expect(Math.abs(d.fuel_rich_design_K - d.analog_K - d.above_analog_K)).toBeLessThanOrEqual(0.005);
  // The page calls every high-pressure-branch point "迴路增益 > 1".
  for (const h of rep.high_pressure_branch) expect(h.loop_gain, `O/F ${h.engine_of}`).toBeGreaterThan(1);
});

test('C45 介面測試（不驗物理）: the full-power-level section shows the report value by value', async ({ page }) => {
  await page.goto('/');
  const box = page.getByTestId('full-power-level');
  await expect(box).toBeVisible();
  expect(problems(await readSection(page))).toEqual([]);
});

// Counterexamples: each edit puts one wrong thing on the page.
const T = (id: string) => `document.querySelector('[data-testid="full-power-level"] [data-testid="${id}"]')`;
const swap = (id: string, from: string, to: string) => `(() => { const e = ${T(id)}; e.textContent = e.textContent.replace(${JSON.stringify(from)}, ${JSON.stringify(to)}); })()`;
const f0 = rep.full_power_level;
const d0 = rep.design_point;
const BREAK: [string, string][] = [
  ['ox-rich temperature off by 0.1 K', swap('fpl-ox', f0.ox_rich_K.toFixed(1), (f0.ox_rich_K + 0.1).toFixed(1))],
  ['wrong difference to 800 K', swap('fpl-ox', sign(f0.ox_rich_minus_800K), sign(f0.ox_rich_minus_800K + 1))],
  ['fuel-rich temperature dropped', swap('fpl-fuel', f0.fuel_rich_K.toFixed(1), '')],
  ['margin to the fold off by 0.01 K', swap('design-fold', `只差 ${d0.margin_to_fold_K.toFixed(2)}`, `只差 ${(d0.margin_to_fold_K + 0.01).toFixed(2)}`)],
  ['an extra power-limited O/F', `${T('fpl-limited')}.textContent = '全推力下功率不足的 O/F：3.6'`],
  ['a high-pressure-branch O/F missing', swap('fpl-branch', `${list(rep.high_pressure_branch)[0]}、`, '')],
  ['the adjustment label removed', `(() => { const h = document.querySelector('[data-testid="full-power-level"]').firstElementChild; h.textContent = h.textContent.replace('⚠ 模型調整', ''); })()`],
  ['an adjustment id not in the report', `(() => { const h = document.querySelector('[data-testid="full-power-level"]').firstElementChild; h.textContent = h.textContent.replace(/MA-\\d+/, 'MA-999'); })()`],
  ['power level 110 % instead of the report', `(() => { const h = document.querySelector('[data-testid="full-power-level"]').firstElementChild; h.textContent = h.textContent.replace(/\\d+% 額定/, '110% 額定'); })()`],
  ['the wrong claim about the analog uncertainty', swap('design-finding', '⚠ 模型調整', d0.exceeds_analog_uncertainty ? '⚠ 模型調整 ' : '⚠ 模型調整（超出類比不確定度）')],
  ['model limits removed', `${T('model-limits')}.remove()`],
];

test('C45 counterexamples: a wrong or missing value in the section is caught', async ({ page }) => {
  expect(f0.pc_over_rated).not.toBe(1.1);
  for (const [what, edit] of BREAK) {
    await page.goto('/');
    await expect(page.getByTestId('full-power-level')).toBeVisible();
    await page.evaluate(edit);
    expect(problems(await readSection(page)).length, what).toBeGreaterThan(0);
  }
});

// Ruling 141, section 3: the page says below which throttle water condenses.
test('C45 介面測試（不驗物理）: the engine bench says where water condenses and the model leaves it out', async ({ page }) => {
  const w = (read('c45_water_comparison.json') as { water_condenses: { preburner_up_to_throttle_percent: number; turbine_outlet_up_to_throttle_percent: number } }).water_condenses;
  await page.goto('/');
  const line = page.getByTestId('water-condenses');
  await expect(line).toBeVisible();
  await expect(line).toContainText(`節流 ${w.preburner_up_to_throttle_percent}% 以下的富氧預燃室、${w.turbine_outlet_up_to_throttle_percent}% 以下的氧渦輪出口`);
  await expect(line).toContainText('水會凝結，只算氣體，超出模型有效範圍');
});
