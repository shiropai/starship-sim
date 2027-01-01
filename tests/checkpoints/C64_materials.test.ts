// C64 (specification 16.9; ruling 126 K2, K3, K8) — shared PBR materials and masks.
// Pass: (1) data/models/materials.yaml: a colour is either an entry of the public
// list (basis analog) or a drawing choice (basis schematic), every number is within
// 0 to 1, no two masks share a channel, every layer exists; (2) in the delivered
// engine models, read from the GLB, every mesh node says what its shape rests on
// and every material is one of the shared ones with its values and label, without
// pictures; (3) the mask rule gives the bare material at 0, the layer at 1, the
// linear mix between, and puts the later layer on top; (4) the program that compares
// a rebuilt model with the delivered one finds another colour, metalness, roughness,
// label, name or place of a material (ruling 141, section 6). Counterexamples: a schematic
// node without its words, a node that says "sourced" without a source, a colour of
// a model's own.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { differences } from '../../tools/cad/compare_glb.mjs';
import { parseGlb } from '../../tools/cad/glb_inspect.mjs';
import { type Surface, layered } from '../../web/src/scene/materials';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const load = (p: string) => parse(readFileSync(root(p), 'utf8'));
const shared = load('data/models/materials.yaml');
const colours = load('data/reference/materials/sources.yaml').colours;
const engine = load('data/models/engine_exterior.yaml');

type Material = { color: { from?: string; rgb?: number[] }; metallic: number; roughness: number; basis: string; note: string };
const colourOf = (m: Material): number[] => (m.color.from ? colours[m.color.from]?.rgb : m.color.rgb) ?? [];
const share = (x: unknown) => typeof x === 'number' && x >= 0 && x <= 1;

function materialFaults(name: string, m: Material): string[] {
  const c = colourOf(m);
  return [
    ...(c.length === 3 && c.every(share) ? [] : [`${name}: colour`]),
    ...(share(m.metallic) && share(m.roughness) ? [] : [`${name}: metallic or roughness`]),
    ...((m.color.from ? 'analog' : 'schematic') === m.basis ? [] : [`${name}: basis`]),
    ...(m.note?.length > 10 ? [] : [`${name}: note`]),
  ];
}

type Extras = { basis?: string; note?: string; source?: string };
const WORDS: Record<string, string> = { schematic: '示意，非真實幾何', convention: '慣例', photo_estimate: '照片估計' };
function nodeFaults(name: string, x: Extras = {}): string[] {
  if (x.basis === 'sourced') return x.source ? [] : [`${name}: sourced without a source`];
  const words = WORDS[x.basis ?? ''];
  if (!words) return [`${name}: basis ${x.basis}`];
  return x.note?.includes(words) ? [] : [`${name}: does not say ${words}`];
}

type Glb = { meshes?: { primitives: { attributes: Record<string, number>; indices: number }[] }[]; accessors?: { bufferView: number }[]; bufferViews?: { byteOffset: number }[]; nodes: { name: string; mesh?: number; translation?: number[]; rotation?: number[]; scale?: number[]; matrix?: number[]; extras?: Extras }[]; images?: { uri?: string }[]; materials: { name: string; extras?: Record<string, string>; pbrMetallicRoughness: { baseColorFactor: number[]; metallicFactor?: number; roughnessFactor?: number } }[] };
function glbMaterialFaults(g: Glb): string[] {
  return g.materials.flatMap((m) => {
    const want: Material | undefined = shared.materials[m.name];
    if (!want) return [`${m.name}: not a shared material`];
    const p = m.pbrMetallicRoughness;
    const got = [...p.baseColorFactor.slice(0, 3), p.metallicFactor ?? 1, p.roughnessFactor ?? 1];
    const same = [...colourOf(want), want.metallic, want.roughness].every((v, i) => Math.abs(v - got[i]) < 1e-6);
    return [...(same ? [] : [`${m.name}: other values`]), ...(m.extras?.color_label === shared.labels[want.basis] ? [] : [`${m.name}: label`])];
  });
}

