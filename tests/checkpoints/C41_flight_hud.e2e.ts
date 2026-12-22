// C41 — Flight display on the real page with the real core (spec §13.3 C41).
// Pass:
//  (1) before a flight is loaded every live value is "--";
//  (2) flown to the Ship's engine cutoff at 10×, the page shows what the same core, run
//      separately in Node with the same Ship dry mass, gives for its last
//      state: text by text, exactly. The other end of the dry mass gives a
//      different end state, so the comparison can tell them apart;
//  (3) after another dry mass is selected the page still names the one flown,
//      and says that the selection waits for a restart;
//  (4) the display in that fixed end state looks like the stored picture
//      (Chromium; at most 1 % of the pixels may differ, set before the first
//      comparison). A display with a part missing fails the same comparison;
//      single digits are the business of (2).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { FIELDS, NO_DATA, flightView } from '../../web/src/hud/flight';
import { initSync, Sim } from '../../web/src/wasm/pkg/starship_core.js';

initSync({ module: readFileSync(fileURLToPath(new URL('../../web/src/wasm/pkg/starship_core_bg.wasm', import.meta.url))) });

const STEPS_PER_CALL = 1000;
const MAX_CALLS = 800;
/** The flight lasts about 50 s at 10×; a slow machine gets more. */
const FLIGHT_MS = 150_000;
const PIXELS = { maxDiffPixelRatio: 0.01 };

type Shown = Record<string, string>;

/** The end state of the flight from the core itself. */
function flown(mass: number, boundOnly = false): Shown {
  const sim = new Sim();
  sim.load_ascent(mass, true);
  const snap = new Float64Array(Sim.snapshot_len());
  for (let i = 0; i < MAX_CALLS && !flightView(snap, boundOnly).ended; i++) {
    sim.step(STEPS_PER_CALL);
    sim.snapshot_into(snap);
  }
  const v = flightView(snap, boundOnly);
  expect(v.ended).toBe(true);
  return { phase: v.phase, clock: v.clock, ...Object.fromEntries(v.values.map((x) => [x.id, x.text])) };
}

async function shown(page: Page): Promise<Shown> {
  const ids = ['phase', 'clock', ...FIELDS.map((f) => f.id)];
  return Object.fromEntries(await Promise.all(ids.map(async (id) => [id, await page.getByTestId(`flight-${id}`).innerText()])));
}

test('C41 the display shows the core\'s flight, and nothing before it', async ({ page }) => {
  test.setTimeout(2 * FLIGHT_MS);
  await page.goto('/');
  await expect(page.getByTestId('load-flight')).toBeEnabled({ timeout: 15_000 });
  expect(new Set(Object.values(await shown(page)))).toEqual(new Set([NO_DATA]));

  await page.getByTestId('scale-10').click();
  await page.getByTestId('load-flight').click();
  await expect(page.getByTestId('scale-100')).toBeDisabled();
  await expect(page.getByTestId('flight-clock')).toContainText('T−', { timeout: 5_000 });

  const [low, high] = Sim.ship_dry_mass_range(true);
  const [lower, analog, upper] = [flown(low, true), flown(Sim.ship_dry_mass_analog()), flown(high)];
  await expect(page.getByTestId('flight-phase')).toHaveText(upper.phase, { timeout: FLIGHT_MS });
  expect(await shown(page)).toEqual(upper);
  expect(new Set([lower, analog, upper].map((x) => x.clock)).size).toBe(3);
  await expect(page.getByTestId('sim-error')).toHaveCount(0);

  const hud = page.getByTestId('flight-hud');
  await expect(hud).toHaveScreenshot('flight-hud-ship-cutoff.png', PIXELS);
  // The lower end is announced as a bound (ruling 29), and as not yet flown.
  const flownLine = page.getByTestId('flown-dry-mass');
  const pending = page.getByTestId('pending-dry-mass');
  await expect(flownLine).toContainText('乾重上端');
  await expect(pending).toHaveCount(0);
  await page.getByTestId('dry-mass-lower').check();
  await expect(page.getByTestId('dry-mass-note')).toContainText('計算用下界');
  await expect(flownLine).toContainText('乾重上端');
  await expect(pending).toHaveText('選項已改，按「重新開始」才會套用');
  expect(await shown(page)).toEqual(upper);
  await page.getByTestId('load-flight').click();
  await expect(flownLine).toContainText('乾重下端');
  await expect(pending).toHaveCount(0);

  // Counterexample: a display without its values is not the stored picture.
  await page.evaluate(() => document.querySelector('[data-testid="flight-hud"] dl')!.remove());
  await expect(hud).not.toHaveScreenshot('flight-hud-ship-cutoff.png', PIXELS);
});
