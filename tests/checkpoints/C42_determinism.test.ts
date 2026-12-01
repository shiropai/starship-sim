// C42 — Determinism across native and WASM (spec §13.3, §11.4).
// Pass: the WASM build (what every browser runs) reproduces the native golden
// hash of the determinism scenario bit for bit, and two WASM runs agree.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';
import init, { determinism_hash } from '../../web/src/wasm/pkg/starship_core.js';

it('C42 WASM reproduces the native golden hash', async () => {
  const wasm = readFileSync(fileURLToPath(new URL('../../web/src/wasm/pkg/starship_core_bg.wasm', import.meta.url)));
  await init({ module_or_path: wasm });
  const [seed, steps, golden] = readFileSync(fileURLToPath(new URL('../../data/reference/determinism_hash.txt', import.meta.url)), 'utf8').trim().split(' ');
  const h1 = determinism_hash(BigInt(seed), Number(steps));
  const h2 = determinism_hash(BigInt(seed), Number(steps));
  const hex = h1.toString(16).padStart(16, '0');
  console.log(`C42: WASM hash ${hex}, native golden ${golden}`);
  expect(h1).toBe(h2);
  expect(hex).toBe(golden);
}, 60_000);
