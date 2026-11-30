// C01 — Build: frontend test harness runs (spec §13.3). Pass: vitest green.
import { expect, it } from 'vitest';
import { SNAP, SNAPSHOT_VERSION } from '../../web/src/sim/protocol';

it('C01 frontend harness runs and snapshot layout matches core v1', () => {
  expect(SNAPSHOT_VERSION).toBe(1);
  expect(SNAP).toEqual({ VERSION: 0, T: 1, STEPS: 2 });
});
