// C136 — the guided entry of the simulator in three browsers (review 2027-01-02-h, section 3).
// C136 itself is not ticked by this.
// Pass, fixed before running:
//  (1) every point of the entry is the same bit for bit in Chromium, Firefox and WebKit as
//      in native code (the hash of data/reference/entry_hash.txt, as C42 does it);
//  (2) each browser works out the whole entry, and the 60 s that take longest, faster than the
//      time scale the page allows for it: if not, the scale has to come down, never the
//      guidance.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { chromium, expect, firefox, test, webkit } from '@playwright/test';
import type { EntryTiming } from '../../web/src/bench/entry.worker';
import { MAX_ENTRY_TIME_SCALE } from '../../web/src/sim/protocol';

const golden = readFileSync(fileURLToPath(new URL('../../data/reference/entry_hash.txt', import.meta.url)), 'utf8').trim().split(' ')[1];
/** One entry in the slowest browser. */
const ENTRY_MS = 300_000;

// One browser after the other: they would slow each other down.
test.describe.configure({ mode: 'serial' });

for (const [name, type] of [['chromium', chromium], ['firefox', firefox], ['webkit', webkit]] as const) {
  test(`C136 the entry is the same in ${name} and fast enough`, async () => {
    test.setTimeout(ENTRY_MS);
    const browser = await type.launch();
    const page = await browser.newPage();
    await page.goto('http://localhost:4173/bench.html?entry');
    const shown = page.getByTestId('entry-timing');
    await expect(shown).not.toHaveText('--', { timeout: ENTRY_MS });
    const timing = JSON.parse((await shown.textContent())!) as EntryTiming;
    console.log(`C136 ${name}: ${JSON.stringify(timing)}`);
    await browser.close();
    expect(timing.hash).toBe(golden);
    expect(Math.min(timing.factor, timing.slowestMinuteFactor)).toBeGreaterThanOrEqual(MAX_ENTRY_TIME_SCALE);
  });
}
