// C74 — CI regenerates offline results (spec §16.3, review 1 P2-2).
// Pass: the CI workflow has an `offline` job that installs tools/requirements
// and runs tools/regenerate_offline.py, which reruns every generator (NASA CEA
// and Cantera tables, CoolProp sub-cooling study, Sutton–Graves/Fay–Riddell,
// NRLMSISE-00 BLOCK DATA from the pinned NASA SPDF source, the C13 ONERA M6
// comparison from the committed SU2 surface solution) and fails if a
// committed result differs; and every committed output, input and generator
// still has the SHA-256 recorded in data/reports/offline_manifest.json, so a
// hand edit of a generated file fails even in runs without Python.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, it } from 'vitest';

const root = fileURLToPath(new URL('../../', import.meta.url));

it('C74 CI reruns the offline generators', () => {
  const ci = readFileSync(`${root}.github/workflows/ci.yml`, 'utf8');
  expect(ci).toMatch(/\n  offline:\n/);
  expect(ci).toMatch(/pip install -r tools\/requirements\.txt/);
  expect(ci).toMatch(/python -I tools\/regenerate_offline\.py/);
  const script = readFileSync(`${root}tools/regenerate_offline.py`, 'utf8');
  for (const g of ['combustion_table.py', 'raptor_l1_tables.py', 'rvac_cf_table.py', 'fay_riddell_compare.py', 'subcooling_cstar.py', 'msis_blockdata_to_rust.py', 'cfd/c13/compare.py'])
    expect(script, g).toContain(g);
});

it('C74 committed offline files match the manifest', () => {
  const m = JSON.parse(readFileSync(`${root}data/reports/offline_manifest.json`, 'utf8'));
  const files = Object.entries(m.files as Record<string, string>);
  expect(files.length).toBeGreaterThanOrEqual(15);
  for (const [f, sha] of files) {
    expect(createHash('sha256').update(readFileSync(`${root}${f}`)).digest('hex'), `${f} changed without rerunning tools/regenerate_offline.py --update-manifest`).toBe(sha);
  }
  expect(m.msis_source.sha256).toMatch(/^[0-9a-f]{64}$/);
});
