import { readFileSync } from 'node:fs';
// C01 — Build: frontend test harness runs (spec §13.3). Pass: vitest green.
import { expect, it } from 'vitest';
import { SNAP, SNAPSHOT_VERSION } from '../../web/src/sim/protocol';

it('C01 frontend harness runs and snapshot layout matches core v3', () => {
  // v2 (C83) adds the vehicle configuration code after the step count, v3 (C112) the booster flight,
  // v5 (C136) the guided entry.
  const lib = readFileSync(new URL('../../core/src/lib.rs', import.meta.url), 'utf8');
  expect(lib).toMatch(/SNAPSHOT_VERSION: u32 = 5;/);
  expect(lib).toMatch(/SNAPSHOT_LEN: usize = 28;/);
  expect(SNAPSHOT_VERSION).toBe(5);
  expect(SNAP).toMatchObject({ VERSION: 0, T: 1, STEPS: 2, CONFIG: 3 });
  expect(Object.values(SNAP)).toEqual(Array.from({ length: 28 }, (_, i) => i));
});
