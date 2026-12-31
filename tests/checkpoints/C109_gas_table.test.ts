// C109 (ruling 126, section 2, points 5 and 7) — the gas of methane and oxygen from
// 0.1 to 100 bar with absolute energies, data/combustion/low_pressure_gas.json.
//
// Pass:
//  1. the grid is whole and rising, and the energy rises with the temperature at
//     every node (a program can find one temperature for an energy);
//  2. the energies are absolute: gaseous methane has -74.6 kJ/mol at 298.15 K and
//     oxygen 0 (NIST-JANAF), within 0.2 kJ/mol; a mixture of 300 K, lit at constant
//     energy and volume, is then hotter than 2,500 K at O/F 3.6 with no heat added;
//     counterexample: energies counted from 0 at 298.15 K for every gas leave it cold;
//  3. at 100 bar the flame temperatures are those of the steady engine's tables within
//     5 K wherever this table reaches; where it does not is listed, not filled;
//  4. halfway between nodes the table is within 30 K 【本專案自訂】 of the equilibrium.
// NOT covered: an engine; the rate of burning; soot; real gas (listed in the file).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

type Node = [number, number, number] | null;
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
  expect([z[0], z[z.length - 1], p[0], p[p.length - 1]]).toEqual([0, 1, 0.1, 100]);
  expect(burnt.length).toBe(z.length);
  let wet = 0;
  for (const block of burnt) {
    expect(block.length).toBe(p.length);
    for (const row of block) {
      expect(row.length).toBe(t.length);
      const dry = row.filter((v): v is [number, number, number] => v !== null);
      wet += row.length - dry.length;
      // water condenses only at the cold end
      expect(row.slice(row.length - dry.length).every((v) => v !== null)).toBe(true);
      expect(rises(dry.map((v) => v[0]))).toBe(true);
      expect(dry.every((v) => v[1] > 0 && v[2] > 1 && v[2] < 5 / 3 + 1e-9)).toBe(true);
    }
  }
  expect(wet).toBe(d.burnt.nodes_where_water_condenses);
});

/** Temperature of the burnt gas with this energy at O/F 3.6 near 10 bar. */
const lit = (energy: number) => {
  const oxygen = 3.6 / 4.6;
  const i = z.findIndex((v) => v > oxygen) - 1;
  const f = (oxygen - z[i]) / (z[i + 1] - z[i]);
  const row = t.map((_, k) => [burnt[i][p.indexOf(10)][k], burnt[i + 1][p.indexOf(10)][k]]);
  const k = row.findIndex(([a, b]) => a !== null && b !== null && a[0] * (1 - f) + b[0] * f >= energy);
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
  const burntZero = burnt[i][p.indexOf(10)].find((v) => v !== null)![0];
  expect(lit(burntZero + mixed - (3.6 * coldEnergy('O2', 298.15) + coldEnergy('CH4', 298.15)) / 4.6)).toBeLessThan(700);
});

it('C109 the gas table meets the tables of the steady engine at 100 bar', () => {
  const rows = d.checks.at_100_bar_against_the_steady_tables as { table: string; of: number; this_K: number | null; difference_K: number | null }[];
  expect(rows.length).toBe(7 + 10 + 12);
  const out = rows.filter((r) => r.difference_K === null).map((r) => `${r.table} ${r.of}`);
  expect(out).toEqual(['opb 80', 'opb 100', 'opb 130', 'fpb 0.08', 'fpb 0.1', 'fpb 0.12']);
  for (const r of rows) if (r.difference_K !== null) expect(Math.abs(r.difference_K), `${r.table} ${r.of}`).toBeLessThan(5);
});

it('C109 between its nodes the gas table is near the equilibrium', () => {
  const { worst, worst_of_the_whole_table: whole } = d.checks.halfway_between_nodes;
  expect(worst.energy_as_temperature_K[0]).toBeLessThan(30);
  expect(whole.energy_as_temperature_K[0]).toBeLessThan(30);
  for (const f of d.checks.flame_temperatures) expect(Math.abs(f.table_K - f.equilibrium_K), `O/F ${f.of}, ${f.p_bar} bar`).toBeLessThan(10);
});
