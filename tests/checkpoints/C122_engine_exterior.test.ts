// C122 — Raptor 3 and RVac 3 exterior, first part (items R1, R2, R4, R7, V1,
// V2, V4 of docs/findings/C64_exterior_detail_list.md). Read from the
// delivered GLB files themselves, never from a summary of the generator.
// Pass: (1) overall height within 0.5 % of the official value; (2) inner exit
// diameter within 0.5 % of the official value and (exit / throat radius)²
// within 0.1 % of the area ratio in vehicle.yaml; (3) the bell only widens, its
// slope falls all the way after the throat arc, and it starts and ends at the
// wall angles of NASA SP-8120 figure 5 (±1.5°); (4) origin = attachment point:
// top and exit plane at the recorded distances within 1 cm, every part on the
// axis; (5) every mesh node has its basis in engine_exterior.yaml, and the
// parts that are not measured are labelled 示意，非真實幾何.
// NOT covered, C122 stays open: R3, R5, R6, V3, LODs, materials, photo comparison.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { nodePoints } from '../../tools/cad/glb_inspect.mjs';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const load = (p: string) => parse(readFileSync(root(p), 'utf8'));
const spec = load('data/models/engine_exterior.yaml');
const { raptor } = load('data/vehicle.yaml');

const ENGINES = [
  { name: 'raptor3', height: raptor.raptor3.height, exit: raptor.raptor3.diameter, ratio: raptor.raptor3.l1.nozzle_area_ratio },
  { name: 'rvac3', height: raptor.rvac3.height, exit: raptor.rvac3.exit_diameter, ratio: raptor.rvac3.area_ratio },
];

/** Rows of vertices closer together than this are one row [m]. */
const SAME_ROW = 1e-4;

/** Inner wall of the bell from the exit up to the throat: [height above the exit, radius]. */
function innerWall(points: number[][]) {
  const sorted = points.map(([x, y, z]) => [y, Math.hypot(x, z)]).sort((a, b) => a[0] - b[0]);
  const rows = sorted.reduce<number[][]>((done, [y, r]) => {
    const last = done.at(-1);
    return last && y - last[0] < SAME_ROW ? [...done.slice(0, -1), [last[0], Math.min(last[1], r)]] : [...done, [y, r]];
  }, []);
  return rows.map(([y, r]) => [y - rows[0][0], r]);
}

for (const e of ENGINES) {
  describe(`C122 ${e.name} exterior`, () => {
    const parts = nodePoints(new Uint8Array(readFileSync(root(`web/public/models/${e.name}_exterior.glb`))));
    const all = Object.values(parts).flat();
    const ys = all.map((p) => p[1]);
    const [low, high] = [ys.reduce((a, b) => Math.min(a, b)), ys.reduce((a, b) => Math.max(a, b))];
    const wall = innerWall(parts.nozzle);
    const [exit, throat] = [wall[0][1], wall[wall.length - 1][1]];

    it('has the official height and exit diameter and the area ratio of the engine model', () => {
      expect(e.height.status).toBe('sourced');
      expect(e.exit.status).toBe('sourced');
      expect(Math.abs((high - low) / e.height.value - 1)).toBeLessThan(0.005);
      expect(Math.abs((2 * exit) / e.exit.value - 1)).toBeLessThan(0.005);
      expect(Math.abs((exit / throat) ** 2 / e.ratio.value - 1)).toBeLessThan(1e-3);
    });

    it('has a bell that follows the canted parabola of SP-8120', () => {
      const angles = wall.slice(1).map(([y, r], i) => (Math.atan2(wall[i][1] - r, y - wall[i][0]) * 180) / Math.PI);
      const steepest = angles.indexOf(Math.max(...angles));
      expect(Math.min(...angles)).toBeGreaterThan(0);
      for (let i = 1; i <= steepest; i++) expect(angles[i]).toBeGreaterThan(angles[i - 1] - 0.05);
      expect(Math.abs(angles[0] - spec.contour.exit_angle_deg[e.name])).toBeLessThan(1.5);
      expect(Math.abs(angles[steepest] - spec.contour.initial_angle_deg[e.name])).toBeLessThan(1.5);
    });

    it('hangs on its attachment point', () => {
      const top = spec.engines[e.name].pivot_below_top_m.value;
      expect(Math.abs(high - top)).toBeLessThan(0.01);
      expect(Math.abs(low - (top - e.height.value))).toBeLessThan(0.01);
      for (const [name, points] of Object.entries(parts)) {
        for (const axis of [0, 2]) {
          const v = points.map((p) => p[axis]);
          const middle = (v.reduce((a, b) => Math.min(a, b)) + v.reduce((a, b) => Math.max(a, b))) / 2;
          expect(Math.abs(middle), `${name} axis ${axis}`).toBeLessThan(0.002);
        }
      }
    });

    it('says for every part what its shape rests on', () => {
      expect(Object.keys(parts).sort()).toEqual(Object.keys(spec.nodes).sort());
      for (const n of ['chamber', 'powerhead']) expect(spec.nodes[n].basis).toBe('schematic');
      expect(spec.schematic.label).toBe('示意，非真實幾何');
      expect(spec.contour.label).toBe('慣例');
      expect(spec.not_drawn).toEqual(['R3', 'R5', 'R6', 'V3']);
    });
  });
}
