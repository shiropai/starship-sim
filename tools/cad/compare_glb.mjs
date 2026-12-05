// C63 (M0): compare a re-exported GLB with the committed deliverable by its
// measured metrics (CI rebuilds through the pinned Blender; byte equality is
// not expected across platforms). Extents within 0.5 %, triangle count
// within 1 %, same draw calls, node names, UV range, tangents and
// non-manifold edge count. Usage: node tools/cad/compare_glb.mjs NEW.glb COMMITTED.glb
import { readFileSync } from 'node:fs';
import { inspectGlb } from './glb_inspect.mjs';

const [a, b] = process.argv.slice(2).map((f) => inspectGlb(new Uint8Array(readFileSync(f))));
const errs = [];
a.size_m.forEach((v, i) => Math.abs(v / b.size_m[i] - 1) > 0.005 && errs.push(`size ${'xyz'[i]} ${v} vs ${b.size_m[i]}`));
if (Math.abs(a.triangles / b.triangles - 1) > 0.01) errs.push(`triangles ${a.triangles} vs ${b.triangles}`);
for (const k of ['draw_calls', 'uv_in_unit_range', 'tangents', 'non_manifold_edges']) if (a[k] !== b[k]) errs.push(`${k} ${a[k]} vs ${b[k]}`);
if ([...a.nodes].sort().join() !== [...b.nodes].sort().join()) errs.push(`nodes ${a.nodes} vs ${b.nodes}`);
console.log(errs.length ? `differs: ${errs.join('; ')}` : `same metrics: ${a.triangles} triangles, ${a.draw_calls} draw calls`);
process.exit(errs.length ? 1 : 0);
