// C86 one-off migration (spec §16.1 rule 7): a value whose only sources are
// secondary (Wikipedia, media) is not "sourced" but "unofficial". Adds the
// retrieval date and an honest search log. Usage: node tools/c86_unofficial.mjs
import { readFileSync, writeFileSync } from 'node:fs';
import { parseDocument, isMap, isSeq } from 'yaml';
const file = 'data/vehicle.yaml';
const doc = parseDocument(readFileSync(file, 'utf8'));
const src = doc.toJS().sources;
const RETRIEVED = { S1: '2026-11-30', S2: '2026-11-30', S3: '2026-11-30', S5: '2026-11-30', S6: '2026-11-30', S10b: '2026-12-01', BENZINGA_2024: '2026-12-01' };
const LOG = 'Searched 2026-12-01: SpaceX official pages (Starship updates S3a; Flight 11 S5a; Flight 7 S6a; Flight 15 S10) give no number for this value; FAA documents checked only for the 2019 Raptor (FAA_APPG). NTRS and AIAA not yet searched for this value (C86 follow-up). Replace with a primary value when one is found.';
const changed = [];
const visit = (node, path) => {
  if (isSeq(node)) return node.items.forEach((x, i) => visit(x, `${path}[${i}]`));
  if (!isMap(node)) return;
  if (node.has('value')) {
    if (node.get('status') === 'sourced') {
      const ids = node.get('sources')?.toJSON?.() ?? [];
      if (ids.length > 0 && ids.every((id) => src[id]?.kind === 'secondary')) {
        node.set('status', 'unofficial');
        node.set('retrieved', ids.map((id) => RETRIEVED[id] ?? '2026-11-30').sort()[0]);
        node.set('search_log', LOG);
        changed.push(path);
      }
    }
    for (const p of node.items) if (isMap(p.value)) visit(p.value, `${path}.${p.key.value}`);
    return;
  }
  for (const p of node.items) { const k = p.key.value; if (!path && (k === 'meta' || k === 'sources')) continue; visit(p.value, path ? `${path}.${k}` : k); }
};
visit(doc.contents, '');
writeFileSync(file, doc.toString({ lineWidth: 0 }));
console.log(changed.length, 'converted:', changed.join(', '));
