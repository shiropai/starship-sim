// C109 — data/reference/c109/transient_inputs.yaml (rulings 126 and 140). Pass: every
// value has a page, a unit and an SI value that follows from the printed one within
// 0.02 %, by its kind; the two printed forms of the rotor's inertia agree within 0.1 %;
// no list of numbers against time is in the file; every kind of value says how it may be
// used, resistances are registered only (ruling 141). Counterexamples: a wrong SI value
// and a history are found.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import { parse } from 'yaml';

const file = fileURLToPath(new URL('../../data/reference/c109/transient_inputs.yaml', import.meta.url));
const ref = parse(readFileSync(file, 'utf8'));
type Value = { name: string; kind: string; printed: string; unit: string; si: number; page: number };

const LB = 0.45359237, INCH = 0.0254, G = 9.80665;
const PSI = (LB * G) / INCH ** 2;
const factors: Record<string, [string, number]> = {
  inertia: ['lbf in s^2', LB * G * INCH],
  inertance: ['psi s^2/lbm', PSI / LB],
  capacity: ['lbm/psi', LB / PSI],
  resistance: ['psi s^2/lbm^2', PSI / LB ** 2],
};
const printed = (s: string) => s.split('/').map(Number).reduce((a, b) => a / b);

const wrong = (values: Value[]) =>
  values.filter((v) => {
    const [unit, factor] = factors[v.kind] ?? ['', NaN];
    return !(v.unit === unit && Number.isInteger(v.page) && Math.abs(v.si / (printed(v.printed) * factor) - 1) < 2e-4);
  }).map((v) => `${v.kind} ${v.name}`);

/** Names of the lists that hold rows of numbers. */
const histories = (x: unknown, name = ''): string[] => {
  if (Array.isArray(x)) return x.some((r) => Array.isArray(r) || typeof r === 'number') ? [name] : x.flatMap((r, i) => histories(r, `${name}[${i}]`));
  return x && typeof x === 'object' ? Object.entries(x).flatMap(([k, v]) => histories(v, `${name}.${k}`)) : [];
};

it('C109 inputs found for the transient follow from their printed values', () => {
  const values = ref.ssme_oxidizer_side.values as Value[];
  expect(values.length).toBe(15);
  expect(wrong(values)).toEqual([]);
  expect(wrong([{ ...values[1], si: 153 }])).toHaveLength(1);
  expect((422 * LB * INCH ** 2) / (printed('1/0.916') * factors.inertia[1])).toBeCloseTo(1, 2);
  const how = ref.ssme_oxidizer_side.how_to_use as Record<string, { use: string }>;
  expect(Object.fromEntries(Object.entries(how).map(([k, v]) => [k, v.use]))).toEqual({ inertia: 'time_scale', inertance: 'time_scale', capacity: 'time_scale', resistance: 'register_only' });
  expect([...new Set(values.map((v) => v.kind))].sort()).toEqual(Object.keys(how).sort());
  for (const k of ['similarity', 'not_similar']) expect(ref.ssme_oxidizer_side[k].length).toBeGreaterThan(20);
});

it('C109 the file of inputs holds no history of an engine', () => {
  expect(histories(ref)).toEqual([]);
  expect(histories({ a: { points: [[0.1, 5], [0.2, 6]] } })).toEqual(['.a.points']);
});
