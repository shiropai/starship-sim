// C58 — Engine panel shows each value with its status and assumptions
// (spec §15.4). 介面測試（不驗物理）: this checks that the page shows what
// data/vehicle.yaml holds; whether the values are right is the job of the
// physics checkpoints (C25 and C47 regenerate the calibrated Pc).
//
// C129 part 3 (Duet D-19; external audit 2026-12-05 §4.2 item 5): the old test
// compared one readout with hard-coded text. Now every readout on the engine
// panel is compared, entry by entry, with vehicle.yaml: the number (converted
// from the stored SI unit to the unit on screen), the status label, the
// analog source, the ⚠ flag for values resting on flagged data, and the
// assumption list in order. An unverified value must show "--". The same
// check is then run on pages where one of those things was made wrong on
// purpose, and must report it.
//
// Pass: the check finds no difference on the real page, and finds one for
// every counterexample.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { parse } from 'yaml';

const doc = parse(readFileSync(fileURLToPath(new URL('../../data/vehicle.yaml', import.meta.url)), 'utf8'));
const flagged = JSON.parse(readFileSync(fileURLToPath(new URL('../../data/reports/flagged_values.json', import.meta.url)), 'utf8')) as {
  values: { file: string; path: string; status: string }[];
};
const flaggedPaths = new Set(flagged.values.filter((v) => v.file === 'data/vehicle.yaml').map((v) => v.path));

type Param = { value: number | null; unit: string; status: string; reference_system?: string; assumptions?: { text: string }[] };

function lookup(path: string): Param | undefined {
  let o: unknown = doc;
  for (const k of path.split('.')) o = o !== null && typeof o === 'object' ? (o as Record<string, unknown>)[k] : undefined;
  return o as Param | undefined;
}

// Status labels the page promises for each status in vehicle.yaml (spec §15.4,
// §16.1 rule 7). This is the interface contract, written out here so that a
// wrong label on screen is caught.
const STATUS_LABEL: Record<string, string> = {
  sourced: '公開來源',
  design: '設計參數',
  unverified: '未公開',
  calibrated: '校準值（模型推導，非實測）',
  derived: '物理推導值',
  analog: '類比值',
  unofficial: '⚠ 非正規來源',
  simulated: '⚠ 自行模擬',
};

// Stored SI unit → unit on screen → factor (exact SI prefixes; s and kg as is).
const TO_SCREEN: Record<string, Record<string, number>> = {
  Pa: { bar: 1e-5, Pa: 1 },
  N: { kN: 1e-3, N: 1 },
  s: { s: 1 },
  kg: { kg: 1 },
};

type Shown = { path: string; value: string; unit: string; status: string; flag: boolean; assumptions: string[] | null; region: string | null };

async function readPanel(page: Page): Promise<Shown[]> {
  return page
    .getByTestId('engine-panel')
    .locator('[data-testid^="readout-"]')
    .evaluateAll((els) =>
      els.map((el) => {
        const strong = el.querySelector('[data-testid="value"]');
        let unit = '';
        for (let n = strong?.nextSibling ?? null; n; n = n.nextSibling) unit += n.textContent ?? '';
        const list = el.querySelector('[data-testid="assumptions"]');
        return {
          path: (el.getAttribute('data-testid') ?? '').slice('readout-'.length),
          value: (strong?.textContent ?? '').trim(),
          unit: unit.trim(),
          status: (el.querySelector('[data-testid="status"]')?.textContent ?? '').trim(),
          flag: el.querySelector('[data-testid="flag"]') !== null,
          assumptions: list ? Array.from(list.querySelectorAll('li')).map((li) => (li.textContent ?? '').trim()) : null,
          region: el.getAttribute('aria-label'),
        };
      }),
    );
}

