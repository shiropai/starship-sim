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
// than the error_m in its file, measured here a second time at points no more than 1 cm
// apart on its edges, and that number is no more than a tenth too large; lod0 is good to one pixel from 5 m.
// Pictures: (9) the normal map of a level, laid on that level, gives back the normals of
// the close-up model: at 99 % of its vertices within 3 degrees; on lod1 and lod2 at
// fewer of them without the map (lod0 hardly needs one); (10) the occlusion picture agrees with rays counted here
// without Blender: on average within 0.02, at 95 % of the places within 0.1 (four
// standard deviations of 400 rays). CI bakes both again and compares them pixel by pixel.
// NOT covered, C122 stays open: the viewer page, comparison with photos. R3, R5, R6 and V3 are rough shapes: 示意，非真實幾何.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { nodePoints, parseGlb } from '../../tools/cad/glb_inspect.mjs';
import { type Picture, pictureDifferences, readPng } from '../../tools/cad/png.mjs';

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

/** Inner wall of the bell from the exit up to the throat: [height above the exit, radius].
 * Its points are those whose normal looks at the axis; the outer wall may have others. */
function innerWall({ at, normal }: Part) {
  const inside = at.filter(([x, , z], i) => x * normal[i][0] + z * normal[i][2] < 0);
  const sorted = inside.map(([x, y, z]) => [y, Math.hypot(x, z)]).sort((a, b) => a[0] - b[0]);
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
    const wall = innerWall(readParts(new Uint8Array(readFileSync(root(`web/public/models/${e.name}_exterior.glb`)))).parts.find((p) => p.name === 'nozzle')!);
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
  images: { uri: string }[];
  textures: { source: number }[];
  materials: { occlusionTexture: { index: number }; normalTexture?: { index: number } }[];
  accessors: { componentType: 5126 | 5123 | 5125; type: string; count: number; bufferView: number }[];
  bufferViews: { byteOffset: number }[];
  meshes: { primitives: { attributes: Record<string, number>; indices: number }[] }[];
  nodes: { name: string; mesh?: number; children?: number[]; translation: V3; extras: Record<string, unknown> }[];
};

