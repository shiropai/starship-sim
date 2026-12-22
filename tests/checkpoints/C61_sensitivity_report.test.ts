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
import { parse } from 'yaml';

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
    const note = c.clamped_to_valid_range ? `−20% 低於三相點（${c.parameter.endsWith('CH4') ? '甲烷' : '氧'}），改用 ${c.temperature_K?.toFixed(2)} K` : '';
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

// C129 part 2 (external audit 2026-12-05 §4.2 item 2): the check above only
// re-applies the generator's own rule, so it cannot fail on bad physics.
// These checks compare each case with a reference that does not come from the
// generators, and a deliberately broken copy of each case must be rejected.
//  * Bond threshold, linear ramp a = k t: Settled when Bo = Δρ k t L²/σ exceeds
//    Bo*(1 + band), so the settle time is proportional to the threshold and the
//    relative change must be (factor − 1) up to the 1 ms time grid:
//    |Δ − (f − 1)| ≤ dt / t0 · (1 + f), with t0 the nominal settle time.
//  * Inlet temperature: c* = p_c A_t / ṁ (definition of characteristic
//    velocity; Sutton & Biblarz, Rocket Propulsion Elements, characteristic
//    velocity section, page not checked here), so at the same chamber pressure
//    and throat area ṁ/A_t changes as 1/c*: Δṁ = −Δc*/(1 + Δc*) to round-off
//    (≤ 1e−6 absolute, which allows 6 printed digits of the CEA output).
//    Adding enthalpy raises c*: sign(Δc*) = sign(Δh).
//  * For every case worst_abs_change is the largest |relative change| listed.
// Tolerances fixed before running.
type Rel = Record<string, number>;
interface FullCase extends Case { relative_change: Rel; delta_h_J_per_kg_propellant?: number }
const DT = 1e-3;

function problems(c: FullCase, t0: number): string[] {
  const out: string[] = [];
  const rel = Object.values(c.relative_change);
  const worst = Math.max(...rel.map(Math.abs));
  if (Math.abs(worst - c.worst_abs_change) > 1e-15) out.push('worst_abs_change is not the largest change');
  if (c.parameter === 'sim.settling_bond_threshold') {
    const d = c.relative_change.settle_time;
    if (!(Math.abs(d - (c.factor - 1)) <= (DT / t0) * (1 + c.factor))) out.push(`settle time change ${d} is not ${c.factor - 1} within the grid`);
  } else {
    const { c_star: cs, mdot_per_At: md } = c.relative_change;
    if (!(Math.abs(md + cs / (1 + cs)) <= 1e-6)) out.push(`mass flow ${md} does not follow 1/c* (${cs})`);
    if (Math.sign(cs) !== Math.sign(c.delta_h_J_per_kg_propellant ?? NaN)) out.push('c* change has the wrong sign for the enthalpy change');
  }
  return out;
}

it('C61 cases agree with independent references; broken cases are rejected', () => {
  const t0 = bond.nominal.settle_time_s as number;
  const all = cases as FullCase[];
  expect(all.length).toBe(6);
  for (const c of all) expect(problems(c, t0), `${c.parameter} ×${c.factor}`).toEqual([]);

  const broken: [string, FullCase][] = [];
  for (const c of all) {
    const copy = (f: (r: Rel) => void, extra: Partial<FullCase> = {}): FullCase => {
      const r = { ...c.relative_change };
      f(r);
      return { ...c, ...extra, relative_change: r };
    };
    if (c.parameter === 'sim.settling_bond_threshold') {
      // settle time growing with the square of the threshold instead of linearly
      broken.push([`${c.parameter} ×${c.factor} quadratic`, copy((r) => (r.settle_time = c.factor ** 2 - 1), { worst_abs_change: Math.abs(c.factor ** 2 - 1) })]);
    } else {
      // mass flow not following 1/c* (doubled change)
      broken.push([`${c.parameter} ×${c.factor} mdot`, copy((r) => (r.mdot_per_At = 2 * r.mdot_per_At))]);
      // c* moving against the enthalpy change
      broken.push([`${c.parameter} ×${c.factor} sign`, copy((r) => { r.c_star = -r.c_star; r.mdot_per_At = -r.c_star / (1 + r.c_star); })]);
    }
  }
  for (const [name, b] of broken) expect(problems(b, t0).length, name).toBeGreaterThan(0);
});

// Review 2026-12-23-c §4: the generator once had its inputs typed in, so the
// sweep was not about the design values any more. Pass: every nominal input in
// the report equals the vehicle.yaml value it names; changing any one of them
// is caught.
const INPUTS: Record<string, string> = {
  T_CH4_K: 'raptor.family.propellant_inlet_temperature_fuel',
  T_O2_K: 'raptor.family.propellant_inlet_temperature_ox',
  chamber_pressure_Pa: 'raptor.raptor3.l1.chamber_pressure_100',
  mixture_ratio: 'raptor.family.mixture_ratio',
  area_ratio: 'raptor.raptor3.l1.nozzle_area_ratio',
};

function staleInputs(nominal: Record<string, number>, vehicle: unknown): string[] {
  const value = (path: string) => (path.split('.').reduce((n, k) => (n as Record<string, unknown>)[k], vehicle) as { value: number }).value;
  return Object.entries(INPUTS).filter(([k, path]) => nominal[k] !== value(path)).map(([k]) => k);
}

it('C61 the temperature sweep starts from the current vehicle.yaml values', () => {
  const vehicle = parse(readFileSync(p('data/vehicle.yaml'), 'utf8'));
  expect(temp.inputs_from).toEqual(INPUTS);
  expect(staleInputs(temp.nominal, vehicle)).toEqual([]);
  for (const k of Object.keys(INPUTS)) expect(staleInputs({ ...temp.nominal, [k]: temp.nominal[k] * 1.001 }, vehicle), k).toEqual([k]);
});
