// C122 K6 (ruling 126 §1.1) — how many triangles an engine may have. PROPOSAL for
// the supervisor, no pass condition of C122 yet. 【類比】 planning only, like the C63
// budget it is made from (data/reports/c63_lod_budget.json).
//
// Limit: triangles per pass at DRAWS draw calls and two passes (colour and shadow),
// each fit coefficient raised by one standard error, times the share of the engines,
// over all 39 engines on the finest level at once.
// Need: triangles of the turned parts of one engine (bell inside and outside,
// chamber, powerhead block, mount block) for an error of one pixel at a distance:
// half of it for the chords around the axis, half for the chords along the contour.
// Pass: the committed report equals the recomputation; the count reproduces a
// cylinder worked out by hand; a finer tolerance never needs fewer triangles.
// NOT covered: the schematic parts that are not drawn yet (R3, R5, R6, V3), textures
// and pixel cost, a measurement in the real scene (C39).
// Regenerate with UPDATE_C122_BUDGET=1 npx vitest run tests/checkpoints/C122_lod_budget.test.ts
import { readFileSync, writeFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { nodePoints } from '../../tools/cad/glb_inspect.mjs';

const PATH = 'data/reports/c122_lod_budget.json';
const ENGINES = 33 + 6;
// Project choices 【本專案自訂】: five groups with equal shares (engines, booster,
// Ship, tower with pad and arms, ground), 500 draw calls for the whole scene.
const SHARE = 1 / 5;
const DRAWS = 500;
// Picture: height of the C63 benchmark, and the vertical angle that Three.js starts with.
const HEIGHT_PX = 1080;
const VERTICAL_DEG = 50;
const DISTANCES_M = [2, 5, 10, 20, 50, 100, 200, 500];
/** Rows of vertices closer together than this are one row [m]. */
const SAME_ROW = 1e-4;

type P = readonly [number, number];
const round = (x: number, d: number) => Math.round(x * 10 ** d) / 10 ** d;

/** Sides of a polygon whose sides stay within `tol` of the circle. */
const sides = (radius: number, tol: number) => (tol >= radius ? 3 : Math.max(3, Math.ceil(Math.PI / Math.acos(1 - tol / radius))));

/** Pieces of a line through `points`, each within `tol` of the points it skips. */
function pieces(points: readonly P[], tol: number): number {
  const off = ([x0, y0]: P, [x1, y1]: P, [x, y]: P) => Math.abs((x1 - x0) * (y - y0) - (y1 - y0) * (x - x0)) / Math.hypot(x1 - x0, y1 - y0);
  let count = 0;
  for (let i = 0; i < points.length - 1; count++) {
    let j = i + 1;
    while (j + 1 < points.length && points.slice(i + 1, j + 1).every((p) => off(points[i], points[j + 1], p) <= tol)) j++;
    i = j;
  }
  return count;
}

const triangles = (outline: readonly P[], tol: number) => 2 * sides(Math.max(...outline.map((p) => p[1])), tol / 2) * pieces(outline, tol / 2);

/** (height, radius) rows of a turned part, smallest or largest radius of each row. */
function rows(points: number[][], pick: (a: number, b: number) => number): P[] {
  const sorted = points.map(([x, y, z]): P => [y, Math.hypot(x, z)]).filter(([, r]) => r > SAME_ROW).sort((a, b) => a[0] - b[0]);
  return sorted.reduce<P[]>((done, [y, r]) => {
    const last = done.at(-1);
    return last && y - last[0] < SAME_ROW ? [...done.slice(0, -1), [last[0], pick(last[1], r)]] : [...done, [y, r]];
  }, []);
}

function report() {
  const c63 = JSON.parse(readFileSync('data/reports/c63_lod_budget.json', 'utf8'));
  const row = c63.report_only.fit_plus_one_se.rows.find((r: { passes: number; draws_per_pass: number }) => r.passes === 2 && r.draws_per_pass === DRAWS);
  const scene = row.million_tris_per_pass * 1e6;
  const pixel = (2 * Math.tan((VERTICAL_DEG * Math.PI) / 360)) / HEIGHT_PX;
  const need = Object.fromEntries(['raptor3', 'rvac3'].map((name) => {
    const parts = nodePoints(new Uint8Array(readFileSync(`web/public/models/${name}_exterior.glb`)));
    const outlines = [rows(parts.nozzle, Math.min), ...Object.values(parts).map((p) => rows(p, Math.max))];
    return [name, DISTANCES_M.map((d) => ({ distance_m: d, pixel_mm: round(pixel * d * 1000, 2), triangles: outlines.reduce((n, o) => n + triangles(o, pixel * d), 0) }))];
  }));
  return {
    provenance: { kind: 'generated', generator: 'tests/checkpoints/C122_lod_budget.test.ts' },
    note: 'C122 K6, proposal (ruling 126 §1.1). 【類比】 planning only, from the C63 budget. Share and draw calls are project choices. The triangles needed cover the turned parts only.',
    scene_million_triangles_per_pass: row.million_tris_per_pass,
    engines: ENGINES,
    share_of_the_scene: SHARE,
    triangles_all_engines: Math.floor(scene * SHARE),
    triangles_per_engine: Math.floor((scene * SHARE) / ENGINES),
    picture: { height_px: HEIGHT_PX, vertical_deg: VERTICAL_DEG },
    needed_for_one_pixel: need,
  };
}

it('C122 K6 the committed numbers equal the recomputation', () => {
  const text = `${JSON.stringify(report(), null, 1)}\n`;
  if (process.env.UPDATE_C122_BUDGET) writeFileSync(PATH, text);
  expect(readFileSync(PATH, 'utf8')).toBe(text);
});

it('C122 K6 the count of triangles is right for shapes worked out by hand', () => {
  // Radius 1, 0.02 allowed, half of it around: pi / acos(0.99) = 22.2, so 23 sides, one piece.
  expect(triangles([[0, 1], [1, 1], [2, 1]], 0.02)).toBe(2 * 23);
  expect(pieces([[0, 1], [1, 1.1], [2, 1]], 0.05)).toBe(2);
  expect(pieces([[0, 1], [1, 1.1], [2, 1]], 0.11)).toBe(1);
  for (const list of Object.values(report().needed_for_one_pixel)) {
    for (let i = 1; i < list.length; i++) expect(list[i].triangles).toBeLessThanOrEqual(list[i - 1].triangles);
  }
});
