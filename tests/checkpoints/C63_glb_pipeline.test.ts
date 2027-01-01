// C63 — 3D pipeline and validation tools (M0, spec rev 347 §16.9, ruling 21).
// Pass: (1) the GLB inspector reads the delivered files themselves (never a
// generator's JSON) and every delivered file in data/models/glb_checks.yaml
// meets its checks (metres: extent within 0.5 % of the skeleton dimension;
// finished files: named nodes, UV in [0, 1], tangents, no non-manifold edge),
// with today's failures exactly the listed known failures; (2) the inspector
// catches each defect it exists for, on hand-built GLBs: a 1:1000 scale, an
// open surface (non-manifold edges), UV outside [0, 1], missing tangents,
// node transforms (translation and scale applied to vertices); (3) the
// finished sample part was made by the Blender route with the Blender
// version CI pins (5.3.0, SHA-256 checked in ci.yml); (4) the camera
// resection tool passes its self-test on synthetic images (reprojection RMS
// <= 1.5 sigma_pick in every trial, ruling 21 §4; CI reruns it); (5) the
// end-to-end self-test on Blender-rendered images passes for 3 cameras and
// sigma_pick 1 and 2 px: RMS <= 1.5 sigma_pick, silhouette IoU >= IoU_max =
// (A - P delta)/(A + P delta) with delta = sqrt 2 sigma_pick, Chamfer <=
// sqrt 2 sigma_pick (ruling 23; CI reruns it with the pinned Blender).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { inspectGlb } from '../../tools/cad/glb_inspect.mjs';
import { checkGlbFiles } from '../../tools/cad/check_glb.mjs';

const root = fileURLToPath(new URL('../../', import.meta.url)).replace(/\/$/, '');

/** Minimal GLB: one node (optional TRS) with one triangle-list primitive. */
function makeGlb(pos: number[], idx: number[], opts: { uv?: number[]; tangents?: boolean; scale?: number[]; translation?: number[] } = {}) {
  const parts: ArrayBuffer[] = [];
  const views: object[] = [];
  const accessors: object[] = [];
  let off = 0;
  const add = (arr: Float32Array | Uint32Array, type: string, comp: number, minmax = false) => {
    const n = type === 'VEC3' ? 3 : type === 'VEC2' ? 2 : type === 'VEC4' ? 4 : 1;
    views.push({ buffer: 0, byteOffset: off, byteLength: arr.byteLength });
    const acc: Record<string, unknown> = { bufferView: views.length - 1, componentType: comp, count: arr.length / n, type };
    if (minmax) {
      const mn = [0, 1, 2].map((c) => Math.min(...Array.from(arr).filter((_, i) => i % 3 === c)));
      const mx = [0, 1, 2].map((c) => Math.max(...Array.from(arr).filter((_, i) => i % 3 === c)));
      Object.assign(acc, { min: mn, max: mx });
    }
    accessors.push(acc);
    parts.push(arr.buffer as ArrayBuffer);
    off += arr.byteLength;
    return accessors.length - 1;
  };
  const attributes: Record<string, number> = { POSITION: add(new Float32Array(pos), 'VEC3', 5126, true) };
  if (opts.uv) attributes.TEXCOORD_0 = add(new Float32Array(opts.uv), 'VEC2', 5126);
  if (opts.tangents) attributes.TANGENT = add(new Float32Array((pos.length / 3) * 4).fill(1), 'VEC4', 5126);
  const indices = add(new Uint32Array(idx), 'SCALAR', 5125);
  const node: Record<string, unknown> = { mesh: 0, name: 'n' };
  if (opts.scale) node.scale = opts.scale;
  if (opts.translation) node.translation = opts.translation;
  const json = { asset: { version: '2.0' }, scene: 0, scenes: [{ nodes: [0] }], nodes: [node], meshes: [{ primitives: [{ attributes, indices }] }], accessors, bufferViews: views, buffers: [{ byteLength: off }] };
  let jb = new TextEncoder().encode(JSON.stringify(json));
  const jpad = (4 - (jb.length % 4)) % 4;
  jb = new Uint8Array([...jb, ...new Array(jpad).fill(0x20)]);
  const bin = new Uint8Array(off);
  let o = 0;
  for (const p of parts) { bin.set(new Uint8Array(p), o); o += p.byteLength; }
  const total = 12 + 8 + jb.length + 8 + bin.length;
  const out = new Uint8Array(total);
  const dv = new DataView(out.buffer);
  dv.setUint32(0, 0x46546c67, true); dv.setUint32(4, 2, true); dv.setUint32(8, total, true);
  dv.setUint32(12, jb.length, true); dv.setUint32(16, 0x4e4f534a, true); out.set(jb, 20);
  const b = 20 + jb.length;
  dv.setUint32(b, bin.length, true); dv.setUint32(b + 4, 0x004e4942, true); out.set(bin, b + 8);
  return out;
}

// Closed tetrahedron (every edge shared by 2 triangles).
const tetra = [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1];
const tetraIdx = [0, 2, 1, 0, 1, 3, 0, 3, 2, 1, 2, 3];

