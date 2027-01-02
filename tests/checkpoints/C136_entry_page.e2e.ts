// C136 — the guided entry on the real page with the real core (review 2027-01-02-h, section 3).
// C136 itself is not ticked by this.
// Pass, fixed before running:
//  (1) before the entry is loaded every live value is "--", but the label, the explanation
//      and 「襟翼角度沒有計算」 are there already;
//  (2) the page's first seconds are those of the same core run separately in Node: once the
//      clock of the page shows a second, its height is one the core has within that second;
//  (3) the fix is there at first and missing once the clock is past 33 s;
//  (4) during the entry no larger time scale than its own can be chosen, the ascent's display
//      is empty, and no error is reported; after the ascent is loaded the entry's is empty.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test } from '@playwright/test';
import { ENTRY_FIELDS, entryView } from '../../web/src/hud/entry';
import { FIELDS, NO_DATA } from '../../web/src/hud/flight';
import { initSync, Sim } from '../../web/src/wasm/pkg/starship_core.js';

initSync({ module: readFileSync(fileURLToPath(new URL('../../web/src/wasm/pkg/starship_core_bg.wasm', import.meta.url))) });

/** The blackout begins 33 s after the entry interface; at the entry's scale about 20 s later. */
const TO_THE_BLACKOUT_MS = 90_000;
const LOOKS_PER_SECOND = 100;
const STEPS_PER_LOOK = 10;

/** Every height text the core gives while its clock shows this second. */
function heightsAt(clock: string): Set<string> {
  const sim = new Sim();
  sim.load_entry();
  const snap = new Float64Array(Sim.snapshot_len());
  const found = new Set<string>();
  for (let i = 0; i < 60 * LOOKS_PER_SECOND; i++) {
    sim.snapshot_into(snap);
    const view = entryView(snap);
    if (view.clock === clock) found.add(view.values.find((v) => v.id === 'height')!.text);
    else if (found.size > 0) break;
    sim.step(STEPS_PER_LOOK);
  }
  return found;
}

test('C136 the page shows the entry of the core, with its label, and nothing before it', async ({ page }) => {
  test.setTimeout(3 * TO_THE_BLACKOUT_MS);
  await page.goto('/');
  const live = [...ENTRY_FIELDS.map((f) => `entry-${f.id}`), 'entry-clock', 'entry-phase', 'entry-fix'];
  const ascent = [...FIELDS.map((f) => `flight-${f.id}`), 'flight-clock', 'flight-phase'];
  const texts = async (ids: string[]) => new Set(await Promise.all(ids.map((id) => page.getByTestId(id).innerText())));
  const label = page.getByTestId('entry-label');
  await expect(page.getByTestId('load-entry')).toBeEnabled({ timeout: 15_000 });
  await expect(label).toContainText(Sim.entry_label());
  await expect(page.getByTestId('entry-explanation')).toHaveText(Sim.entry_explanation());
  await expect(page.getByTestId('entry-flaps')).toHaveText('襟翼角度沒有計算');
  expect(await texts(live)).toEqual(new Set([NO_DATA]));

  await page.getByTestId('load-entry').click();
  await expect(page.getByTestId('entry-fix')).toHaveText('有定位', { timeout: 15_000 });
  await expect(page.getByTestId('scale-10')).toBeDisabled();
  await expect(page.getByTestId('scale-100')).toBeDisabled();
  await page.getByTestId('scale-2').click();
  expect(await texts(ascent)).toEqual(new Set([NO_DATA]));
  // Both read in one go: the display changes ten times a second.
  const both = () => page.evaluate(() => ['entry-clock', 'entry-height'].map((id) => document.querySelector(`[data-testid="${id}"]`)!.textContent!));
  await expect.poll(async () => (await both())[0], { timeout: TO_THE_BLACKOUT_MS }).toMatch(/T\+00:00:(0[5-9]|[1-9]\d)/);
  const [clock, height] = await both();
  expect(heightsAt(clock)).toContain(height);

  await expect(page.getByTestId('entry-fix')).toHaveText('沒有定位', { timeout: TO_THE_BLACKOUT_MS });
  expect((await both())[0] >= 'T+00:00:33').toBe(true);
  await expect(label).toBeVisible();
  await expect(page.getByTestId('sim-error')).toHaveCount(0);

  await page.getByTestId('load-flight').click();
  await expect(page.getByTestId('flight-clock')).toContainText('T−', { timeout: 15_000 });
  expect(await texts(live)).toEqual(new Set([NO_DATA]));
  await expect(label).toBeVisible();
});
