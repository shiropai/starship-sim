// C122 K4 and K5 in the browser: the page with the two engine models.
// Pass: (1) one line names every schematic part in view with the words of the model
// file, and no button or key takes it away; (2) a click on a part, in the list or on the
// picture, shows its basis, in the words of the file; (3) nearer and farther the level
// changes, and it is never wrong by more than one pixel of the real canvas, also in the
// corner of the picture; (4) the
// picture is not empty.
// Counterexamples: with other words in the model file the page says those, so they are
// not written into the page; with a part whose words are gone no model is shown at all.
// NOT covered: how the model looks (K10, Nicholas), and the speed.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
type Node = { label: string; basis: string; note: string; engines?: string[] };
const spec = parse(readFileSync(root('data/models/engine_exterior.yaml'), 'utf8')) as { nodes: Record<string, Node> };
const nodesOf = (engine: string) => Object.entries(spec.nodes).filter(([, n]) => n.engines?.includes(engine) ?? true);
const WORDS = '示意，非真實幾何';
const lineOf = (engine: string) => `${WORDS}：${nodesOf(engine).filter(([, n]) => n.basis === 'schematic').map(([, n]) => n.label).join('、')}`;

const levelOf = (page: Page) => page.getByTestId('engine-level').evaluate((e) => ({ engine: e.dataset.engine, level: e.dataset.level, errorPx: Number(e.dataset.errorPx), distance: Number(e.dataset.distance) }));
async function open(page: Page): Promise<void> {
  await page.goto('/engine.html');
  await expect(page.getByTestId('engine-level')).toHaveAttribute('data-engine', 'raptor3', { timeout: 30_000 });
}

/** Serve every model file with its description changed. */
async function change(page: Page, edit: (json: string) => string): Promise<void> {
  await page.route(/_exterior.*\.glb$/, async (route) => {
    const body = await (await route.fetch()).body();
    const size = body.readUInt32LE(12);
    const text = Buffer.from(edit(body.subarray(20, 20 + size).toString('utf8').trimEnd()), 'utf8');
    const json = Buffer.concat([text, Buffer.alloc((4 - (text.length % 4)) % 4, 0x20)]);
    const head = Buffer.from(body.subarray(0, 20));
    head.writeUInt32LE(body.length - size + json.length, 8);
    head.writeUInt32LE(json.length, 12);
    await route.fulfill({ contentType: 'model/gltf-binary', body: Buffer.concat([head, json, body.subarray(20 + size)]) });
  });
}

for (const [engine, title] of [['raptor3', 'Raptor 3'], ['rvac3', 'RVac 3']]) {
  test(`C122 K4 the page names the schematic parts of ${title} and shows the basis of each part`, async ({ page }) => {
    await open(page);
    await page.getByRole('button', { name: title }).click();
    await expect(page.getByTestId('engine-level')).toHaveAttribute('data-engine', engine, { timeout: 30_000 });
    await expect(page.getByTestId('schematic-line')).toHaveText([lineOf(engine)]);
    for (const [name, n] of nodesOf(engine)) {
      await page.locator(`[data-testid="engine-part"][data-name="${name}"]`).click();
      await expect(page.getByTestId('part-basis')).toHaveText(`${n.label}：${n.note}`);
      await expect(page.getByTestId('schematic-line')).toHaveText([lineOf(engine)]);
    }
    await page.keyboard.press('Escape');
    await page.keyboard.press('h');
    await expect(page.getByTestId('schematic-line')).toBeVisible();
  });
}

test('C122 K4 a click on the picture finds the bell, and the picture is not empty', async ({ page }) => {
  await open(page);
  const box = (await page.getByTestId('engine-canvas').boundingBox())!;
  await page.mouse.click(box.x + box.width / 2, box.y + 0.62 * box.height);
  await expect(page.getByTestId('part-basis')).toHaveText(`${spec.nodes.nozzle.label}：${spec.nodes.nozzle.note}`);
  await page.mouse.click(box.x + box.width - 20, box.y + box.height - 20);
  await expect(page.getByTestId('part-basis')).toHaveCount(0);
  const clip = { x: box.x + box.width / 2 - 20, y: box.y + 0.62 * box.height - 20, width: 40, height: 40 };
  const beside = { ...clip, x: box.x + box.width - 60 };
  const [bell, empty] = [await page.screenshot({ clip }), await page.screenshot({ clip: beside })];
  expect(bell.length).toBeGreaterThan(2 * empty.length);
});

test('C122 K5 the level follows the distance and is never wrong by more than a pixel', async ({ page }) => {
  await open(page);
  const box = (await page.getByTestId('engine-canvas').boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  const met = new Set<string | undefined>();
  // inside the box around the engine the distance is 0, so the number of turns is fixed
  for (const way of [-1, 1]) {
    for (let i = 0; i < 40; i++) {
      await page.mouse.wheel(0, way * 400);
      await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
      const now = await levelOf(page);
      expect(now.errorPx).toBeLessThanOrEqual(1);
      met.add(now.level);
    }
  }
  expect((await levelOf(page)).distance).toBeGreaterThan(300);
  expect([...met].sort()).toEqual(['closeup', 'lod0', 'lod1', 'lod2']);
});

test('C122 K5 an engine moved to the corner gets a finer level at the same distance', async ({ page }) => {
  await open(page);
  const box = (await page.getByTestId('engine-canvas').boundingBox())!;
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
  await page.mouse.move(x, y);
  const settled = () => page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
  while ((await levelOf(page)).level !== 'lod1') {
    await page.mouse.wheel(0, 100);
    await settled();
  }
  await page.mouse.down({ button: 'right' });
  await page.mouse.move(x + box.width / 2 - 10, y + box.height / 2 - 10, { steps: 5 });
  await settled();
  const moved = await levelOf(page);
  await page.mouse.up({ button: 'right' });
  expect(moved.level).toBe('lod0');
  expect(moved.errorPx).toBeLessThanOrEqual(1);
});

test('C122 K4 counterexample: the words on the page are those of the model file', async ({ page }) => {
  await change(page, (json) => json.replaceAll(WORDS, '另一句話'));
  await open(page);
  await expect(page.getByTestId('schematic-line')).toHaveText([lineOf('raptor3').replace(WORDS, '另一句話')]);
});

test('C122 K4 counterexample: a part without its words keeps the model off the page', async ({ page }) => {
  await change(page, (json) => json.replace(JSON.stringify(spec.nodes.pipe.note), '""'));
  await page.goto('/engine.html');
  await expect(page.getByTestId('engine-error')).toContainText('pipe', { timeout: 30_000 });
  await expect(page.getByTestId('engine-canvas')).toBeHidden();
  await expect(page.getByTestId('engine-level')).toHaveCount(0);
});
