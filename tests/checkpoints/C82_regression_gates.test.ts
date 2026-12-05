// C82 part 3 — regression gates (review 1 P3-2, spec §16.3 C82).
// Pass: every gate in data/regression_gates.yaml is tighter than its spec
// threshold, is between 5 and 20 times the value measured when it was set
// (about ten times, rounded up to one significant figure), names an existing
// checkpoint test whose file starts with the gate's checkpoint id, and that
// file calls the gate by name exactly as many times as listed (once), so no
// gate is left unused and none is checked against a different file.
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const reg = parse(readFileSync(root('data/regression_gates.yaml'), 'utf8')).gates as Record<string, { test: string; spec: number; actual: number; gate: number }>;

describe('C82 regression gates', () => {
  it('registry is not empty', () => {
    expect(Object.keys(reg).length).toBeGreaterThanOrEqual(30);
  });
  for (const [name, g] of Object.entries(reg)) {
    it(name, () => {
      expect(g.gate).toBeLessThan(g.spec);
      expect(g.gate / g.actual).toBeGreaterThanOrEqual(5);
      expect(g.gate / g.actual).toBeLessThanOrEqual(20);
      const id = name.split('.')[0];
      expect(g.test.startsWith(`${id}_`)).toBe(true);
      const path = root(`tests/checkpoints/${g.test}`);
      expect(existsSync(path)).toBe(true);
      const calls = readFileSync(path, 'utf8').split(`gate('${name}'`).length - 1 + readFileSync(path, 'utf8').split(`gate("${name}"`).length - 1;
      expect(calls).toBe(1);
    });
  }
});
