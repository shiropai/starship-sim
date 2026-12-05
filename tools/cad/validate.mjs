// C63: validate binary glTF files with the Khronos glTF validator.
// Usage: node tools/cad/validate.mjs FILE.glb [...]; exits 1 on any error.
import { readFileSync } from 'node:fs';
import validator from 'gltf-validator';

let bad = 0;
for (const f of process.argv.slice(2)) {
  const r = await validator.validateBytes(new Uint8Array(readFileSync(f)));
  const n = r.issues.numErrors;
  console.log(`${f}: ${n} errors, ${r.issues.numWarnings} warnings (validator ${r.validatorVersion})`);
  if (n > 0) bad++;
}
process.exit(bad ? 1 : 0);
