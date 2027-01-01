// C63 (M0, ruling 21): read a binary glTF (the deliverable itself, never a
// summary written by its generator) and measure it.
//
// inspectGlb(bytes) returns:
//   bbox_m            world-space bounding box [min, max] in metres (glTF
//                     units, every node transform applied to every vertex)
//   triangles         triangle count over all drawn primitives
//   draw_calls        drawn primitives (one per mesh primitive per node)
//   uv_in_unit_range  every TEXCOORD_0 value in [0, 1] (tolerance 1e-6)
//   uv_present        every primitive has TEXCOORD_0
//   tangents          every primitive has TANGENT
//   non_manifold_edges edges (after welding vertices closer than 1e-6 of the
//                     mesh diagonal) used by a number of triangles other than
//                     2, counted per mesh over all its primitives (0 for
//                     closed solids)
//   nodes             node names
//   file_bytes        size of the file
// Only what glTF 2.0 defines is used (Khronos spec §3.5 nodes, §3.6 binary
// data, §3.7.2 meshes); no third-party parser.

const COMPONENTS = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4, MAT4: 16 };
const TYPED = { 5120: Int8Array, 5121: Uint8Array, 5122: Int16Array, 5123: Uint16Array, 5125: Uint32Array, 5126: Float32Array };

export function parseGlb(bytes) {
  const dv = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (dv.getUint32(0, true) !== 0x46546c67) throw new Error('not a GLB (magic)');
  if (dv.getUint32(4, true) !== 2) throw new Error('glTF version is not 2');
  let off = 12;
  let json = null;
  let bin = null;
  while (off < bytes.byteLength) {
    const len = dv.getUint32(off, true);
    const type = dv.getUint32(off + 4, true);
    const data = bytes.subarray(off + 8, off + 8 + len);
    if (type === 0x4e4f534a) json = JSON.parse(new TextDecoder().decode(data));
    else if (type === 0x004e4942) bin = data;
    off += 8 + len;
  }
  if (!json) throw new Error('GLB has no JSON chunk');
  return { json, bin };
}

function accessor(g, bin, i) {
  const a = g.accessors[i];
  const n = COMPONENTS[a.type];
  const T = TYPED[a.componentType];
  const out = new Float64Array(a.count * n);
  if (a.bufferView === undefined) return { n, data: out };
  const bv = g.bufferViews[a.bufferView];
  const base = bin.byteOffset + (bv.byteOffset ?? 0) + (a.byteOffset ?? 0);
  const stride = bv.byteStride ?? n * T.BYTES_PER_ELEMENT;
  const dv = new DataView(bin.buffer);
  const get = {
    5120: (o) => dv.getInt8(o), 5121: (o) => dv.getUint8(o), 5122: (o) => dv.getInt16(o, true),
    5123: (o) => dv.getUint16(o, true), 5125: (o) => dv.getUint32(o, true), 5126: (o) => dv.getFloat32(o, true),
  }[a.componentType];
  for (let k = 0; k < a.count; k++) for (let c = 0; c < n; c++) out[k * n + c] = get(base + k * stride + c * T.BYTES_PER_ELEMENT);
  return { n, data: out };
}

const mul = (a, b) => {
  const r = new Array(16).fill(0);
  for (let i = 0; i < 4; i++) for (let j = 0; j < 4; j++) for (let k = 0; k < 4; k++) r[j * 4 + i] += a[k * 4 + i] * b[j * 4 + k];
  return r;
};
function local(node) {
  if (node.matrix) return node.matrix;
  const [x, y, z, w] = node.rotation ?? [0, 0, 0, 1];
  const [sx, sy, sz] = node.scale ?? [1, 1, 1];
  const [tx, ty, tz] = node.translation ?? [0, 0, 0];
  // Column-major TRS (glTF spec §3.5.3).
  return [
    (1 - 2 * (y * y + z * z)) * sx, 2 * (x * y + z * w) * sx, 2 * (x * z - y * w) * sx, 0,
    2 * (x * y - z * w) * sy, (1 - 2 * (x * x + z * z)) * sy, 2 * (y * z + x * w) * sy, 0,
    2 * (x * z + y * w) * sz, 2 * (y * z - x * w) * sz, (1 - 2 * (x * x + y * y)) * sz, 0,
    tx, ty, tz, 1,
  ];
}

/**
 * World positions [m] of the vertices of every named node that has a mesh:
 * name -> [[x, y, z], …].
 */
export function nodePoints(bytes) {
  const { json: g, bin } = parseGlb(bytes);
  const out = {};
  const visit = (ni, parent) => {
    const node = g.nodes[ni];
    const m = mul(parent, local(node));
    if (node.mesh !== undefined && node.name) {
      out[node.name] = g.meshes[node.mesh].primitives.flatMap((prim) => {
        const p = accessor(g, bin, prim.attributes.POSITION).data;
        return Array.from({ length: p.length / 3 }, (_, k) => [0, 1, 2].map((c) => m[c] * p[3 * k] + m[4 + c] * p[3 * k + 1] + m[8 + c] * p[3 * k + 2] + m[12 + c]));
      });
    }
    for (const c of node.children ?? []) visit(c, m);
  };
  const I = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
  for (const ni of g.scenes?.[g.scene ?? 0]?.nodes ?? []) visit(ni, I);
  return out;
}

