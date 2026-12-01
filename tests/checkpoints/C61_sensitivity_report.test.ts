// C61 — Design-parameter sensitivity report (spec §15.4).
// Pass: both design parameters named by the spec are swept ±20 % —
// propellant inlet temperature (tools/sensitivity_inlet_temperature.py, NASA CEA
// + Cantera) and the Bond settling threshold (C61_settling_sensitivity.rs);
// every case's needs_source flag equals (|change| > 3 %); and
// docs/sensitivity-report.md lists every case with flagged ones marked 「需來源」.
// Regenerate the report with UPDATE_SENSITIVITY=1 npx vitest run tests/checkpoints/C61_sensitivity_report.test.ts
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const p = (rel: string) => fileURLToPath(new URL(`../../${rel}`, import.meta.url));
interface Case { parameter: string; factor: number; worst_abs_change: number; needs_source: boolean; clamped_to_valid_range?: boolean; temperature_K?: number }
const temp = JSON.parse(readFileSync(p('data/reports/sensitivity_inlet_temperature.json'), 'utf8'));
const bond = JSON.parse(readFileSync(p('data/reports/sensitivity_bond.json'), 'utf8'));
const cases: Case[] = [...temp.cases, ...bond.cases];

function render(): string {
  const lines = [
    '# 設計參數敏感度報告（C61）',
    '',
    '由 `tests/checkpoints/C61_sensitivity_report.test.ts` 產生，請勿手改。精度目標 ±3%；變動超過者標「需來源」。',
    '',
    '| 參數 | 倍率 | 結果最大相對變化 | 判定 | 備註 |',
    '|---|---|---|---|---|',
  ];
  for (const c of cases) {
    const note = c.clamped_to_valid_range ? `−20% 低於流體有效範圍（甲烷三相點），改用 ${c.temperature_K?.toFixed(2)} K` : '';
    lines.push(`| \`${c.parameter}\` | ${c.factor} | ${(100 * c.worst_abs_change).toFixed(2)}% | ${c.needs_source ? '需來源' : '在目標內'} | ${note} |`);
  }
  return lines.join('\n') + '\n';
}

it('C61 sensitivity sweep covers both parameters, flags correctly, report current', () => {
  const params = new Set(cases.map((c) => c.parameter));
  for (const want of ['inlet_temperature_CH4', 'inlet_temperature_O2', 'sim.settling_bond_threshold']) {
    expect(params.has(want), want).toBe(true);
    const fs = cases.filter((c) => c.parameter === want).map((c) => c.factor).sort();
    expect(fs).toEqual([0.8, 1.2]);
  }
  for (const c of cases) expect(c.needs_source, `${c.parameter} ×${c.factor}`).toBe(c.worst_abs_change > 0.03);
  const text = render();
  if (process.env.UPDATE_SENSITIVITY) writeFileSync(p('docs/sensitivity-report.md'), text);
  expect(readFileSync(p('docs/sensitivity-report.md'), 'utf8')).toBe(text);
});
