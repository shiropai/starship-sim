import { describe, expect, it } from 'vitest';
import { SLOTS, SnapshotReader, SnapshotWriter, channelBytes } from './channel';

describe('snapshot channel', () => {
  it('returns nothing before the first publish', () => {
    const buf = new SharedArrayBuffer(channelBytes(3));
    const r = new SnapshotReader(buf, 3);
    expect(r.readLatest(new Float64Array(3))).toBe(false);
  });

  it('always reads the most recently published snapshot across ring wrap', () => {
    const buf = new SharedArrayBuffer(channelBytes(3));
    const w = new SnapshotWriter(buf, 3);
    const r = new SnapshotReader(buf, 3);
    const out = new Float64Array(3);
    for (let i = 1; i <= SLOTS * 3 + 1; i++) {
      w.nextSlot().set([1, i * 0.001, i]);
      w.publish();
      expect(r.readLatest(out)).toBe(true);
      expect(out[2]).toBe(i);
    }
  });
});