describe('C64 shared materials', () => {
  const layers = shared.masks.map((m: { name: string; layer: string | Material }) => [m.name, typeof m.layer === 'string' ? shared.materials[m.layer] : m.layer] as const);

  it('say for every colour where it is from', () => {
    const all = [...Object.entries(shared.materials as Record<string, Material>), ...layers];
    expect(all.length).toBeGreaterThan(5);
    expect(all.flatMap(([n, m]) => materialFaults(n, m))).toEqual([]);
    const steel = shared.materials.vehicle_steel;
    expect(materialFaults('x', { ...steel, color: { rgb: [0.5, 0.5, 0.5] } })).toEqual(['x: basis']);
    expect(materialFaults('x', { ...steel, color: { from: 'nowhere' } })).toEqual(['x: colour']);
  });

  it('have one mask per channel', () => {
    const channels = [...shared.masks.map((m: { channel: string }) => m.channel), shared.unused_channel];
    expect([...channels].sort()).toEqual(['a', 'b', 'g', 'r']);
    for (const m of shared.masks) expect(m.amount.length, m.name).toBeGreaterThan(10);
  });

  for (const name of ['raptor3', 'rvac3']) {
    it(`are the only ones in the ${name} model, and every part says what it rests on`, () => {
      const g = parseGlb(new Uint8Array(readFileSync(root(`web/public/models/${name}_exterior.glb`)))).json as Glb;
      const parts = g.nodes.filter((n) => n.mesh !== undefined);
      expect(parts.map((n) => n.name).sort()).toEqual(Object.keys(engine.nodes).filter((n) => engine.nodes[n].engines?.includes(name) ?? true).sort());
      for (const n of parts) expect(n.extras).toEqual({ label: engine.nodes[n.name].label, basis: engine.nodes[n.name].basis, note: engine.nodes[n.name].note });
      expect(parts.flatMap((n) => nodeFaults(n.name, n.extras))).toEqual([]);
      expect(glbMaterialFaults(g)).toEqual([]);
      // pictures only for shade and relief (C122 K7), made from the model; none for the colour
      for (const m of g.materials) expect(Object.keys(m.pbrMetallicRoughness).sort()).toEqual(['baseColorFactor', 'metallicFactor', 'roughnessFactor']);
      expect((g.images ?? []).map((i) => i.uri)).toEqual([`${name}_exterior_ao.png`]);
      const painted = structuredClone(g);
      painted.materials[0].pbrMetallicRoughness.baseColorFactor[0] = 0.1;
      expect(glbMaterialFaults(painted)).toHaveLength(1);
    });
  }

  it('finds a part without its words and one that claims a source', () => {
    expect(nodeFaults('x', { basis: 'schematic', note: '' })).toHaveLength(1);
    expect(nodeFaults('x', { basis: 'sourced', note: '官方' })).toHaveLength(1);
    expect(nodeFaults('x', undefined)).toHaveLength(1);
  });
});

describe('C64 masks', () => {
  const steel: Surface = { color: [0.6, 0.5, 0.4], metallic: 1, roughness: 0.3 };
  const ice: Surface = { color: [0.8, 0.9, 1], metallic: 0, roughness: 0.9 };
  const soot: Surface = { color: [0, 0, 0], metallic: 0, roughness: 1 };

  it('mix in proportion to picture and amount', () => {
    expect(layered(steel, [{ surface: ice, mask: 1, amount: 0 }])).toEqual(steel);
    expect(layered(steel, [{ surface: ice, mask: 1, amount: 1 }])).toEqual(ice);
    const half = layered(steel, [{ surface: ice, mask: 0.5, amount: 0.5 }]);
    expect(half.metallic).toBeCloseTo(0.75, 12);
    expect(half.color[0]).toBeCloseTo(0.65, 12);
  });

  it('put the later layer on top and refuse shares outside 0 to 1', () => {
    const [a, b] = [{ surface: ice, mask: 1, amount: 1 }, { surface: soot, mask: 1, amount: 1 }];
    expect(layered(steel, [a, b])).toEqual(soot);
    expect(layered(steel, [b, a])).toEqual(ice);
    for (const bad of [-0.1, 1.1, NaN]) expect(() => layered(steel, [{ surface: ice, mask: bad, amount: 1 }])).toThrow(RangeError);
  });
});

