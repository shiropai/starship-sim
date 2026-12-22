// C62 scan scope (D-84, G-12 review 1 item 6; spec §15.4: "網站上每個數值都有來源，
// 或標示 unverified、未公開、依照片估計（含 C39–C40 模型尺寸）").
// The C73/C86/C94 audits scan the parameter files in tests/support/data_audit.ts
// DATA_FILES. The model dimension table data/models/dimensions.yaml has its own
// schema (no status), so it is scanned here: every number in its `dimensions`
// map must either copy a value from a data file (`from`, same value and unit,
// and the target is not design or unverified) or be a photo estimate whose
// photo is listed with a URL and whose scale basis, measurement and uncertainty
// are written, or be a modelling convention whose source is cited and whose
// note says the real value is not published (the Raptor bell fraction, NASA
// SP-8120). Entries with none of these are counted.
// Pass (this part of C62): that count is 0, and the source fixes below (items 1-4) hold.
// Dimensions copied from a flagged value (unofficial, simulated or resting on
// one) are reported, so the page can show the flag next to the model size.
// Each rule has a counterexample that it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';
import { auditParams, lookup } from '../../web/src/data/audit';
import { DATA_FILES, auditDataFile, dataDoc } from '../support/data_audit';

const root = fileURLToPath(new URL('../../', import.meta.url));
const dimsDoc = parse(readFileSync(`${root}data/models/dimensions.yaml`, 'utf8'));

type Obj = Record<string, unknown>;
const isObj = (v: unknown): v is Obj => typeof v === 'object' && v !== null && !Array.isArray(v);

/** Where a `from` path is found among the data files (must be exactly one). */
function resolveFrom(path: string, docs: Record<string, unknown>): { file: string; node: unknown }[] {
  return Object.entries(docs)
    .map(([file, d]) => ({ file, node: lookup(d, path) }))
    .filter((h) => h.node !== undefined);
}