/** Every difference between the panel and vehicle.yaml; empty when they agree. */
function problems(shown: Shown[]): string[] {
  const out: string[] = [];
  if (shown.length === 0) out.push('no readouts on the engine panel');
  for (const s of shown) {
    const p = lookup(s.path);
    if (!p || typeof p !== 'object' || !('value' in p)) {
      out.push(`${s.path}: not a parameter in vehicle.yaml`);
      continue;
    }
    if (!s.region) out.push(`${s.path}: readout is not a labelled region`);
    if (p.value === null) {
      if (s.value !== '--') out.push(`${s.path}: unverified value shows "${s.value}", not "--"`);
    } else {
      const k = TO_SCREEN[p.unit]?.[s.unit];
      if (k === undefined) out.push(`${s.path}: no conversion from ${p.unit} to "${s.unit}"`);
      else if (!/^-?\d+(\.\d+)?$/.test(s.value)) out.push(`${s.path}: shows "${s.value}", not a number`);
      else {
        // Half a unit in the last shown digit: the display rounds, nothing more.
        const decimals = (s.value.split('.')[1] ?? '').length;
        const err = Math.abs(Number(s.value) - p.value * k);
        if (err > 0.5 * 10 ** -decimals * (1 + 1e-9)) out.push(`${s.path}: shows ${s.value} ${s.unit}, vehicle.yaml gives ${p.value * k}`);
      }
    }
    const label = STATUS_LABEL[p.status];
    const want = label === undefined ? undefined : label + (p.status === 'analog' && p.reference_system ? `（來源：${p.reference_system}）` : '');
    if (s.status !== want) out.push(`${s.path}: status "${s.status}", vehicle.yaml status ${p.status} → "${want}"`);
    const wantFlag = flaggedPaths.has(s.path) && p.status !== 'unofficial' && p.status !== 'simulated';
    if (s.flag !== wantFlag) out.push(`${s.path}: ⚠ flag ${s.flag ? 'shown' : 'missing'}`);
    const wantA = p.assumptions && p.assumptions.length > 0 ? p.assumptions.map((a) => a.text) : null;
    if (JSON.stringify(s.assumptions) !== JSON.stringify(wantA)) out.push(`${s.path}: assumptions ${JSON.stringify(s.assumptions)} ≠ vehicle.yaml ${JSON.stringify(wantA)}`);
  }
  return out;
}

test('C58 介面測試（不驗物理）: every engine readout matches vehicle.yaml with its status and assumptions', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByTestId('engine-panel')).toBeVisible();
  const shown = await readPanel(page);
  expect(problems(shown)).toEqual([]);
  // The panel must include the calibrated Pc with its assumptions and an unverified value.
  expect(shown.map((s) => s.path)).toEqual(expect.arrayContaining(['raptor.raptor3.l1.chamber_pressure_100', 'raptor.raptor3.isp_sl']));
  expect(shown.find((s) => s.path === 'raptor.raptor3.l1.chamber_pressure_100')?.assumptions?.length ?? 0).toBeGreaterThan(0);
});

// Counterexamples: each edit puts one wrong thing on the page; the check must
// report it. The page is loaded fresh before each edit.
const PC = '[data-testid="readout-raptor.raptor3.l1.chamber_pressure_100"]';
const BREAK: [string, string][] = [
  ['wrong Pc value', `document.querySelector('${PC} [data-testid="value"]').textContent = '356.0'`],
  ['Pc not converted to bar', `document.querySelector('${PC} [data-testid="value"]').textContent = '35695182.8'`],
  ['number instead of "--" for an unverified value', `document.querySelector('[data-testid="readout-raptor.raptor3.isp_sl"] [data-testid="value"]').textContent = '327.0'`],
  ['calibrated value labelled as sourced', `document.querySelector('${PC} [data-testid="status"]').textContent = '公開來源'`],
  ['one assumption missing', `document.querySelector('${PC} [data-testid="assumptions"] li').remove()`],
  ['assumptions out of order', `(() => { const ul = document.querySelector('${PC} [data-testid="assumptions"]'); ul.appendChild(ul.firstElementChild); })()`],
];

test('C58 counterexamples: a wrong value, label or assumption on the page is caught', async ({ page }) => {
  for (const [what, edit] of BREAK) {
    await page.goto('/');
    await expect(page.getByTestId('engine-panel')).toBeVisible();
    await page.evaluate(edit);
    expect(problems(await readPanel(page)).length, what).toBeGreaterThan(0);
  }
});
