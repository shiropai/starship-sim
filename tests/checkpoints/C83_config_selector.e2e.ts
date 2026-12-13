// C83 — V3 only on the page (spec §16.7, Nicholas 12/4). 介面測試（不驗物理）:
// this checks what the page shows (V3 only, the configuration the simulation
// core reports, the vehicle table and the "推估：由 V2 數據推算" banner), not
// whether the V3 values are right.
//
// C129 part 3 (Duet D-19; external audit 2026-12-05 §4.2 item 5): the old test
// read fixed attributes. Now
//  - the HUD's simulation configuration must come from the running core: it
//    starts empty, becomes the core's code for V3 (1, core/src/lib.rs
//    CONFIG_V3) while the simulation time advances, and when a stand-in core
//    reports another code (0, Block 2) the page shows that code and the check
//    fails; with no core at all it stays empty and the check fails;
//  - the vehicle table and the banner are compared entry by entry with
//    data/vehicle.yaml (configs.v3 roles) and data/reports/flagged_values.json:
//    every value, which roles are estimates (resting on flagged data) and which
//    are missing (no value), and the two counts.
// Each counterexample below must be caught by the same check.
//
// Pass: the check finds no difference on the real page with the real core,
// and finds one for every counterexample.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Page } from '@playwright/test';
import { parse } from 'yaml';

const doc = parse(readFileSync(fileURLToPath(new URL('../../data/vehicle.yaml', import.meta.url)), 'utf8'));
const flagged = JSON.parse(readFileSync(fileURLToPath(new URL('../../data/reports/flagged_values.json', import.meta.url)), 'utf8')) as {
  values: { file: string; path: string }[];
};
const flaggedPaths = new Set(flagged.values.filter((v) => v.file === 'data/vehicle.yaml').map((v) => v.path));

function lookup(path: string): { value: number | null } | undefined {
  let o: unknown = doc;
  for (const k of path.split('.')) o = o !== null && typeof o === 'object' ? (o as Record<string, unknown>)[k] : undefined;
  return o as { value: number | null } | undefined;
}

const roles = Object.entries(doc.configs.v3.roles as Record<string, string>).map(([role, path]) => ({ role, path, value: lookup(path)?.value }));
const estimated = roles.filter((r) => flaggedPaths.has(r.path));
const missing = roles.filter((r) => r.value === null);

/** Core configuration code for V3 (core/src/lib.rs CONFIG_V3). */
const CORE_V3 = '1';

type Shown = {
  config: string | null;
  simConfig: string | null;
  engine: string | null;
  table: string | null;
  rows: { role: string | null; value: string }[];
  estCount: string;
  missCount: string;
  estItems: string[];
  missItems: string[];
  bannerText: string;
  v2Nodes: number;
};

async function read(page: Page): Promise<Shown> {
  return page.evaluate(() => {
    const q = (s: string) => document.querySelector(s);
    const all = (s: string) => Array.from(document.querySelectorAll(s));
    return {
      config: q('[data-testid="hud-config"]')?.getAttribute('data-config') ?? null,
      simConfig: q('[data-testid="hud-config"]')?.getAttribute('data-sim-config') ?? null,
      engine: q('[data-testid="engine-panel"]')?.getAttribute('data-engine') ?? null,
      table: q('[data-testid="vehicle-roles"]')?.getAttribute('data-config') ?? null,
      rows: all('[data-testid="vehicle-roles"] tr').map((tr) => ({ role: tr.getAttribute('data-role'), value: (tr.querySelector('[data-testid="role-value"]')?.textContent ?? '').trim() })),
      estCount: (q('[data-testid="estimate-count"]')?.textContent ?? '').trim(),
      missCount: (q('[data-testid="missing-count"]')?.textContent ?? '').trim(),
      estItems: all('[data-testid="estimate-item"]').map((e) => (e.textContent ?? '').trim()),
      missItems: all('[data-testid="missing-item"]').map((e) => (e.textContent ?? '').trim()),
      bannerText: (q('[data-testid="estimate-banner"]')?.textContent ?? '').trim(),
      v2Nodes: all('[data-testid="config-block2"]').length + all('button').filter((b) => /V2|Block 2/.test(b.textContent ?? '')).length,
    };
  });
}

