// C63 (M0): check delivered GLB files against data/models/glb_checks.yaml.
// Usage: node tools/cad/check_glb.mjs [ROOT]   (exit 1 on an unexpected result)
import { readFileSync } from 'node:fs';
import { parse } from 'yaml';
import { inspectGlb } from './glb_inspect.mjs';

export function checkGlbFiles(root) {
  const cfg = parse(readFileSync(`${root}/data/models/glb_checks.yaml`, 'utf8'));
  const dims = parse(readFileSync(`${root}/data/models/dimensions.yaml`, 'utf8')).dimensions;
  const out = [];
  for (const [file, want] of Object.entries(cfg.files)) {
    const m = inspectGlb(new Uint8Array(readFileSync(`${root}/${file}`)));
    const failed = [];
    const rel = (a, b) => Math.abs(a / b - 1);
    if (want.size_m) want.size_m.forEach((v, i) => rel(m.size_m[i], v) > cfg.tolerance && failed.push(`size_${'xyz'[i]}`));
    if (want.height_from) {
      const keys = Array.isArray(want.height_from) ? want.height_from : [want.height_from];
      const h = keys.reduce((a, k) => a + dims[k].value, 0);
      if (rel(m.size_m[1], h) > cfg.tolerance) failed.push('height');
    }
    if (want.nodes) for (const n of want.nodes) if (!m.nodes.includes(n)) failed.push(`node ${n}`);
    for (const [k, v] of Object.entries(want.require ?? {})) if (m[k] !== v) failed.push(k);
    const known = (want.known_failures ?? []).map((k) => k.check);
    const unexpected = failed.filter((f) => !known.includes(f));
    const stale = known.filter((k) => !failed.includes(k));
    out.push({ file, metrics: m, failed, unexpected, stale });
  }
  return out;
}

if (process.argv[1] && process.argv[1].endsWith('check_glb.mjs')) {
  const res = checkGlbFiles(process.argv[2] ?? '.');
  let bad = 0;
  for (const r of res) {
    const { size_m, triangles, draw_calls, uv_in_unit_range, tangents, non_manifold_edges, file_bytes } = r.metrics;
    console.log(`${r.file}: size ${size_m.map((x) => x.toFixed(3)).join(' x ')} m, ${triangles} triangles, ${draw_calls} draw calls, uv01 ${uv_in_unit_range}, tangents ${tangents}, non-manifold ${non_manifold_edges}, ${file_bytes} B; failed [${r.failed}]`);
    if (r.unexpected.length || r.stale.length) bad++;
  }
  process.exit(bad ? 1 : 0);
}
