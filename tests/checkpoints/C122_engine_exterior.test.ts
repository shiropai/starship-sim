// C122 — Raptor 3 and RVac 3 exterior: R1 to R7, V1 to V4 of
// docs/findings/C64_exterior_detail_list.md. Read from the delivered GLB files
// themselves, never from a summary of the generator.
// Pass, on every one of the four levels: (1) overall height within 0.5 % of the
// official value; (2) inner exit diameter within 0.5 % of the official value; (4)
// origin = attachment point: top and exit plane at the recorded distances within
// 1 cm, every part that is turned about the axis centred on it; (5) every mesh node
// carries its basis and words, and only parts of engine_exterior.yaml occur; (6) the
// triangles, parts and bytes stay under the limits of ruling 141; (7) the normals
// look outwards, as the triangles do, and the tangents follow the texture.
// On the close-up model also: (2b) (exit / throat radius)² within 0.1 % of the area
// ratio in vehicle.yaml; (3) the bell only widens, its slope falls all the way after
// the throat arc, and it starts and ends at the wall angles of NASA SP-8120 figure 5
// (±1.5°).
// On the coarser levels: (8) no point of the close-up model is farther from the level
// than the error_m in its file, measured here a second time, and that number is not
// more than twice too large; lod0 is good to one pixel from 5 m.
// NOT covered, C122 stays open: pictures (normals, AO), the viewer page, comparison
// with photos. R3, R5, R6 and V3 are rough shapes: 示意，非真實幾何.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { nodePoints, parseGlb } from '../../tools/cad/glb_inspect.mjs';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const load = (p: string) => parse(readFileSync(root(p), 'utf8'));
const spec = load('data/models/engine_exterior.yaml');
const { raptor } = load('data/vehicle.yaml');

const ENGINES = [
  { name: 'raptor3', items: ['R1', 'R2', 'R3', 'R4', 'R5', 'R6', 'R7'], height: raptor.raptor3.height, exit: raptor.raptor3.diameter, ratio: raptor.raptor3.l1.nozzle_area_ratio },
  { name: 'rvac3', items: ['V1', 'V2', 'V3', 'V4'], height: raptor.rvac3.height, exit: raptor.rvac3.exit_diameter, ratio: raptor.rvac3.area_ratio },
];

/** Rows of vertices closer together than this are one row [m]. */
const SAME_ROW = 1e-4;
/** Parts of an engine; those that do not stand on its axis. */
const namesOf = (engine: string) => Object.keys(spec.nodes).filter((n) => spec.nodes[n].engines?.includes(engine) ?? true);
const ASIDE = ['manifolds', 'powerhead', 'side_unit', 'pipe', 'lugs'];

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
      for (const [name, points] of Object.entries(parts).filter(([n]) => !ASIDE.includes(n))) {
        for (const axis of [0, 2]) {
          const v = points.map((p) => p[axis]);
          const middle = (v.reduce((a, b) => Math.min(a, b)) + v.reduce((a, b) => Math.max(a, b))) / 2;
          expect(Math.abs(middle), `${name} axis ${axis}`).toBeLessThan(0.002);
        }
      }
    });

    it('says for every part what its shape rests on', () => {
      expect(Object.keys(parts).sort()).toEqual(namesOf(e.name).sort());
      for (const n of namesOf(e.name)) if (!['nozzle', 'mount_block'].includes(n)) expect(spec.nodes[n].basis, n).toBe('schematic');
      expect(spec.schematic.label).toBe('示意，非真實幾何');
      expect(spec.contour.label).toBe('慣例');
      const drawn = namesOf(e.name).flatMap((n) => spec.nodes[n].items[e.name] ?? []);
      expect([...new Set(drawn)].sort()).toEqual(e.items);
    });
  });
}

type V3 = [number, number, number];
type Part = { name: string; extras: Record<string, unknown>; at: V3[]; normal: V3[]; tangent: number[][]; uv: number[][]; tri: V3[] };