export function inspectGlb(bytes) {
  const { json: g, bin } = parseGlb(bytes);
  const min = [Infinity, Infinity, Infinity];
  const max = [-Infinity, -Infinity, -Infinity];
  let triangles = 0;
  let drawCalls = 0;
  let uvOk = true;
  let uvPresent = true;
  let tangents = true;
  let nonManifold = 0;
  const names = [];
  const scene = g.scenes?.[g.scene ?? 0];
  const visit = (ni, parent) => {
    const node = g.nodes[ni];
    if (node.name) names.push(node.name);
    const m = mul(parent, local(node));
    if (node.mesh !== undefined) {
      // Edges are counted over the whole mesh (all its primitives): a CAD
      // export writes every B-rep face as its own primitive, and only the
      // union of the faces is closed.
      const edges = new Map();
      const key = new Map();
      let meshDiag = 0;
      for (const prim of g.meshes[node.mesh].primitives) {
        const a = g.accessors[prim.attributes.POSITION];
        if (a.min && a.max) meshDiag = Math.max(meshDiag, Math.hypot(a.max[0] - a.min[0], a.max[1] - a.min[1], a.max[2] - a.min[2]) * Math.max(...[0, 1, 2].map((c) => Math.hypot(m[c], m[4 + c], m[8 + c]))));
      }
      const tol = Math.max(meshDiag * 1e-6, 1e-12);
      for (const prim of g.meshes[node.mesh].primitives) {
        drawCalls++;
        const pos = accessor(g, bin, prim.attributes.POSITION);
        const nv = pos.data.length / 3;
        const world = new Float64Array(nv * 3);
        for (let k = 0; k < nv; k++) {
          const [x, y, z] = [pos.data[3 * k], pos.data[3 * k + 1], pos.data[3 * k + 2]];
          for (let c = 0; c < 3; c++) {
            const v = m[c] * x + m[4 + c] * y + m[8 + c] * z + m[12 + c];
            world[3 * k + c] = v;
            if (v < min[c]) min[c] = v;
            if (v > max[c]) max[c] = v;
          }
        }
        const idx = prim.indices !== undefined ? accessor(g, bin, prim.indices).data : Float64Array.from({ length: nv }, (_, i) => i);
        if ((prim.mode ?? 4) === 4) triangles += idx.length / 3;
        if (prim.attributes.TEXCOORD_0 === undefined) uvPresent = false;
        else for (const u of accessor(g, bin, prim.attributes.TEXCOORD_0).data) if (u < -1e-6 || u > 1 + 1e-6) uvOk = false;
        if (prim.attributes.TANGENT === undefined) tangents = false;
        // Weld coincident vertices (tolerance 1e-6 of the mesh diagonal).
        const weld = new Int32Array(nv);
        for (let k = 0; k < nv; k++) {
          const s = `${Math.round(world[3 * k] / tol)},${Math.round(world[3 * k + 1] / tol)},${Math.round(world[3 * k + 2] / tol)}`;
          if (!key.has(s)) key.set(s, key.size);
          weld[k] = key.get(s);
        }
        for (let t = 0; t + 2 < idx.length; t += 3) {
          const v = [weld[idx[t]], weld[idx[t + 1]], weld[idx[t + 2]]];
          for (const [a, b] of [[v[0], v[1]], [v[1], v[2]], [v[2], v[0]]]) {
            if (a === b) continue;
            const e = a < b ? `${a}_${b}` : `${b}_${a}`;
            edges.set(e, (edges.get(e) ?? 0) + 1);
          }
        }
      }
      for (const c of edges.values()) if (c !== 2) nonManifold++;
    }
    for (const c of node.children ?? []) visit(c, m);
  };
  const I = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
  for (const ni of scene?.nodes ?? []) visit(ni, I);
  return {
    bbox_m: [min, max],
    size_m: [max[0] - min[0], max[1] - min[1], max[2] - min[2]],
    triangles,
    draw_calls: drawCalls,
    uv_present: uvPresent,
    uv_in_unit_range: uvOk,
    tangents,
    non_manifold_edges: nonManifold,
    nodes: names,
    file_bytes: bytes.byteLength,
  };
}

/** What every drawn primitive holds: [name of its node, {attribute or 'indices': numbers, translation}]. */
export function primitiveData(bytes) {
  const { json: g, bin } = parseGlb(bytes);
  return g.nodes.filter((n) => n.mesh !== undefined).flatMap((n) => g.meshes[n.mesh].primitives.map((p) => [n.name, {
    translation: n.translation ?? [0, 0, 0],
    indices: [...accessor(g, bin, p.indices).data],
    ...Object.fromEntries(Object.entries(p.attributes).map(([k, i]) => [k, [...accessor(g, bin, i).data]])),
  }]));
}
