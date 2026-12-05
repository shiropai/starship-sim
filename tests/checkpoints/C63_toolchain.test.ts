// C63 — CAD → Blender → glTF toolchain (spec §15.5).
// Pass: the committed sample part (web/public/models/sample_part.glb, built by
// tools/cad/pipeline.py: build123d CAD, then headless Blender) and its CAD-only
// export pass the Khronos glTF validator with 0 errors; the manifest records
// the route and tool versions; the pipeline falls back to the CAD export when
// Blender is absent (the CI job "cad" runs that route on a runner without
// Blender and validates its output).
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import validator from 'gltf-validator';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const manifest = JSON.parse(readFileSync(root('web/public/models/sample_part.manifest.json'), 'utf8'));

describe('C63 toolchain', () => {
  for (const f of ['sample_part.glb', 'sample_part_cad.glb']) {
    it(`${f} has no glTF validation errors`, async () => {
      const r = await validator.validateBytes(new Uint8Array(readFileSync(root(`web/public/models/${f}`))));
      expect(r.issues.numErrors).toBe(0);
    });
  }
  it('manifest records the route and versions', () => {
    expect(['cad+blender', 'cad-only']).toContain(manifest.route);
    expect(manifest.build123d).toMatch(/^\d+\.\d+/);
    if (manifest.route === 'cad+blender') expect(manifest.blender).toMatch(/^Blender /);
  });
  it('pipeline has the pure-CAD fallback and CI exercises it', () => {
    const p = readFileSync(root('tools/cad/pipeline.py'), 'utf8');
    expect(p).toContain('route = "cad+blender" if blender else "cad-only"');
    const ci = readFileSync(root('.github/workflows/ci.yml'), 'utf8');
    expect(ci).toContain('python -I tools/cad/pipeline.py out/cad');
    expect(ci).toContain('= cad-only');
  });
});