/** The parts of a file with everything its vertices carry, in world coordinates. */
function readParts(bytes: Uint8Array): { parts: Part[]; extras: { level: string; error_m: number }; pictures: { ao: string; normal?: string } } {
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
  const [look] = g.materials;
  const fileOfTexture = (t?: { index: number }) => t && g.images[g.textures[t.index].source].uri;
  return { parts, extras: g.nodes.find((n) => n.children)!.extras as { level: string; error_m: number }, pictures: { ao: fileOfTexture(look.occlusionTexture)!, normal: fileOfTexture(look.normalTexture) } };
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

const picture = (file: string): Picture => readPng(new Uint8Array(readFileSync(root(`web/public/models/${file}`))));
/** Value of a picture at a texture coordinate, mixed from the four nearest pixels, 0 to 1. */
function sample(p: Picture, [u, v]: number[]): number[] {
  const [x, y] = [u * p.width - 0.5, v * p.height - 0.5];
  const [x0, y0] = [Math.floor(x), Math.floor(y)];
  const at = (i: number, j: number, c: number) => p.data[(Math.min(Math.max(j, 0), p.height - 1) * p.width + Math.min(Math.max(i, 0), p.width - 1)) * p.channels + c];
  return Array.from({ length: p.channels }, (_, c) => {
    const row = (j: number) => at(x0, j, c) * (1 - x + x0) + at(x0 + 1, j, c) * (x - x0);
    return (row(y0) * (1 - y + y0) + row(y0 + 1) * (y - y0)) / 255;
  });
}
const unit = (a: readonly number[]): V3 => [0, 1, 2].map((i) => a[i] / Math.hypot(a[0], a[1], a[2])) as V3;
const degrees = (a: V3, b: V3) => (Math.acos(Math.min(1, dot(a, b))) * 180) / Math.PI;

/** Angles between the normals of the close-up part and those of a level, with and without its map. */
function normalErrors(fine: Part, coarse: Part, map: Picture): { mapped: number; bare: number }[] {
  const faces = coarse.tri.map((t) => t.map((i) => coarse.uv[i]));
  return fine.uv.flatMap((uv, k) => {
    if (k % EVERY) return [];
    for (const [f, [a, b, c]] of faces.entries()) {
      const det = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
      const w1 = ((uv[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (uv[1] - a[1])) / det;
      const w2 = ((b[0] - a[0]) * (uv[1] - a[1]) - (uv[0] - a[0]) * (b[1] - a[1])) / det;
      if (Math.min(w1, w2, 1 - w1 - w2) < -1e-5) continue;
      const mix = (of: number[][]) => [0, 1, 2].map((i) => coarse.tri[f].reduce((s, v, j) => s + of[v][i] * [1 - w1 - w2, w1, w2][j], 0));
      const n = unit(mix(coarse.normal));
      const along = mix(coarse.tangent);
      const t = unit(along.map((x, i) => x - dot(along, n) * n[i]));
      const s = cross(n, t);
      const m = sample(map, uv).map((x) => 2 * x - 1);
      return [{ mapped: degrees(unit([0, 1, 2].map((i) => t[i] * m[0] + s[i] * m[1] + n[i] * m[2])), fine.normal[k]), bare: degrees(n, fine.normal[k]) }];
    }
    return [];
  });
}

/** Share of `rays` directions, weighted towards the normal, in which a place sees no surface. */
function seen(p: V3, n: V3, faces: V3[][], rays: number): number {
  const t = unit(cross(n, Math.abs(n[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0]));
  const s = cross(n, t);
  const from = [0, 1, 2].map((i) => p[i] + 1e-5 * n[i]);
  let free = 0;
  for (let k = 0; k < rays; k++) {
    const [r, a] = [Math.sqrt((k + 0.5) / rays), k * Math.PI * (3 - Math.sqrt(5))];
    const d = [0, 1, 2].map((i) => r * Math.cos(a) * t[i] + r * Math.sin(a) * s[i] + Math.sqrt(1 - r * r) * n[i]);
    if (!faces.some(([o, e1, e2]) => {
      const h = cross(d, e2);
      const det = dot(e1, h);
      if (Math.abs(det) < 1e-15) return false;
      const rel = sub(from, o);
      const u = dot(rel, h) / det;
      if (u < 0 || u > 1) return false;
      const q = cross(rel, e1);
      const v = dot(d, q) / det;
      return v >= 0 && u + v <= 1 && dot(e2, q) / det > 0;
    })) free++;
  }
  return free / rays;
}

const LEVELS = ['closeup', 'lod0', 'lod1', 'lod2'];
const fileOf = (engine: string, level: string) => new Uint8Array(readFileSync(root(`web/public/models/${engine}_exterior${level === 'closeup' ? '' : `_${level}`}.glb`)));
/** Every so many-th point of the close-up model is measured; a prime, so that no column is favoured. */
const EVERY = 7;
/** Points on the edges of the triangles, at most this far apart [m]: a straight pipe has corners at its ends only. */
const STEP = 0.01;
const onEdges = (p: Part): V3[] => p.tri.flatMap((t) => t.flatMap((i, k) => {
  const [a, b] = [p.at[i], p.at[t[(k + 1) % 3]]];
  const n = i < t[(k + 1) % 3] ? Math.ceil(Math.hypot(...sub(b, a)) / STEP) : 0;        // every edge once
  return Array.from({ length: n }, (_, j) => [0, 1, 2].map((c) => a[c] + ((b[c] - a[c]) * j) / n) as V3);
}));

/** Largest distance of the points to the faces, the same to the bit as the plain search
 * (review 2027-01-02-k, section 3). A point that is already no farther than the largest
 * cannot change it; a face whose box is farther than the nearest face so far is not it. */
const ROUNDING_M = 1e-9;
const nearest = (p: V3, faces: V3[][]) => faces.reduce((d, f) => Math.min(d, toTriangle(p, f)), Infinity);
const farthest = (points: V3[], faces: V3[][]) => {
  const boxes = faces.map((f) => [0, 1, 2].map((i) => [Math.min(f[0][i], f[1][i], f[2][i]), Math.max(f[0][i], f[1][i], f[2][i])]));
  const toBox = (p: V3, box: number[][]) => Math.hypot(...box.map(([low, high], i) => Math.max(low - p[i], 0, p[i] - high)));
  return points.reduce((most, p) => {
    let d = Infinity;
    for (let k = 0; k < faces.length && d > most; k++) {
      if (toBox(p, boxes[k]) <= d + ROUNDING_M) d = Math.min(d, toTriangle(p, faces[k]));
    }
    return Math.max(most, d);
  }, 0);
};

for (const e of ENGINES) {
  describe(`C122 ${e.name} levels of detail`, () => {
    const files = Object.fromEntries(LEVELS.map((l) => [l, fileOf(e.name, l)]));
    const models = Object.fromEntries(LEVELS.map((l) => [l, readParts(files[l])]));
    const fine = models.closeup.parts.flatMap(onEdges).filter((_, i) => i % EVERY === 0);

    it.each(LEVELS)('%s stays under its limits and keeps the official sizes', (level) => {
      const { parts, extras } = models[level];
      const limit = spec.levels[level];
      expect(extras.level).toBe(level);
      expect(parts.reduce((n, p) => n + p.tri.length, 0)).toBeLessThanOrEqual(limit.triangles);
      expect(parts.length).toBeLessThanOrEqual(limit.parts);
      for (const p of parts) expect(p.extras, p.name).toEqual({ label: spec.nodes[p.name].label, basis: spec.nodes[p.name].basis, note: spec.nodes[p.name].note });
      const ys = parts.flatMap((p) => p.at.map((v) => v[1]));
      const [low, high] = [ys.reduce((a, b) => Math.min(a, b)), ys.reduce((a, b) => Math.max(a, b))];
      expect(Math.abs((high - low) / e.height.value - 1)).toBeLessThan(0.005);
      expect(Math.abs(high - spec.engines[e.name].pivot_below_top_m.value)).toBeLessThan(0.01);
      const exit = innerWall(parts.find((p) => p.name === 'nozzle')!)[0][1];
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
      const worst = farthest(fine, faces);
      // the short way against the plain one, on some of the points
      const some = fine.filter((_, i) => i % Math.ceil(fine.length / 40) === 0);
      expect(farthest(some, faces)).toBe(Math.max(...some.map((p) => nearest(p, faces))));
      expect(worst).toBeLessThan(extras.error_m + 2e-5);
      expect(worst).toBeGreaterThan(0.9 * extras.error_m);
      if (level === 'lod0') expect(extras.error_m).toBeLessThan((5 * 2 * Math.tan((25 * Math.PI) / 180)) / 1080);
    }, 60_000);

    it.each(LEVELS.slice(1))('%s gets the normals of the close-up model from its map', (level) => {
      const { parts, pictures } = models[level];
      const map = picture(pictures.normal!);
      const errors = parts.flatMap((p) => normalErrors(models.closeup.parts.find((f) => f.name === p.name)!, p, map));
      const within = (k: 'mapped' | 'bare') => errors.filter((x) => x[k] < 3).length / errors.length;
      expect(within('mapped')).toBeGreaterThan(0.99);
      if (level !== 'lod0') expect(within('bare')).toBeLessThan(0.9);
    }, 60_000);

    it('has one occlusion picture for all levels, and it agrees with rays counted here', () => {
      expect(new Set(LEVELS.map((l) => models[l].pictures.ao)).size).toBe(1);
      expect(models.closeup.pictures.normal).toBeUndefined();
      const ao = picture(models.closeup.pictures.ao);
      const tris = models.closeup.parts.flatMap((p) => p.tri.map((t) => ({ p, t })));
      const faces = tris.map(({ p, t }) => [p.at[t[0]], sub(p.at[t[1]], p.at[t[0]]), sub(p.at[t[2]], p.at[t[0]])]);
      const middle = (of: number[][], t: V3) => of[0].map((_, i) => (of[t[0]][i] + of[t[1]][i] + of[t[2]][i]) / 3);
      const off = tris.filter((_, i) => i % Math.floor(tris.length / 120) === 0).flatMap(({ p, t }) => {
        const mine = seen(middle(p.at, t) as V3, unit(middle(p.normal, t)), faces, 400);
        return mine > 0 ? [sample(ao, middle(p.uv, t))[0] - mine] : [];       // what lies inside another part is never seen
      });
      expect(off.length).toBeGreaterThan(50);
      expect(Math.abs(off.reduce((a, b) => a + b) / off.length)).toBeLessThan(0.02);
      expect(off.filter((x) => Math.abs(x) < 0.1).length / off.length).toBeGreaterThanOrEqual(0.95);
    }, 120_000);

    it('fits the limit on bytes, pictures included', () => {
      const of = (ls: string[]) => [...new Set(ls.flatMap((l) => Object.values(models[l].pictures)))].filter((f) => f !== undefined);
      const size = (l: string) => files[l].length;
      const pictures = (ls: string[]) => of(ls).reduce((n, f) => n + readFileSync(root(`web/public/models/${f}`)).length, 0);
      expect(size('lod0') + size('lod1') + size('lod2') + pictures(LEVELS.slice(1))).toBeLessThan(2e6);
      expect(size('closeup') + pictures(['closeup'])).toBeLessThan(8e6);
    });
  });
}

describe('C122 pictures that were made again', () => {
  const ao = picture('raptor3_exterior_ao.png');
  const changed = (by: number, every: number) => ({ ...ao, data: ao.data.map((v, i) => (i % every ? v : v > 127 ? v - by : v + by)) });
  it('may differ by a few rays, a normal map by rounding only', () => {
    expect(pictureDifferences(ao, ao, false)).toEqual([]);
    expect(pictureDifferences(changed(1, 5), ao, false)).toEqual([]);
    expect(pictureDifferences(changed(2, 1000), ao, false)).toHaveLength(1);
    expect(pictureDifferences(changed(20, 2000), ao, true)).toEqual([]);
    expect(pictureDifferences(changed(20, 500), ao, true)).toHaveLength(1);
    expect(pictureDifferences(changed(1, 2), ao, true)).toHaveLength(1);
    expect(pictureDifferences({ ...ao, width: 512 }, ao, true)).toHaveLength(1);
  });
});
