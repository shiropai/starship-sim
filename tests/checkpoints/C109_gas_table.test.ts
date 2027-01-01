// C109 (rulings 126 and 141) — the gas of methane and oxygen from 0.1 to 2,500 bar
// with absolute energies, data/combustion/low_pressure_gas.json.
//
// Pass:
//  1. the grid is whole and rising, and the energy rises with the temperature at
//     every node (a program can find one temperature for an energy); liquid water
//     stands only below its critical point and becomes less as it grows warmer;
//  2. the energies are absolute: gaseous methane has -74.6 kJ/mol at 298.15 K and
//     oxygen 0 (NIST-JANAF), within 0.2 kJ/mol; a mixture of 300 K, lit at constant
//     energy and volume, is then hotter than 2,500 K at O/F 3.6 with no heat added;
//     counterexample: energies counted from 0 at 298.15 K for every gas leave it cold;
//  3. the flame temperatures are those of the steady engine's tables within 5 K
//     wherever no water condenses, from 100 to 2,500 bar; where it does, this table is
//     warmer (the steady one leaves the heat of condensation out); below 273.16 K it
//     has no answer. The places are listed;
//  4. the oxygen-rich preburner at 40 to 55 % throttle is within 5 K of CEA, which
//     finds the liquid water itself (another program and another water);
//  5. halfway between nodes the energy is within 30 K 【本專案自訂】 of the
//     equilibrium. The 30 K was chosen AFTER the first table (gas only, to 100 bar)
//     had shown 28 K; for the places with liquid it was kept before they were seen.
//  6. at a fixed temperature the energy of the liquid water changes by less than
//     1 kJ/kg from the lowest to the highest pressure (ruling 142, section 2);
//     counterexample: the enthalpy of saturation used at every pressure.
// NOT covered: an engine; the rate of burning or condensing; soot; real gas (listed in
// the file). R halfway between nodes is only reported: with liquid it is up to 14 % off,
// at 0.1 to 0.2 bar near 310 K, where the vapour pressure doubles within one step.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

type Node = [energy: number, R: number, gamma: number, liquid: number];
const file = fileURLToPath(new URL('../../data/combustion/low_pressure_gas.json', import.meta.url));
const d = JSON.parse(readFileSync(file, 'utf8'));
const { oxygen_mass_fraction: z, p_bar: p, T_K: t } = d.burnt as Record<string, number[]>;
const burnt = d.burnt.values as Node[][][];
const cold = d.unburnt as { T_K: number[]; CH4: number[][]; O2: number[][] };

const rises = (a: number[]) => a.every((x, i) => i === 0 || x > a[i - 1]);
const line = (xs: number[], ys: number[], x: number) => {
  const i = Math.min(Math.max(xs.findIndex((v) => v > x) - 1, 0), xs.length - 2);
  return ys[i] + ((x - xs[i]) / (xs[i + 1] - xs[i])) * (ys[i + 1] - ys[i]);
};
const coldEnergy = (gas: 'CH4' | 'O2', at: number) => line(cold.T_K, cold[gas].map((r) => r[0]), at);

it('C109 the gas table is whole and its energy rises with the temperature', () => {
  expect([z, p, t, cold.T_K].every(rises)).toBe(true);
  expect([z[0], z[z.length - 1], p[0], p[p.length - 1]]).toEqual([0, 1, 0.1, 2500]);
  expect([t[0], t[t.length - 1]]).toEqual([273.16, 4000]);
  expect(burnt.length).toBe(z.length);
  let wet = 0;
  for (const block of burnt) {
    expect(block.length).toBe(p.length);
    for (const row of block) {
      expect(row.length).toBe(t.length);
      expect(rises(row.map((v) => v[0]))).toBe(true);
      expect(row.every((v) => v[1] > 0 && v[2] > 1 && v[2] < 5 / 3 + 1e-9)).toBe(true);
      const liquid = row.map((v) => v[3]);
      expect(liquid.every((x, k) => x >= 0 && x < 1 && (k === 0 || x <= liquid[k - 1]) && (x === 0 || t[k] < 647.1))).toBe(true);
      wet += liquid.filter((x) => x > 0).length;
    }
  }
  expect(wet).toBeGreaterThan(1000);
  expect(wet).toBe(d.burnt.nodes_with_liquid_water);
});

/** Temperature of the burnt gas with this energy at O/F 3.6 near 10 bar. */
const lit = (energy: number) => {
  const oxygen = 3.6 / 4.6;
  const i = z.findIndex((v) => v > oxygen) - 1;
  const f = (oxygen - z[i]) / (z[i + 1] - z[i]);
  const row = t.map((_, k) => [burnt[i][p.indexOf(10)][k], burnt[i + 1][p.indexOf(10)][k]]);
  const k = row.findIndex(([a, b]) => a[0] * (1 - f) + b[0] * f >= energy);
  return k < 0 ? Infinity : t[k];
};

