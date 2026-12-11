// C02 — Snapshot channel: simulation time computed in the Worker reaches the
// page (spec §13.3). Pass: end-to-end test reads strictly increasing time,
// paced at 1× within 0.1 s of the page's wall clock (C129 part 2, see below).
import { expect, test } from '@playwright/test';

test('C02 worker sim time reaches the page and increases monotonically', async ({ page }) => {
  await page.goto('/');
  const el = page.getByTestId('sim-time');
  await expect(el).not.toHaveAttribute('data-t', '', { timeout: 15_000 });

  // The production build is served with COOP/COEP, so the SAB path must be used.
  await expect(page.getByTestId('channel-mode')).toHaveText('SharedArrayBuffer');

  // Read the displayed sim time and the page's own clock in one evaluate, so
  // test-runner round trips do not count as wall time.
  const read = () =>
    page.evaluate(() => ({
      sim: Number(document.querySelector('[data-testid="sim-time"]')?.getAttribute('data-t')),
      wall: performance.now() / 1000,
    }));
  const samples: { sim: number; wall: number }[] = [];
  for (let i = 0; i < 6; i++) {
    samples.push(await read());
    await page.waitForTimeout(250);
  }
  expect(pacingProblems(samples)).toEqual([]);

  // Deliberately broken channels (as in C95) must be rejected by the same check.
  const broken: [string, { sim: number; wall: number }[]][] = [
    ['sim time frozen', samples.map((s) => ({ ...s, sim: samples[0].sim }))],
    ['sim running at 2×', samples.map((s) => ({ ...s, sim: samples[0].sim + 2 * (s.wall - samples[0].wall) }))],
    ['sim running at 0.5×', samples.map((s) => ({ ...s, sim: samples[0].sim + 0.5 * (s.wall - samples[0].wall) }))],
    ['one stale snapshot', samples.map((s, i) => (i === 3 ? { ...s, sim: samples[2].sim } : s))],
  ];
  for (const [name, b] of broken) expect(pacingProblems(b).length, name).toBeGreaterThan(0);
});

/**
 * C129 part 2 (external audit 2026-12-05 §4.2 item 5): the old bound accepted
 * 0.5–5 s of sim time for about 1.25 s of wall time, a factor of 10.
 * At 1× the worker pays its owed time on every tick (spec §2.2 item 4: time
 * acceleration only changes how many 1 ms steps run), so the sim time shown
 * lags the wall clock by at most one publish period (PUBLISH_MS = 16 ms, spec
 * §2.2), one display frame (≈ 16.7 ms at 60 Hz) and the lateness of a worker
 * timer tick. The change in sim time between the first and last reading may
 * therefore differ from the change in wall time by at most
 *   2 × (16 ms + 16.7 ms) ≈ 65 ms, plus timer lateness,
 * and the bound is set to 0.1 s. 【推導】 the 35 ms allowed for timer lateness
 * on a shared CI runner is my estimate; this bound was set without running the
 * end-to-end test locally (no browsers in that environment).
 * Every reading must also be strictly later than the one before.
 */
function pacingProblems(s: { sim: number; wall: number }[]): string[] {
  const out: string[] = [];
  for (let i = 1; i < s.length; i++) if (!(s[i].sim > s[i - 1].sim)) out.push(`reading ${i} did not advance`);
  const dSim = s[s.length - 1].sim - s[0].sim;
  const dWall = s[s.length - 1].wall - s[0].wall;
  if (!(Math.abs(dSim - dWall) <= 0.1)) out.push(`sim advanced ${dSim.toFixed(3)} s in ${dWall.toFixed(3)} s of wall time`);
  return out;
}
