import { readFileSync } from 'node:fs';
// C01 — Build: frontend test harness runs (spec §13.3). Pass: vitest green.
import { expect, it } from 'vitest';
import { SNAP, SNAPSHOT_VERSION } from '../../web/src/sim/protocol';

it('C01 frontend harness runs and snapshot layout matches core v2', () => {
  // v2 (C83) adds the vehicle configuration code after the step count.
  const lib = readFileSync(new URL('../../core/src/lib.rs', import.meta.url), 'utf8');
  expect(lib).toMatch(/SNAPSHOT_VERSION: u32 = 2;/);
  expect(lib).toMatch(/SNAPSHOT_LEN: usize = 4;/);
  expect(SNAPSHOT_VERSION).toBe(2);
  expect(SNAP).toEqual({ VERSION: 0, T: 1, STEPS: 2, CONFIG: 3 });
});
