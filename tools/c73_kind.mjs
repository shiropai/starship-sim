// C73 one-off migration (spec §16.1 rule 5): add kind: physical|numerical to
// every value object; a physical value with status design (or a calibrated
// value fitted with such an input) becomes unverified. Its old number moves to
// `placeholder`, which only mechanics-regression tests of 待補依據
// checkpoints may read (enforced by C73_first_principle.test.ts).
// Usage: node tools/c73_kind.mjs data/vehicle.yaml ...
import { readFileSync, writeFileSync } from 'node:fs';
import { parseDocument, isMap, isSeq, YAMLMap } from 'yaml';

const NUMERICAL = [
  /^raptor\.raptor3\.l0\.table_nodes$/,
  /^raptor\.raptor3\.selftest\./,
  /^sim\.(physics_dt|gnc_rate|coast_dt|max_time_scale_powered|max_time_scale_coast|cfd_gci_threshold|cfd_validation_mean_abs_dcp|snapshot_period)$/,
  /^monte_carlo\.runs$/,
  /^tolerances\./,
  /^limits\.flip_miss$/,
];
const FORCE_UNVERIFIED = new Set([]);

for (const file of process.argv.slice(2)) {
  const doc = parseDocument(readFileSync(file, 'utf8'));
  const changed = [];
  const visit = (node, path) => {
    if (isSeq(node)) {
      node.items.forEach((n, i) => {
        const id = isMap(n) && n.get('id');
        visit(n, id ? `${path}.${id}` : `${path}[${i}]`);
      });
      return;
    }
    if (!isMap(node)) return;
    if (node.has('value')) {
      const kind = NUMERICAL.some((r) => r.test(path)) ? 'numerical' : 'physical';
      if (!node.has('kind')) node.set('kind', kind);
      const status = node.get('status');
      if (kind === 'physical' && (status === 'design' || (status === 'calibrated' && FORCE_UNVERIFIED.has(path)))) {
        const old = node.get('value');
        node.set('status', 'unverified');
        node.set('placeholder', old);
        node.set('value', null);
        const why = status === 'design'
          ? 'C73: was a design value; a physical quantity needs a source or a derivation (spec §16.1).'
          : 'C73: was calibrated, but the fit used physical inputs that are now unverified (spec §16.1).';
        node.set('note', node.get('note') ? `${node.get('note')} ${why}` : why);
        changed.push(path);
      }
      for (const p of node.items) {
        const k = p.key.value;
        if (!['value', 'unit', 'status', 'sources', 'note', 'assumptions', 'kind', 'placeholder'].includes(k)) visit(p.value, `${path}.${k}`);
      }
      return;
    }
    for (const p of node.items) {
      const k = p.key.value;
      if (path === '' && (k === 'meta' || k === 'sources')) continue;
      visit(p.value, path ? `${path}.${k}` : k);
    }
  };
  visit(doc.contents, '');
  writeFileSync(file, doc.toString({ lineWidth: 0 }));
  console.log(file, changed.length, 'converted');
}