describe('C64 a rebuilt model must have the materials and labels of the delivered one', () => {
  const bytes = new Uint8Array(readFileSync(root('web/public/models/raptor3_exterior.glb')));
  const again = (change: (g: Glb) => void): Uint8Array => {
    const { json, bin } = parseGlb(bytes) as { json: Glb; bin: Uint8Array };
    change(json);
    const text = new TextEncoder().encode(JSON.stringify(json));
    const chunk = new Uint8Array(Math.ceil(text.length / 4) * 4).fill(0x20);
    chunk.set(text);
    const out = new Uint8Array(12 + 8 + chunk.length + 8 + bin.length);
    const head = new DataView(out.buffer);
    [0x46546c67, 2, out.length, chunk.length, 0x4e4f534a].forEach((v, i) => head.setUint32(4 * i, v, true));
    out.set(chunk, 20);
    head.setUint32(20 + chunk.length, bin.length, true);
    head.setUint32(24 + chunk.length, 0x004e4942, true);
    out.set(bin, 28 + chunk.length);
    return out;
  };

  it('finds no difference in the same model, or where only the seventh decimal moved', () => {
    expect(differences(bytes, bytes)).toEqual([]);
    expect(differences(again((g) => { g.materials[0].pbrMetallicRoughness.roughnessFactor! += 1e-7; }), bytes)).toEqual([]);
    expect(differences(again((g) => { g.materials[0].pbrMetallicRoughness.metallicFactor = 1; }), bytes)).toEqual([]); // the default, written out
  });

  it('finds a part that was moved by 1 mm, as a whole or by its points, and other triangles (ruling 145)', () => {
    const pipe = (g: Glb) => g.nodes.find((n) => n.name === 'pipe')!;
    const placed: [string, (g: Glb) => void][] = [
      ['pipe translation', (g) => { pipe(g).translation![0] += 0.001; }],
      ['pipe rotation', (g) => { pipe(g).rotation = [0, 1, 0, 0]; }],
      ['pipe scale', (g) => { pipe(g).scale = [1.001, 1.001, 1.001]; }],
      ['raptor3 translation', (g) => { g.nodes.find((n) => n.name === 'raptor3')!.translation = [0.001, 0, 0]; }],
      ['raptor3 matrix', (g) => { g.nodes.find((n) => n.name === 'raptor3')!.matrix = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0.001, 0, 0, 1]; }],
    ];
    for (const [what, change] of placed) expect(differences(again(change), bytes), what).toContainEqual(expect.stringContaining(what));
    expect(differences(again((g) => { pipe(g).rotation = [0, 0, 0, 1]; pipe(g).scale = [1, 1, 1]; }), bytes)).toEqual([]);     // the defaults, written out
    const edited = (attribute: string, edit: (dv: DataView, at: number) => void) => {
      const copy = new Uint8Array(bytes);
      const { json } = parseGlb(copy) as { json: Required<Glb> };
      const { attributes, indices } = json.meshes[pipe(json).mesh!].primitives[0];
      const view = json.accessors[attribute === 'indices' ? indices : attributes[attribute]].bufferView;
      const start = 28 + new DataView(copy.buffer).getUint32(12, true);
      edit(new DataView(copy.buffer), start + json.bufferViews[view].byteOffset);
      return differences(copy, bytes);
    };
    const add = (by: number) => (dv: DataView, at: number) => dv.setFloat32(at, dv.getFloat32(at, true) + by, true);
    expect(edited('POSITION', add(1e-6))).toEqual([]);
    for (const k of ['POSITION', 'NORMAL', 'TANGENT', 'TEXCOORD_0']) expect(edited(k, add(0.001))).toContainEqual(expect.stringContaining(`pipe ${k}`));
    expect(edited('indices', (dv, at) => dv.setUint16(at, dv.getUint16(at, true) + 1, true))).toContainEqual(expect.stringContaining('pipe indices'));
  });

  const changes: [string, (g: Glb) => void][] = [
    ['colour', (g) => { g.materials[0].pbrMetallicRoughness.baseColorFactor[1] += 0.01; }],
    ['metalness', (g) => { g.materials[0].pbrMetallicRoughness.metallicFactor = 0; }],
    ['roughness', (g) => { g.materials[0].pbrMetallicRoughness.roughnessFactor = 0.4; }],
    ['name of the material', (g) => { g.materials[0].name = 'metal'; }],
    ['label of the material', (g) => { g.materials[0].extras!.color_label = '實測'; }],
    ['no label on the material', (g) => { delete g.materials[0].extras; }],
    ['label of a part', (g) => { g.nodes[0].extras!.note = '真實幾何'; }],
    ['no label on a part', (g) => { delete g.nodes[0].extras; }],
    ['basis of a part', (g) => { g.nodes[0].extras!.basis = 'sourced'; }],
    ['a second material', (g) => { g.materials.push({ ...g.materials[0], name: 'other' }); }],
  ];
  it.each(changes)('finds another %s', (_, change) => {
    expect(differences(again(change), bytes).length).toBeGreaterThan(0);
  });
});