it('C109 the energies are absolute, so lighting a mixture needs no added heat', () => {
  const R = 8.314462618;
  const formation = (gas: 'CH4' | 'O2', molar: number) => (coldEnergy(gas, 298.15) * molar + R * 298.15) / 1000;
  expect(Math.abs(formation('CH4', 0.016043) + 74.6)).toBeLessThan(0.2);
  expect(Math.abs(formation('O2', 0.031998))).toBeLessThan(0.2);
  const mixed = (3.6 * coldEnergy('O2', 300) + coldEnergy('CH4', 300)) / 4.6;
  expect(lit(mixed)).toBeGreaterThan(2500);
  // counterexample: every gas counted from its own 0 at 298.15 K, burnt gas too
  const i = z.findIndex((v) => v > 3.6 / 4.6);
  const burntZero = burnt[i][p.indexOf(10)][t.indexOf(300)][0];
  expect(lit(burntZero + mixed - (3.6 * coldEnergy('O2', 298.15) + coldEnergy('CH4', 298.15)) / 4.6)).toBeLessThan(700);
});

type Row = { table: string; of: number; p_bar: number; steady_K: number; this_K: number | null; liquid: number | null };
const difference = (r: Row) => r.this_K! - r.steady_K;

it('C109 the gas table meets the tables of the steady engine where no water condenses', () => {
  const rows = d.checks.against_the_steady_tables as Row[];
  expect(rows.length).toBe(7 * 17 + 10 * 8 + 12 * 8);
  for (const r of rows.filter((x) => x.liquid === 0)) expect(Math.abs(difference(r)), `${r.table} ${r.of} ${r.p_bar}`).toBeLessThan(5);
  const wet = rows.filter((r) => r.liquid !== null && r.liquid > 0);
  for (const r of wet) expect(difference(r), `${r.table} ${r.of} ${r.p_bar}`).toBeGreaterThan(0);
  const places = (xs: Row[]) => [...new Set(xs.map((r) => `${r.table} ${r.of}`))];
  expect(places(wet)).toEqual(['opb 70', 'opb 80', 'opb 100', 'fpb 0.08', 'fpb 0.1', 'fpb 0.12', 'fpb 0.15']);
  expect(places(rows.filter((r) => r.this_K === null))).toEqual(['opb 130']);
});

type Flame = { of: number; p_bar: number; table_K: number | null; equilibrium_K: number; cea_K: number | null };

it('C109 between its nodes the gas table is near the equilibrium', () => {
  for (const part of ['worst', 'worst_of_the_whole_table'])
    for (const kind of ['gas', 'with_liquid']) {
      const w = d.checks.halfway_between_nodes[part][kind];
      expect(w.places).toBeGreaterThan(1000);
      expect(w.energy_as_temperature_K[0], `${part} ${kind}`).toBeLessThan(30);
    }
  for (const f of d.checks.flame_temperatures as Flame[]) if (f.table_K !== null) expect(Math.abs(f.table_K - f.equilibrium_K), `O/F ${f.of}, ${f.p_bar} bar`).toBeLessThan(10);
});

it('C109 the oxygen-rich preburner at low throttle agrees with CEA, liquid water included', () => {
  const at = (of: number) => (d.checks.flame_temperatures as Flame[]).find((f) => f.of === of)!;
  for (const of of [92.4, 86.4, 80.7, 75.5]) {
    expect(Math.abs(at(of).table_K! - at(of).cea_K!), `O/F ${of}`).toBeLessThan(5);
    expect(Math.abs(at(of).equilibrium_K - at(of).cea_K!), `O/F ${of}`).toBeLessThan(5);
  }
  // counterexample: gas only, as the steady table has it at O/F 100, is 34 K or more too cold
  const gasOnly = (d.checks.against_the_steady_tables as Row[]).filter((r) => r.table === 'opb' && r.of === 100);
  for (const r of gasOnly) expect(difference(r)).toBeGreaterThan(5);
});

/** Energies of stoichiometric burnt gas at one temperature wherever water condenses. There
 *  the gas is CO2 and vapour, so u = constant - w (u_vapour - u_liquid): what is over that
 *  line, per kilogram of liquid, is a change of the liquid's own energy [J/kg]. */
function liquidEnergyChange(temperature: number, edit = (v: Node, _bar: number) => v[0]) {
  const i = z.findIndex((v) => Math.abs(v - 63.996 / (63.996 + 16.043)) < 1e-6);
  const row = p.map((bar, j) => ({ bar, v: burnt[i][j][t.indexOf(temperature)] })).filter(({ v }) => v[3] > 0);
  const at = row.map(({ bar, v }) => [v[3], edit(v, bar)]);
  const slope = (at[1][1] - at[0][1]) / (at[1][0] - at[0][0]);
  return Math.max(...at.map(([w, u]) => Math.abs(u - at[0][1] - slope * (w - at[0][0])) / w));
}

it('C109 pressure does not change the energy of the liquid water', () => {
  // kg/m3 and bar of saturated water (IAPWS), for the counterexample only
  const WATER: [number, number, number][] = [[300, 996.5, 0.0354], [400, 937.5, 2.458], [500, 831.3, 26.39]];
  for (const [temperature, density, saturation] of WATER) {
    expect(liquidEnergyChange(temperature), `${temperature} K`).toBeLessThan(1000);
    const old = (v: Node, bar: number) => v[0] - (v[3] * (bar - saturation) * 1e5) / density;
    expect(liquidEnergyChange(temperature, old), `${temperature} K, old`).toBeGreaterThan(100_000);
  }
});