type Gltf = {
  accessors: { componentType: 5126 | 5123 | 5125; type: string; count: number; bufferView: number }[];
  bufferViews: { byteOffset: number }[];
  meshes: { primitives: { attributes: Record<string, number>; indices: number }[] }[];
  nodes: { name: string; mesh?: number; children?: number[]; translation: V3; extras: Record<string, unknown> }[];
};

/** The parts of a file with everything its vertices carry, in world coordinates. */
function readParts(bytes: Uint8Array): { parts: Part[]; extras: { level: string; error_m: number } } {
  const { json, bin } = parseGlb(bytes);
  const g = json as Gltf;
  if (!bin) throw new Error('no binary part');
  const dv = new DataView(bin.buffer, bin.byteOffset);
  const read = (i: number, n: number): number[][] => {
    const a = g.accessors[i];
    const size = { 5126: 4, 5123: 2, 5125: 4 }[a.componentType];
    const at = (o: number) => (a.componentType === 5126 ? dv.getFloat32(o, true) : size === 2 ? dv.getUint16(o, true) : dv.getUint32(o, true));
    const start = g.bufferViews[a.bufferView].byteOffset;
    return Array.from({ length: (a.count * (a.type === 'SCALAR' ? 1 : n)) / n }, (_, k) => Array.from({ length: n }, (_, c) => at(start + (k * n + c) * size)));
  };
  const parts = g.nodes.filter((n) => n.mesh !== undefined).map((n) => {
    const p = g.meshes[n.mesh!].primitives[0];
    const at = read(p.attributes.POSITION, 3).map((v) => v.map((x, c) => x + n.translation[c]) as V3);
    return { name: n.name, extras: n.extras, at, normal: read(p.attributes.NORMAL, 3) as V3[], tangent: read(p.attributes.TANGENT, 4), uv: read(p.attributes.TEXCOORD_0, 2), tri: read(p.indices, 3) as V3[] };
  });
  return { parts, extras: g.nodes.find((n) => n.children)!.extras as { level: string; error_m: number } };
}

const sub = (a: readonly number[], b: readonly number[]): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot = (a: readonly number[], b: readonly number[]) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: readonly number[], b: readonly number[]): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];

/** Distance from a point to a triangle (Ericson, Real-Time Collision Detection, 5.1.5). */
function toTriangle(p: V3, [a, b, c]: V3[]): number {
  const [ab, ac, ap, bp, cp] = [sub(b, a), sub(c, a), sub(p, a), sub(p, b), sub(p, c)];
  const [d1, d2, d3, d4, d5, d6] = [dot(ab, ap), dot(ac, ap), dot(ab, bp), dot(ac, bp), dot(ab, cp), dot(ac, cp)];
  const to = (v: number, w: number) => Math.hypot(...sub(ap, [ab[0] * v + ac[0] * w, ab[1] * v + ac[1] * w, ab[2] * v + ac[2] * w]));
  if (d1 <= 0 && d2 <= 0) return to(0, 0);
  if (d3 >= 0 && d4 <= d3) return to(1, 0);
  const vc = d1 * d4 - d3 * d2;
  if (vc <= 0 && d1 >= 0 && d3 <= 0) return to(d1 / (d1 - d3), 0);
  if (d6 >= 0 && d5 <= d6) return to(0, 1);
  const vb = d5 * d2 - d1 * d6;
  if (vb <= 0 && d2 >= 0 && d6 <= 0) return to(0, d2 / (d2 - d6));
  const va = d3 * d6 - d5 * d4;
  if (va <= 0 && d4 >= d3 && d5 >= d6) return to((d5 - d6) / (d4 - d3 + d5 - d6), (d4 - d3) / (d4 - d3 + d5 - d6));
  return to(vb / (va + vb + vc), vc / (va + vb + vc));
}

