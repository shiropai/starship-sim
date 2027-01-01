// C63: validate binary glTF files with the Khronos glTF validator.
// Pictures in files of their own are read from beside the model and checked too.
// Usage: node tools/cad/validate.mjs FILE.glb [...]; exits 1 on any error.
import { readFileSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';
import validator from 'gltf-validator';

let bad = 0;
for (const f of process.argv.slice(2)) {
  const beside = async (uri) => {
    if (basename(uri) !== uri) throw new Error(`${uri}: only files beside the model`);
    return new Uint8Array(readFileSync(join(dirname(f), uri)));
  };
  const r = await validator.validateBytes(new Uint8Array(readFileSync(f)), { externalResourceFunction: beside });
  const n = r.issues.numErrors;
  console.log(`${f}: ${n} errors, ${r.issues.numWarnings} warnings (validator ${r.validatorVersion})`);
  if (n > 0) bad++;
}
process.exit(bad ? 1 : 0);
