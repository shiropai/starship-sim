// Determinism lint (spec §11.4 rev 188, prerequisite for C42): the Rust core
// must call transcendental functions only through core/src/math.rs (libm), so
// native tests and every browser produce bit-identical results.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const root = fileURLToPath(new URL('../../core/src', import.meta.url));
const banned = /\.(powf|powi|exp|exp2|ln|log|log2|log10|sin|cos|tan|asin|acos|atan|atan2|sinh|cosh|tanh|cbrt|hypot|exp_m1|ln_1p)\(/;

function files(dir: string): string[] {
  return readdirSync(dir).flatMap((f) => {
    const p = join(dir, f);
    return statSync(p).isDirectory() ? files(p) : p.endsWith('.rs') ? [p] : [];
  });
}

it('core/src uses crate::math (libm) for transcendental functions', () => {
  const hits: string[] = [];
  for (const f of files(root)) {
    if (f.endsWith('math.rs')) continue;
    readFileSync(f, 'utf8').split('\n').forEach((line, i) => {
      const code = line.split('//')[0];
      if (banned.test(code)) hits.push(`${f}:${i + 1}: ${line.trim()}`);
    });
  }
  expect(hits).toEqual([]);
});