/** Triangles whose vertex normals look inwards, and those whose tangents or texture are mirrored. */
function wrongWay(p: Part): { normals: number; tangents: number } {
  let normals = 0;
  let tangents = 0;
  for (const t of p.tri) {
    const [a, b, c] = t.map((i) => p.at[i]);
    const face = cross(sub(b, a), sub(c, a));
    if (t.some((i) => dot(face, p.normal[i]) <= 0)) normals++;
    const [[u0, v0], [u1, v1], [u2, v2]] = t.map((i) => p.uv[i]);
    const det = (u1 - u0) * (v2 - v0) - (u2 - u0) * (v1 - v0);
    // direction on the surface in which the picture's u grows; v runs down the picture
    const du = [0, 1, 2].map((k) => ((b[k] - a[k]) * (v2 - v0) - (c[k] - a[k]) * (v1 - v0)) / det);
    if (det >= 0 || t.every((i) => dot(du, p.tangent[i]) <= 0) || t.some((i) => p.tangent[i][3] !== 1)) tangents++;
  }
  return { normals, tangents };
}

const LEVELS = ['closeup', 'lod0', 'lod1', 'lod2'];
const fileOf = (engine: string, level: string) => new Uint8Array(readFileSync(root(`web/public/models/${engine}_exterior${level === 'closeup' ? '' : `_${level}`}.glb`)));
/** Every so many-th point of the close-up model is measured; a prime, so that no column is favoured. */
const EVERY = 7;

for (const e of ENGINES) {
  describe(`C122 ${e.name} levels of detail`, () => {
    const files = Object.fromEntries(LEVELS.map((l) => [l, fileOf(e.name, l)]));
    const models = Object.fromEntries(LEVELS.map((l) => [l, readParts(files[l])]));
    const fine = models.closeup.parts.flatMap((p) => p.at).filter((_, i) => i % EVERY === 0);

    it.each(LEVELS)('%s stays under its limits and keeps the official sizes', (level) => {
      const { parts, extras } = models[level];
      const limit = spec.levels[level];
      expect(extras.level).toBe(level);
      expect(parts.reduce((n, p) => n + p.tri.length, 0)).toBeLessThanOrEqual(limit.triangles);
      expect(parts.length).toBeLessThanOrEqual(limit.parts);
      for (const p of parts) expect(p.extras, p.name).toEqual({ basis: spec.nodes[p.name].basis, note: spec.nodes[p.name].note });
      const ys = parts.flatMap((p) => p.at.map((v) => v[1]));
      const [low, high] = [ys.reduce((a, b) => Math.min(a, b)), ys.reduce((a, b) => Math.max(a, b))];
      expect(Math.abs((high - low) / e.height.value - 1)).toBeLessThan(0.005);
      expect(Math.abs(high - spec.engines[e.name].pivot_below_top_m.value)).toBeLessThan(0.01);
      const exit = innerWall(parts.find((p) => p.name === 'nozzle')!.at)[0][1];
      expect(Math.abs((2 * exit) / e.exit.value - 1)).toBeLessThan(0.005);
    });

    it.each(LEVELS)('%s has normals and tangents that follow its surface', (level) => {
      for (const p of models[level].parts) expect(wrongWay(p), p.name).toEqual({ normals: 0, tangents: 0 });
      const [p] = models[level].parts;
      expect(wrongWay({ ...p, tri: p.tri.map(([a, b, c]) => [a, c, b]) }).normals).toBe(p.tri.length);
      expect(wrongWay({ ...p, uv: p.uv.map(([u, v]) => [-u, v]) }).tangents).toBe(p.tri.length);
    });

    it.each(LEVELS.slice(1))('%s is as close to the close-up model as its file says', (level) => {
      const { parts, extras } = models[level];
      const faces = parts.flatMap((p) => p.tri.map((t) => t.map((i) => p.at[i])));
      const worst = fine.reduce((most, p) => Math.max(most, faces.reduce((d, f) => Math.min(d, toTriangle(p, f)), Infinity)), 0);
      expect(worst).toBeLessThan(extras.error_m + 2e-5);
      expect(worst).toBeGreaterThan(extras.error_m / 2);
      if (level === 'lod0') expect(extras.error_m).toBeLessThan((5 * 2 * Math.tan((25 * Math.PI) / 180)) / 1080);
    }, 60_000);

    it('has pictures for none yet, and fits the limit on bytes', () => {
      const size = (l: string) => files[l].length;
      expect(size('lod0') + size('lod1') + size('lod2')).toBeLessThan(2e6);
      expect(size('closeup')).toBeLessThan(8e6);
    });
  });
}
