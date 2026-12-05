// C82 part 3 — regression gates (review 1 P3-2), TypeScript side of
// tests/support/gates.rs. Registry: data/regression_gates.yaml.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect } from 'vitest';
import { parse } from 'yaml';

const reg = parse(readFileSync(fileURLToPath(new URL('../../data/regression_gates.yaml', import.meta.url)), 'utf8'));

export function gate(name: string, value: number): void {
  const g = reg.gates[name];
  if (!g) throw new Error(`regression gate ${name} missing in data/regression_gates.yaml`);
  console.log(`GATE ${name}: ${value.toExponential(3)} (gate ${g.gate}, spec ${g.spec}, set at ${g.actual})`);
  expect(Math.abs(value), `regression gate ${name} (spec ${g.spec}; was ${g.actual})`).toBeLessThanOrEqual(g.gate);
}