/** Every difference between the page and the core / data files; empty when they agree. */
function problems(s: Shown): string[] {
  const out: string[] = [];
  if (s.config !== 'v3') out.push(`HUD configuration ${s.config}, not v3`);
  if (s.simConfig !== CORE_V3) out.push(`HUD shows core configuration "${s.simConfig}", not the V3 code ${CORE_V3} from the core`);
  if (s.engine !== 'raptor3') out.push(`engine panel ${s.engine}, not raptor3`);
  if (s.table !== 'v3') out.push(`vehicle table ${s.table}, not v3`);
  if (s.v2Nodes !== 0) out.push(`${s.v2Nodes} V2 / Block 2 controls on the page`);
  if (JSON.stringify(s.rows.map((r) => r.role)) !== JSON.stringify(roles.map((r) => r.role))) out.push(`table roles ${JSON.stringify(s.rows.map((r) => r.role))} ≠ vehicle.yaml configs.v3`);
  for (const r of roles) {
    const row = s.rows.find((x) => x.role === r.role);
    const want = r.value === null || r.value === undefined ? '--' : String(r.value);
    if (row && row.value !== want) out.push(`${r.role}: shows "${row.value}", vehicle.yaml ${r.path} = ${want}`);
  }
  if (!s.bannerText.includes('推估：由 V2 數據推算')) out.push('banner text missing');
  if (s.estCount !== String(estimated.length)) out.push(`estimate count "${s.estCount}", expected ${estimated.length}`);
  if (s.missCount !== String(missing.length)) out.push(`missing count "${s.missCount}", expected ${missing.length}`);
  if (s.estItems.length !== estimated.length || estimated.some((r) => !s.estItems.some((t) => t.startsWith(`${r.role}（${r.path}）`)))) out.push(`estimate items ${JSON.stringify(s.estItems)} ≠ flagged v3 roles`);
  if (s.missItems.length !== missing.length || missing.some((r) => !s.missItems.some((t) => t.startsWith(`${r.role}（${r.path}）`)))) out.push(`missing items ${JSON.stringify(s.missItems)} ≠ v3 roles with no value`);
  return out;
}

const simTime = (page: Page) => page.evaluate(() => document.querySelector('[data-testid="sim-time"]')?.getAttribute('data-t') ?? '');

test('C83 介面測試（不驗物理）: V3 only; the HUD shows the running core\'s configuration; table and banner match the data', async ({ page }) => {
  await page.goto('/');
  const hud = page.getByTestId('hud-config');
  await expect(hud).toHaveAttribute('data-sim-config', CORE_V3, { timeout: 15_000 });
  // The core is running, not a value written once: simulation time advances.
  const t0 = Number(await simTime(page));
  await expect.poll(async () => Number(await simTime(page)), { timeout: 15_000 }).toBeGreaterThan(t0);
  expect(roles.length).toBeGreaterThan(0);
  expect(estimated.length + missing.length).toBeGreaterThan(0);
  expect(problems(await read(page))).toEqual([]);
});

// A stand-in for the simulation Worker, installed before the page's scripts
// run. code === null: it never answers (no core). Otherwise it reports `code`
// as the core configuration in every snapshot (layout v2: version, t, steps,
// config; web/src/sim/protocol.ts).
function fakeWorker(code: number | null) {
  const w = window as unknown as { Worker: unknown };
  w.Worker = class {
    onmessage: ((ev: { data: unknown }) => void) | null = null;
    onerror: unknown = null;
    onmessageerror: unknown = null;
    private timer = 0;
    postMessage(m: { type: string }) {
      if (m.type !== 'init' || code === null) return;
      setTimeout(() => {
        this.onmessage?.({ data: { type: 'ready', snapshotLen: 4, shared: false } });
        let t = 0;
        this.timer = window.setInterval(() => {
          t += 0.05;
          this.onmessage?.({ data: { type: 'snapshot', data: new Float64Array([2, t, Math.round(t * 1000), code]) } });
        }, 50);
      }, 0);
    }
    terminate() {
      clearInterval(this.timer);
    }
  };
}

test('C83 counterexamples: the HUD follows the core, and wrong or stale values are caught', async ({ page }) => {
  // A core that reports Block 2: the page shows 0, and the check reports it.
  const other = await page.context().newPage();
  await other.addInitScript(fakeWorker, 0);
  await other.goto('/');
  await expect(other.getByTestId('hud-config')).toHaveAttribute('data-sim-config', '0', { timeout: 15_000 });
  await expect.poll(async () => Number(await simTime(other)), { timeout: 15_000 }).toBeGreaterThan(0);
  expect(problems(await read(other)).some((p) => p.includes('core configuration "0"')), 'Block 2 core').toBe(true);
  await other.close();

  // No core: the HUD never gets a configuration, and the check reports it.
  const dead = await page.context().newPage();
  await dead.addInitScript(fakeWorker, null);
  await dead.goto('/');
  await dead.waitForTimeout(1500);
  expect(problems(await read(dead)).some((p) => p.includes('core configuration ""')), 'no core').toBe(true);
  await dead.close();

  // Wrong values written on the real page.
  const firstWithValue = roles.find((r) => r.value !== null)!;
  const BREAK: [string, string][] = [
    ['a vehicle value changed', `document.querySelector('[data-testid="vehicle-roles"] tr[data-role="${firstWithValue.role}"] [data-testid="role-value"]').textContent = '1'`],
    ['a wrong estimate count', `document.querySelector('[data-testid="estimate-count"]').textContent = '${estimated.length + 1}'`],
    ['an estimate item missing', `document.querySelector('[data-testid="estimate-item"], [data-testid="missing-item"]').remove()`],
    ['a V2 control on the page', `document.querySelector('main').appendChild(Object.assign(document.createElement('button'), { textContent: 'V2' }))`],
  ];
  for (const [what, edit] of BREAK) {
    await page.goto('/');
    await expect(page.getByTestId('hud-config')).toHaveAttribute('data-sim-config', CORE_V3, { timeout: 15_000 });
    await page.evaluate(edit);
    expect(problems(await read(page)).length, what).toBeGreaterThan(0);
  }
});