/** C62 rules for the dimension table: returns the entries that break them. */
export function scanDimensions(dims: unknown, photos: unknown, docs: Record<string, unknown>): string[] {
  const errs: string[] = [];
  if (!isObj(dims)) return ['dimensions: not a mapping'];
  const ph = isObj(photos) ? photos : {};
  for (const [k, d] of Object.entries(dims)) {
    if (!isObj(d)) {
      errs.push(`${k}: bare entry without value/unit/source`);
      continue;
    }
    if (typeof d.value !== 'number' || !Number.isFinite(d.value)) errs.push(`${k}: value is not a number`);
    if (typeof d.unit !== 'string' || d.unit.length === 0) errs.push(`${k}: no unit`);
    const hasFrom = typeof d.from === 'string';
    const est = d.photo_estimate;
    const conv = d.convention;
    if ([hasFrom, isObj(est), isObj(conv)].filter(Boolean).length !== 1) {
      errs.push(`${k}: needs exactly one of from (a data-file value), photo_estimate or convention`);
      continue;
    }
    if (isObj(conv)) {
      if (typeof conv.source !== 'string' || conv.source.length < 20) errs.push(`${k}: convention cites no source`);
      if (typeof conv.note !== 'string' || !/not published|unpublished|未公開/i.test(conv.note)) errs.push(`${k}: convention does not say the real value is unpublished`);
    } else if (hasFrom) {
      const hits = resolveFrom(d.from as string, docs);
      if (hits.length !== 1) {
        errs.push(`${k}: from ${String(d.from)} found in ${hits.length} data files`);
        continue;
      }
      const t = hits[0].node;
      if (!isObj(t) || !('value' in t)) {
        errs.push(`${k}: from ${String(d.from)} is not a value`);
        continue;
      }
      if (t.value !== d.value) errs.push(`${k}: ${String(d.value)} differs from ${hits[0].file}:${String(d.from)} = ${String(t.value)}`);
      if (t.unit !== d.unit) errs.push(`${k}: unit ${String(d.unit)} differs from ${String(t.unit)}`);
      if (t.status === 'design' || t.status === 'unverified') errs.push(`${k}: from ${String(d.from)}, which is ${String(t.status)}`);
    } else {
      const e = est as Obj;
      const p = ph[String(e.photo)];
      if (!isObj(p) || typeof p.url !== 'string' || !/^https?:\/\//.test(p.url)) errs.push(`${k}: photo ${String(e.photo)} is not listed with a URL`);
      for (const f of ['scale_basis', 'measurement', 'uncertainty'])
        if (typeof e[f] !== 'string' || (e[f] as string).length < 10) errs.push(`${k}: photo estimate states no ${f}`);
    }
  }
  return errs;
}

const docs = Object.fromEntries(DATA_FILES.map((f) => [`${f}.yaml`, dataDoc(f)]));

describe('C62 scan scope includes the model dimension table', () => {
  it('every model dimension has a source or the photo-estimate label (count 0)', () => {
    const errs = scanDimensions(dimsDoc.dimensions, dimsDoc.photos, docs);
    expect(errs).toEqual([]);
    const n = Object.keys(dimsDoc.dimensions).length;
    const vals = Object.values<Obj>(dimsDoc.dimensions);
    const fromCount = vals.filter((d) => typeof d.from === 'string').length;
    const convCount = vals.filter((d) => isObj(d.convention)).length;
    console.log(`C62 dimensions: ${n} entries, ${fromCount} from data files, ${n - fromCount - convCount} photo estimates, ${convCount} sourced conventions, 0 without source or label`);
    expect(n).toBeGreaterThan(0);
  });

  it('report only: dimensions copied from flagged values', () => {
    const flagged = new Map<string, string>();
    for (const f of DATA_FILES) for (const e of auditDataFile(f).flagged) flagged.set(e.path, e.status);
    const hits = Object.entries<Obj>(dimsDoc.dimensions)
      .filter(([, d]) => typeof d.from === 'string' && flagged.has(d.from as string))
      .map(([k, d]) => `${k} <- ${String(d.from)} (${flagged.get(d.from as string)})`);
    console.log(`C62 dimensions from flagged values: ${hits.length ? hits.join('; ') : 'none'}`);
  });

  describe('counterexamples are rejected', () => {
    const dims = () => structuredClone(dimsDoc.dimensions) as Record<string, Obj>;
    const run = (d: unknown, photos: unknown = dimsDoc.photos) => scanDimensions(d, photos, docs);
    const firstFrom = Object.keys(dimsDoc.dimensions).find((k) => typeof dimsDoc.dimensions[k].from === 'string') as string;
    const firstEst = Object.keys(dimsDoc.dimensions).find((k) => isObj(dimsDoc.dimensions[k].photo_estimate)) as string;
    const firstUnverified = ((): [string, Obj] => {
      const walk = (n: unknown, path: string): [string, Obj] | undefined => {
        if (!isObj(n)) return undefined;
        if (n.status === 'unverified' && 'value' in n) return [path, n];
        for (const [k, v] of Object.entries(n)) {
          const hit = walk(v, path ? `${path}.${k}` : k);
          if (hit) return hit;
        }
        return undefined;
      };
      const hit = walk(docs['vehicle.yaml'], '');
      if (!hit || resolveFrom(hit[0], docs).length !== 1) throw new Error('no unverified vehicle value to test with');
      return hit;
    })();
    const cases: [string, () => string[]][] = [
      ['bare number', () => { const d = dims(); (d as Obj).loose = 3.2; return run(d); }],
      ['no source and no label', () => { const d = dims(); d.loose = { value: 3.2, unit: 'm' }; return run(d); }],
      ['both from and photo estimate', () => { const d = dims(); d[firstEst].from = d[firstFrom].from; return run(d); }],
      ['from an unknown path', () => { const d = dims(); d[firstFrom].from = 'super_heavy.no_such_value'; return run(d); }],
      ['value differs from the data file', () => { const d = dims(); d[firstFrom].value = (d[firstFrom].value as number) + 1; return run(d); }],
      ['unit differs from the data file', () => { const d = dims(); d[firstFrom].unit = 'ft'; return run(d); }],
      ['from an unverified value (same value and unit as the target)', () => {
        const [path, node] = firstUnverified;
        const d = dims();
        d.loose = { value: node.value, unit: node.unit, from: path };
        const errs = run(d);
        expect(errs).toContain(`loose: from ${path}, which is unverified`);
        return errs;
      }],
      ['photo not listed', () => { const d = dims(); (d[firstEst].photo_estimate as Obj).photo = 'NO_SUCH_PHOTO'; return run(d); }],
      ['convention without a source', () => { const d = dims(); delete (d['raptor.bell_length_fraction'].convention as Obj).source; return run(d); }],
      ['convention not marked unpublished', () => { const d = dims(); (d['raptor.bell_length_fraction'].convention as Obj).note = 'Raptor bell length.'; return run(d); }],
      ['photo estimate without uncertainty', () => { const d = dims(); delete (d[firstEst].photo_estimate as Obj).uncertainty; return run(d); }],
    ];
    for (const [name, f] of cases) it(name, () => expect(f().length).toBeGreaterThan(0));
  });
});

// G-12 review 1 (docs/gemini/deliverables/G-12_C40_C62_audit.md, 給製作端的建議
// 1–4): the label fixes that the C62 pre-publication audit depends on. Each rule
// is general where it can be, and each has a counterexample that it rejects.
const UNOFFICIAL_HOSTS = ['wikipedia.org', 'fox26houston.com', 'nasaspaceflight.com', 'space.com', 'aviationweek.com', 'youtube.com', 'planet4589.org'];
const hostOf = (url: unknown) => (typeof url === 'string' ? url.replace(/^https?:\/\//, '').split('/')[0].toLowerCase() : '');

/** Item 1 (sources): encyclopedia, news and hobby pages are kind unofficial. */
export function mislabelledMediaSources(docsIn: Record<string, unknown>): string[] {
  const out: string[] = [];
  for (const [file, d] of Object.entries(docsIn)) {
    const srcs = isObj(d) && isObj(d.sources) ? d.sources : {};
    for (const [k, v] of Object.entries(srcs)) {
      if (!isObj(v)) continue;
      const h = hostOf(v.url);
      if (UNOFFICIAL_HOSTS.some((u) => h === u || h.endsWith(`.${u}`)) && v.kind !== 'unofficial') out.push(`${file}:${k} (${h}) is ${String(v.kind)}`);
    }
  }
  return out;
}

/** Walk every parameter (a mapping with value and status) of a document. */
function params(n: unknown, path: string, f: (p: string, node: Obj) => void): void {
  if (Array.isArray(n)) n.forEach((x, i) => params(x, `${path}[${i}]`, f));
  else if (isObj(n)) {
    if ('value' in n && typeof n.status === 'string') f(path, n);
    for (const [k, v] of Object.entries(n)) params(v, path ? `${path}.${k}` : k, f);
  }
}

/** Item 4 (ascent.yaml texts): a clause that calls a data value unofficial
 *  while that value is now sourced. Clauses are split at ; and brackets. */
export function staleUnofficialClaims(docIn: unknown, docsIn: Record<string, unknown>): string[] {
  const out: string[] = [];
  params(docIn, '', (p, node) => {
    for (const field of ['search_log', 'replace_with', 'evidence', 'method', 'note']) {
      const text = node[field];
      if (typeof text !== 'string') continue;
      for (const clause of text.split(/[;()]/)) {
        if (!/\bunofficial\b/.test(clause) || /\bsourced\b|no longer/.test(clause)) continue;
        for (const m of clause.matchAll(/\b[a-z_][a-z0-9_]*(?:\.[a-z0-9_]+)+/g)) {
          const hits = resolveFrom(m[0], docsIn);
          const t = hits.length === 1 ? hits[0].node : undefined;
          if (isObj(t) && t.status === 'sourced') out.push(`${p}.${field}: calls ${m[0]} unofficial, but it is sourced`);
        }
      }
    }
  });
  return out;
}

const S3_REMOVED = [
  'raptor.family.mixture_ratio', 'raptor.family.chamber_pressure_2019', 'raptor.family.nozzle_area_ratio_booster',
  'raptor.raptor3.thrust_sl', 'raptor.raptor3.dry_mass', 'raptor.rvac3.thrust_vac',
  'raptor.raptor2.thrust_sl', 'raptor.raptor2.dry_mass', 'raptor.rvac2.thrust_vac',
];

describe('G-12 review 1 label fixes (C62 pre-publication audit)', () => {
  it('item 1: Wikipedia, news and hobby sources are kind unofficial', () => {
    expect(mislabelledMediaSources(docs)).toEqual([]);
    const clone = structuredClone(docs) as Record<string, Obj>;
    ((clone['sensors.yaml'].sources as Obj).FOX26_F4 as Obj).kind = 'secondary';
    ((clone['vehicle.yaml'].sources as Obj).S3 as Obj).kind = 'secondary';
    expect(mislabelledMediaSources(clone)).toHaveLength(2);
  });

  it('item 1: the Ship tile heat-sensor basis is unofficial, with its record', () => {
    const tile = (docs['sensors.yaml'] as { sensors: Obj[] }).sensors.find((x) => x.id === 'ss_tile_temp_windward') as Obj;
    const b = tile.basis as Obj;
    expect(b.status).toBe('unofficial');
    for (const f of ['timestamp', 'retrieved', 'search_log']) expect(typeof b[f]).toBe('string');
    // The old note said range and noise were still design; they are analog (C79).
    expect(String(b.note)).not.toMatch(/仍為 design|still design/i);
    expect(String(b.note)).toContain('【非正規】');
    expect((tile.range_max as Obj).status).toBe('analog');
  });

  it('item 2: an unofficial basis is flagged (C86), and a sourced one is not', () => {
    const doc = (status: string) => ({
      sources: { FAKE_NEWS: { title: 'A news page', url: 'https://www.example.com/a', kind: 'unofficial' } },
      sensor: {
        range: { value: 1, unit: 'm', status: 'analog', kind: 'physical', analog_of: 'x', sources: [] },
        basis: status === 'unofficial'
          ? { status, sources: ['FAKE_NEWS'], timestamp: 'quote', retrieved: '2026-12-18', search_log: 'searched' }
          : { status, sources: ['FAKE_NEWS'] },
      },
    });
    const flaggedPaths = (st: string) => auditParams(doc(st)).flagged.map((e) => e.path);
    expect(flaggedPaths('unofficial')).toContain('sensor.basis');
    expect(flaggedPaths('sourced')).not.toContain('sensor.basis');
    const real = auditDataFile('sensors').flagged.filter((e) => /\.basis$/.test(e.path));
    expect(real.length).toBeGreaterThan(0);
  });

  it('item 3: the nine parameters with a primary source no longer cite Wikipedia S3', () => {
    const citesS3OrNoPrimary = (v: unknown) => {
      const srcs = (v as Obj).sources as Record<string, Obj>;
      return S3_REMOVED.filter((p) => {
        const s = ((lookup(v, p) as Obj).sources ?? []) as string[];
        return s.includes('S3') || !s.some((k) => ['primary', 'standard'].includes(String(srcs[k]?.kind)));
      });
    };
    expect(citesS3OrNoPrimary(docs['vehicle.yaml'])).toEqual([]);
    const withS3 = structuredClone(docs['vehicle.yaml']) as Obj;
    (lookup(withS3, S3_REMOVED[0]) as Obj).sources = ['FAA_APPG', 'S3'];
    expect(citesS3OrNoPrimary(withS3)).toEqual([S3_REMOVED[0]]);
    const onlyS3 = structuredClone(docs['vehicle.yaml']) as Obj;
    (lookup(onlyS3, S3_REMOVED[3]) as Obj).sources = ['S3'];
    expect(citesS3OrNoPrimary(onlyS3)).toEqual([S3_REMOVED[3]]);
  });

  it('report only: sourced parameters that still list an unofficial source next to a primary one', () => {
    const rows: string[] = [];
    for (const [file, d] of Object.entries(docs)) {
      const srcs = (isObj(d) && isObj(d.sources) ? d.sources : {}) as Record<string, Obj>;
      params(d, '', (p, n) => {
        const s = Array.isArray(n.sources) ? (n.sources as string[]) : [];
        const kinds = s.map((k) => String(srcs[k]?.kind));
        if (n.status === 'sourced' && kinds.includes('unofficial') && kinds.some((k) => k === 'primary' || k === 'standard')) rows.push(`${file}:${p}`);
      });
    }
    console.log(`G-12 sourced + unofficial co-citations: ${rows.length ? rows.join('; ') : 'none'}`);
  });

  it('item 4: ascent.yaml no longer calls a sourced value unofficial', () => {
    expect(staleUnofficialClaims(docs['ascent.yaml'], docs)).toEqual([]);
    const lat = lookup(docs['ascent.yaml'], 'initial_state.latitude') as Obj;
    expect(String(lat.replace_with)).not.toMatch(/sourced pad latitude/i);
    // Counterexamples: the two texts as they stood on main before D-84.
    const old = {
      initial_state: { latitude: { value: 26.048, unit: 'deg', status: 'simulated', search_log: 'derived from the pad latitude (unofficial, see launch_site.starbase_latitude) and the published inclination.' } },
      dry_mass_scan: { max: { value: 400000, unit: 'kg', status: 'design', evidence: 'Initial mass = dry mass + propellant load (ship.propellant_mass for V2, unofficial; ship.propellant_mass_block3 for V3, sourced).' } },
    };
    expect(staleUnofficialClaims(old, docs)).toHaveLength(2);
  });

  it('report only: other data files with a sourced value called unofficial', () => {
    const rows = Object.entries(docs).filter(([f]) => f !== 'ascent.yaml').flatMap(([f, d]) => staleUnofficialClaims(d, docs).map((r) => `${f}:${r}`));
    console.log(`G-12 stale unofficial wording elsewhere: ${rows.length ? rows.join('; ') : 'none'}`);
  });
});
