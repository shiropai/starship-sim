// C63 (M0): compare a re-exported GLB with the committed deliverable by its
// measured metrics (CI rebuilds through the pinned Blender; byte equality is
// not expected across platforms). Extents within 0.5 %, triangle count
// within 1 %, same draw calls, node names, UV range, tangents and
// non-manifold edge count. Since ruling 141 (section 6) also what the eye and the
// reader get: every material with all its fields (colour, metalness, roughness, ...;
// numbers within 1e-6), which material each part wears, and every label (`extras`) of
// the materials, parts, meshes and scenes, such as "示意". Images are compared by name
// and type, not by pixel.
// Files that tools/models/shells.py writes itself (no Blender between) must also have the
// same geometry (ruling 145): place, turn and scale of every node, the root included, positions, normals, tangents and texture
// coordinates within 1e-5, and the same triangles.
// Usage: node tools/cad/compare_glb.mjs NEW.glb COMMITTED.glb
import { readFileSync } from 'node:fs';
import { inspectGlb, parseGlb, primitiveData } from './glb_inspect.mjs';

const NUMBER_TOLERANCE = 1e-6; // glTF numbers come from 32-bit floats

const GEOMETRY_TOLERANCE = 1e-5; // m, and the same number for directions and texture coordinates
const OWN_WRITER = /shells\.py/;

/** Paths at which two JSON values differ. */
function unequal(a, b, path) {
  if (typeof a === 'number' && typeof b === 'number') return Math.abs(a - b) <= NUMBER_TOLERANCE ? [] : [`${path} ${a} vs ${b}`];
  if (a === null || b === null || typeof a !== 'object' || typeof b !== 'object') return a === b ? [] : [`${path} ${JSON.stringify(a)} vs ${JSON.stringify(b)}`];
  if (Array.isArray(a) !== Array.isArray(b)) return [`${path} list vs record`];
  return [...new Set([...Object.keys(a), ...Object.keys(b)])].sort().flatMap((k) => unequal(a[k], b[k], `${path}.${k}`));
}

/** A texture's index depends on the order of export: put its image in the place. */
function named(x, g) {
  if (Array.isArray(x)) return x.map((v) => named(v, g));
  if (x === null || typeof x !== 'object') return x;
  return Object.fromEntries(Object.entries(x).map(([k, v]) => {
    if (!/texture$/i.test(k) || typeof v?.index !== 'number') return [k, named(v, g)];
    const image = g.images?.[g.textures?.[v.index]?.source] ?? {};
    return [k, { ...named(v, g), index: `${image.name ?? 'unnamed'} (${image.mimeType ?? 'no type'})` }];
  }));
}

const byName = (xs) => xs.map(([name, v]) => [name ?? 'unnamed', v]).sort((p, q) => (p[0] < q[0] ? -1 : p[0] > q[0] ? 1 : JSON.stringify(p[1]) < JSON.stringify(q[1]) ? -1 : 1));

/** Materials and labels. Left-out glTF fields take the defaults of the specification (§5.22). */
function look(bytes) {
  const { json: g } = parseGlb(bytes);
  const material = ({ name: _, pbrMetallicRoughness: p = {}, ...rest }) => ({
    doubleSided: false, alphaMode: 'OPAQUE', emissiveFactor: [0, 0, 0], extras: {}, ...named(rest, g),
    pbrMetallicRoughness: { baseColorFactor: [1, 1, 1, 1], metallicFactor: 1, roughnessFactor: 1, ...named(p, g) },
  });
  const meshOf = (n) => g.meshes?.[n.mesh];
  return {
    material: byName((g.materials ?? []).map((m) => [m.name, material(m)])),
    part: byName((g.nodes ?? []).map((n) => [n.name, {
      materials: (meshOf(n)?.primitives ?? []).map((p) => g.materials?.[p.material]?.name ?? 'none').sort(), extras: n.extras ?? {}, mesh_extras: meshOf(n)?.extras ?? {},
    }])),
    scene: byName((g.scenes ?? []).map((s) => [s.name, { extras: s.extras ?? {} }])),
  };
}

// Where a node stands if the file does not say (glTF 2.0, 5.25).
const PLACE = { translation: [0, 0, 0], rotation: [0, 0, 0, 1], scale: [1, 1, 1], matrix: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] };
const placesOf = (bytes) => parseGlb(bytes).json.nodes.map((n) => [n.name, Object.fromEntries(Object.entries(PLACE).map(([k, v]) => [k, n[k] ?? v]))]);

/** Where the geometry of two models of our own writer differs. */
function moved(newBytes, committedBytes) {
  const [a, b] = [newBytes, committedBytes].map((x) => [...placesOf(x), ...primitiveData(x)]);
  if (a.map(([n]) => n).join() !== b.map(([n]) => n).join()) return ['parts in another order'];
  return a.flatMap(([name, x], i) => {
    const y = b[i][1];
    return [...new Set([...Object.keys(x), ...Object.keys(y)])].flatMap((k) => {
      if (x[k]?.length !== y[k]?.length) return [`${name} ${k}: ${x[k]?.length} vs ${y[k]?.length} numbers`];
      const most = x[k].reduce((m, v, j) => Math.max(m, Math.abs(v - y[k][j])), 0);
      return most <= (k === 'indices' ? 0 : GEOMETRY_TOLERANCE) ? [] : [`${name} ${k} differs by up to ${most}`];
    });
  });
}

/** What differs between two models; empty if they are the same. */
export function differences(newBytes, committedBytes) {
  const [a, b] = [newBytes, committedBytes].map(inspectGlb);
  const errs = [];
  a.size_m.forEach((v, i) => Math.abs(v / b.size_m[i] - 1) > 0.005 && errs.push(`size ${'xyz'[i]} ${v} vs ${b.size_m[i]}`));
  if (Math.abs(a.triangles / b.triangles - 1) > 0.01) errs.push(`triangles ${a.triangles} vs ${b.triangles}`);
  for (const k of ['draw_calls', 'uv_in_unit_range', 'tangents', 'non_manifold_edges']) if (a[k] !== b[k]) errs.push(`${k} ${a[k]} vs ${b[k]}`);
  if ([...a.nodes].sort().join() !== [...b.nodes].sort().join()) errs.push(`nodes ${a.nodes} vs ${b.nodes}`);
  const [la, lb] = [newBytes, committedBytes].map(look);
  for (const kind of ['material', 'part', 'scene']) {
    const names = [la, lb].map((l) => l[kind].map(([n]) => n).join());
    if (names[0] !== names[1]) errs.push(`names of ${kind}s ${names[0]} vs ${names[1]}`);
    else la[kind].forEach(([n, v], i) => errs.push(...unequal(v, lb[kind][i][1], `${kind} ${n}`)));
  }
  const own = [newBytes, committedBytes].map((x) => OWN_WRITER.test(parseGlb(x).json.asset?.generator ?? ''));
  if (own[0] !== own[1]) errs.push('written by another program');
  if (own[0] && own[1]) errs.push(...moved(newBytes, committedBytes));
  return errs;
}

// by name, not by address: an address through a link would make the check do nothing
if (/(^|[\\/])compare_glb(\.mjs)?$/.test(process.argv[1] ?? '')) {
  const files = process.argv.slice(2).map((f) => new Uint8Array(readFileSync(f)));
  const errs = differences(files[0], files[1]);
  const m = inspectGlb(files[0]);
  console.log(errs.length ? `differs: ${errs.join('; ')}` : `same metrics, materials and labels: ${m.triangles} triangles, ${m.draw_calls} draw calls`);
  process.exit(errs.length ? 1 : 0);
}
