/**
 * Snapshot channel between the physics Worker and the render thread (spec §2.2).
 *
 * Layout of the shared buffer:
 *   Int32[0]   write sequence number (snapshots published so far, modulo 2^32)
 *   Int32[1]   snapshot length in f64 fields
 *   Int32[2]   1 once anything has been published, else 0
 *   then SLOTS ring slots of `len` f64 values, 8-byte aligned.
 *
 * The writer fills slot (seq % SLOTS) and then atomically publishes seq+1.
 * The reader copies the latest slot and re-checks the sequence (seqlock), so it
 * never returns a torn snapshot.
 *
 * C93: the counter is a 32-bit Int32 cell, so after 2^31 publishes it reads
 * negative and after 2^32 it is back to 0 (at 60 Hz that is about 1.1 and
 * 2.3 years of running). All sequence arithmetic is therefore done on the
 * unsigned value (`>>> 0`): 2^32 is a multiple of SLOTS, so the slot index
 * stays continuous across the wrap, and sequence differences are taken modulo
 * 2^32. "Nothing published yet" is its own flag (Int32[2]), not seq === 0.
 */
export const SLOTS = 8;
const HEADER_BYTES = 16; // keeps the f64 area 8-byte aligned

export function channelBytes(len: number): number {
  return HEADER_BYTES + SLOTS * len * 8;
}

export class SnapshotWriter {
  private readonly hdr: Int32Array;
  private readonly data: Float64Array;
  constructor(buf: SharedArrayBuffer | ArrayBuffer, private readonly len: number) {
    this.hdr = new Int32Array(buf, 0, 4);
    this.data = new Float64Array(buf, HEADER_BYTES, SLOTS * len);
    Atomics.store(this.hdr, 1, len);
  }
  /** Returns the slot view to fill for the next publish. */
  nextSlot(): Float64Array {
    const seq = Atomics.load(this.hdr, 0) >>> 0;
    const slot = seq % SLOTS;
    return this.data.subarray(slot * this.len, (slot + 1) * this.len);
  }
  publish(): void {
    Atomics.add(this.hdr, 0, 1);
    Atomics.store(this.hdr, 2, 1);
  }
}

export class SnapshotReader {
  private readonly hdr: Int32Array;
  private readonly data: Float64Array;
  private readonly len: number;
  constructor(buf: SharedArrayBuffer | ArrayBuffer, len: number) {
    this.len = len;
    this.hdr = new Int32Array(buf, 0, 4);
    this.data = new Float64Array(buf, HEADER_BYTES, SLOTS * len);
  }
  /** Sequence number of the latest published snapshot, modulo 2^32 (0 = none yet or wrapped; see published()). */
  sequence(): number {
    return Atomics.load(this.hdr, 0) >>> 0;
  }
  /** True once the writer has published at least one snapshot. */
  published(): boolean {
    return Atomics.load(this.hdr, 2) !== 0;
  }
  /** Copy the latest snapshot into `out`. Returns false if none is available. */
  readLatest(out: Float64Array): boolean {
    for (let attempt = 0; attempt < 8; attempt++) {
      if (!this.published()) return false;
      const s1 = Atomics.load(this.hdr, 0) >>> 0;
      const slot = ((s1 - 1) >>> 0) % SLOTS;
      out.set(this.data.subarray(slot * this.len, (slot + 1) * this.len));
      const s2 = Atomics.load(this.hdr, 0) >>> 0;
      // The slot we copied is only overwritten after SLOTS-1 further publishes.
      if (((s2 - s1) >>> 0) < SLOTS - 1) return true;
    }
    return false;
  }
}
