// C122 K6 (ruling 126 §1.1) — how many triangles an engine may have. The limits
// are fixed by ruling 141 (section 6). 【類比】 planning only, like the C63
// budget it is made from (data/reports/c63_lod_budget.json).
//
// Limit: triangles per pass at DRAWS draw calls and two passes (colour and shadow),
// each fit coefficient raised by one standard error, times the share of the engines,
// over all 39 engines on the finest level at once.
// Use: what the delivered levels have, and from which distance each is good to one
// pixel: its error_m (measured in C122_engine_exterior.test.ts) over the width of a
// pixel. The numbers for 1,080 rows and 50 degrees only plan; a page must take the
// height of its own canvas and its own camera (ruling 141, section 6).
// Pass: the committed report equals the recomputation; lod0 is good from 5 m; every
// engine on lod0 at once stays within the share of the engines.
// NOT covered: textures and pixel cost, a measurement in the real scene (C39).
import { readFileSync, writeFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { inspectGlb, parseGlb } from '../../tools/cad/glb_inspect.mjs';

const PATH = 'data/reports/c122_lod_budget.json';
const ENGINES = 33 + 6;
// Project choices 【本專案自訂】: five groups with equal shares (engines, booster,
// Ship, tower with pad and arms, ground), 500 draw calls for the whole scene.
const SHARE = 1 / 5;
const DRAWS = 500;
// Picture: height of the C63 benchmark, and the vertical angle that Three.js starts with.
const HEIGHT_PX = 1080;
const VERTICAL_DEG = 50;
/** Nearest distance at which the first level is used [m] (ruling 141). */
const NEAREST_M = 5;

const round = (x: number, d: number) => Math.round(x * 10 ** d) / 10 ** d;

function report() {
  const c63 = JSON.parse(readFileSync('data/reports/c63_lod_budget.json', 'utf8'));
  const row = c63.report_only.fit_plus_one_se.rows.find((r: { passes: number; draws_per_pass: number }) => r.passes === 2 && r.draws_per_pass === DRAWS);
  const scene = row.million_tris_per_pass * 1e6;
  const pixel = (2 * Math.tan((VERTICAL_DEG * Math.PI) / 360)) / HEIGHT_PX;
  const levels = Object.fromEntries(['raptor3', 'rvac3'].map((name) => [name, [0, 1, 2].map((l) => {
    const bytes = new Uint8Array(readFileSync(`web/public/models/${name}_exterior_lod${l}.glb`));
    const { nodes } = parseGlb(bytes).json as { nodes: { children?: number[]; extras: { error_m: number } }[] };
    const { error_m } = nodes.find((n) => n.children)!.extras;
    const { triangles, draw_calls, file_bytes } = inspectGlb(bytes);
    return { level: `lod${l}`, triangles, draw_calls, file_bytes, error_m, one_pixel_from_m: round(error_m / pixel, 1) };
  })]));
  return {
    provenance: { kind: 'generated', generator: 'tests/checkpoints/C122_lod_budget.test.ts' },
    note: 'C122 K6, fixed by ruling 141 (section 6). 【類比】 planning only, from the C63 budget. Share and draw calls are project choices. one_pixel_from_m is for the picture given here only.',
    scene_million_triangles_per_pass: row.million_tris_per_pass,
    engines: ENGINES,
    share_of_the_scene: SHARE,
    triangles_all_engines: Math.floor(scene * SHARE),
    triangles_per_engine: Math.floor((scene * SHARE) / ENGINES),
    picture: { height_px: HEIGHT_PX, vertical_deg: VERTICAL_DEG },
    levels,
  };
}

it('C122 K6 the committed numbers equal the recomputation', () => {
  const text = `${JSON.stringify(report(), null, 1)}\n`;
  if (process.env.UPDATE_C122_BUDGET) writeFileSync(PATH, text);
  expect(readFileSync(PATH, 'utf8')).toBe(text);
});

it('C122 K6 the first level is good from 5 m, and all engines on it fit their share', () => {
  const r = report();
  for (const [first, second, third] of Object.values(r.levels)) {
    expect(first.one_pixel_from_m).toBeLessThanOrEqual(NEAREST_M);
    expect(second.one_pixel_from_m).toBeGreaterThan(first.one_pixel_from_m);
    expect(third.one_pixel_from_m).toBeGreaterThan(second.one_pixel_from_m);
  }
  const { raptor3, rvac3 } = r.levels;
  expect(36 * raptor3[0].triangles + 3 * rvac3[0].triangles).toBeLessThan(r.triangles_all_engines);
});