describe('C63 GLB pipeline (M0)', () => {
  it('delivered GLB files meet their checks; failures are exactly the known ones', () => {
    for (const r of checkGlbFiles(root)) {
      console.log(`C63: ${r.file}: size ${r.metrics.size_m.map((x: number) => x.toFixed(3)).join(' x ')} m, ${r.metrics.triangles} tris, ${r.metrics.draw_calls} draw calls, failed [${r.failed}]`);
      expect(r.unexpected, r.file).toEqual([]);
      expect(r.stale, r.file).toEqual([]);
    }
  });

  it('inspector applies node transforms and catches a 1:1000 scale', () => {
    const m = inspectGlb(makeGlb(tetra, tetraIdx, { translation: [5, 0, 0], scale: [2, 2, 2] }));
    expect(m.size_m).toEqual([2, 2, 2]);
    expect(m.bbox_m[0][0]).toBe(5);
    const mm = inspectGlb(makeGlb(tetra, tetraIdx, { scale: [0.001, 0.001, 0.001] }));
    expect(Math.abs(mm.size_m[1] / 1 - 1)).toBeGreaterThan(0.005);
  });

  it('inspector finds non-manifold edges, UV outside [0, 1] and missing tangents', () => {
    const closed = inspectGlb(makeGlb(tetra, tetraIdx, { uv: [0, 0, 1, 0, 0, 1, 0.5, 0.5], tangents: true }));
    expect(closed.non_manifold_edges).toBe(0);
    expect(closed.uv_in_unit_range).toBe(true);
    expect(closed.tangents).toBe(true);
    expect(closed.triangles).toBe(4);
    const open = inspectGlb(makeGlb(tetra, tetraIdx.slice(0, 9)));
    expect(open.non_manifold_edges).toBe(3);
    const badUv = inspectGlb(makeGlb(tetra, tetraIdx, { uv: [0, 0, 1.5, 0, 0, 1, 0.5, 0.5] }));
    expect(badUv.uv_in_unit_range).toBe(false);
    expect(badUv.tangents).toBe(false);
    for (const u of [Number.NaN, Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY]) {
      expect(inspectGlb(makeGlb(tetra, tetraIdx, { uv: [0, 0, u, 0, 0, 1, 0.5, 0.5] })).uv_in_unit_range, String(u)).toBe(false);
    }
  });

  it('finished sample part came from the pinned Blender route', () => {
    const man = JSON.parse(readFileSync(`${root}/web/public/models/sample_part.manifest.json`, 'utf8'));
    expect(man.route).toBe('cad+blender');
    expect(man.blender).toMatch(/^Blender 5\.3\.0/);
    const ci = readFileSync(`${root}/.github/workflows/ci.yml`, 'utf8');
    expect(ci).toContain('blender-5.3.0-linux-x64.tar.xz');
    expect(ci).toContain('dacb8264197a3f7fda6001285a5a506fc97ee943881261c2c3bd63c882f22e05');
    expect(ci).toContain('node tools/cad/check_glb.mjs');
  });

  it('camera resection self-test passed (RMS <= 1.5 sigma_pick in every trial)', () => {
    const r = JSON.parse(readFileSync(`${root}/data/reports/c63_resection_selftest.json`, 'utf8'));
    expect(r.threshold_rms_over_sigma).toBe(1.5);
    expect(r.cases.length).toBe(9);
    for (const c of r.cases) expect(c.worst_rms_over_sigma, `${c.mode} sigma ${c.sigma_pick_px}`).toBeLessThanOrEqual(1.5);
    expect(r.cases.some((c: { mode: string; points: number }) => c.mode === 'exif_f_4pt' && c.points === 4)).toBe(true);
    const ci = readFileSync(`${root}/.github/workflows/ci.yml`, 'utf8');
    expect(ci).toContain('python -I tools/cad/camera_resect.py');
  });

  it('end-to-end self-test on Blender-rendered images passed (ruling 23)', () => {
    const r = JSON.parse(readFileSync(`${root}/data/reports/c63_render_selftest.json`, 'utf8'));
    expect(r.cases.length).toBe(6);
    for (const c of r.cases) {
      const tag = `camera ${c.camera} sigma ${c.sigma_pick_px}`;
      expect(c.markers_visible, tag).toBeGreaterThanOrEqual(6);
      expect(c.rms_px, tag).toBeLessThanOrEqual(1.5 * c.sigma_pick_px);
      expect(c.chamfer_limit_px, tag).toBeCloseTo(Math.SQRT2 * c.sigma_pick_px, 3);
      expect(c.chamfer_px, tag).toBeLessThanOrEqual(c.chamfer_limit_px);
      expect(c.iou, tag).toBeGreaterThanOrEqual(c.iou_max);
    }
    const ci = readFileSync(`${root}/.github/workflows/ci.yml`, 'utf8');
    expect(ci).toContain('python -I tools/cad/render_selftest.py /tmp/blender/blender');
  });
});
