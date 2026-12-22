// D-62 (C64 data): audit of data/reference/dimensions/sources.yaml.
// Pass: every document has an https URL, title, publisher and date (PDFs also
// bytes and sha256); every dimension has a known status with its label; a
// sourced number appears in its quote (or its printed form does); the metric
// and imperial figures in each SpaceX quote agree; envelopes and secondary
// numbers are labelled; unverified entries carry no number and a search log of
// at least 3 places; every photo estimate points to an entry of
// data/models/dimensions.yaml that has a photo with a URL, a scale basis on an
// official dimension, a measurement and an uncertainty; derived numbers are
// recomputed here; the official numbers agree with data/vehicle.yaml (read
// independently); and every quantity named in D-62 is covered. Each audit has
// a counterexample that it must reject.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const src = parse(readFileSync(root('data/reference/dimensions/sources.yaml'), 'utf8'));
const repo = parse(readFileSync(root('data/models/dimensions.yaml'), 'utf8'));
const veh = parse(readFileSync(root('data/vehicle.yaml'), 'utf8'));
const at = (o: any, p: string) => p.split('.').reduce((a: any, k) => a?.[k], o);

const LABEL: Record<string, string | null> = {
  sourced: null,
  secondary: '【非正規】',
  envelope: '【類比】',
  photo_estimate: '依照片估計',
  derived: '【推導】',
  unverified: '【找不到】',
};

function auditDocuments(docs: any): string[] {
  const errs: string[] = [];
  for (const [id, d] of Object.entries<any>(docs ?? {})) {
    if (d.path) {
      if (!d.title) errs.push(`${id}: repo source without title`);
      continue;
    }
    if (!/^https:\/\//.test(String(d.url))) errs.push(`${id}: url not https`);
    for (const f of ['title', 'publisher', 'date']) if (!d[f]) errs.push(`${id}: missing ${f}`);
    if (d.format === 'pdf' || /\.pdf$/i.test(String(d.url))) {
      if (!/^[0-9a-f]{64}$/.test(String(d.sha256))) errs.push(`${id}: pdf without sha256`);
      if (!(Number(d.bytes) > 0)) errs.push(`${id}: pdf without bytes`);
      if (!d.location) errs.push(`${id}: pdf without page location`);
    }
  }
  return errs;
}

const WORDS: Record<string, number> = { one: 1, two: 2, three: 3, four: 4, five: 5, six: 6 };

function auditDimensions(dims: any, docs: any, repoDims: any, photos: any): string[] {
  const errs: string[] = [];
  for (const [k, d] of Object.entries<any>(dims ?? {})) {
    if (!(d.status in LABEL)) {
      errs.push(`${k}: unknown status ${d.status}`);
      continue;
    }
    const want = LABEL[d.status];
    if (want && d.label !== want) errs.push(`${k}: ${d.status} must be labelled ${want}`);
    if (!want && d.label) errs.push(`${k}: sourced entry carries a label`);
    if (['sourced', 'secondary', 'envelope'].includes(d.status)) {
      if (!docs[d.source]) errs.push(`${k}: unknown source ${d.source}`);
      if (!d.quote) errs.push(`${k}: no quote`);
      if (d.value !== undefined) {
        if (!d.unit) errs.push(`${k}: value without unit`);
        const shown = d.printed ?? String(d.value);
        if (!String(d.quote).includes(shown)) errs.push(`${k}: ${shown} not in quote`);
        if (d.printed && !d.conversion) errs.push(`${k}: printed form without conversion`);
        const word = WORDS[String(d.printed ?? '').toLowerCase()];
        if (word !== undefined && word !== d.value) errs.push(`${k}: '${d.printed}' is ${word}, not ${d.value}`);
        const pct = String(d.printed ?? '').match(/^(\d+)%$/);
        if (pct && Math.abs(1 + Number(pct[1]) / 100 - d.value) > 1e-12) errs.push(`${k}: ${d.printed} does not give ${d.value}`);
      }
    }
    if (d.status === 'unverified') {
      if (d.value !== undefined) errs.push(`${k}: unverified entry carries a number`);
      if (!Array.isArray(d.search_log) || d.search_log.length < 3) errs.push(`${k}: search log shorter than 3`);
      if (!d.next_step) errs.push(`${k}: no next step`);
    }
    if (d.status === 'photo_estimate') {
      if (d.value !== undefined) errs.push(`${k}: photo estimate copies a number (read it from the repo entry)`);
      const r = repoDims?.[d.repo_key];
      const e = r?.photo_estimate;
      if (!e) {
        errs.push(`${k}: repo entry ${d.repo_key} has no photo estimate`);
        continue;
      }
      if (!/^https?:\/\//.test(String(photos?.[e.photo]?.url))) errs.push(`${k}: photo ${e.photo} has no URL`);
      for (const f of ['scale_basis', 'measurement', 'uncertainty'])
        if (String(e[f] ?? '').length < 10) errs.push(`${k}: repo entry lacks ${f}`);
      if (/Block 2/.test(String(e.scale_basis) + String(e.uncertainty)) && !/Block 2/.test(String(d.version_note)))
        errs.push(`${k}: Block 2 photo used without a version note`);
    }
    if (d.status === 'derived' && !(d.inputs?.length && d.formula)) errs.push(`${k}: derived without inputs/formula`);
  }
  return errs;
}

// Recompute every derived entry from its inputs.
function derived(dims: any): Record<string, number> {
  const v = (k: string) => Number(dims[k].value);
  return {
    stack_height_sum: v('super_heavy_height') + v('ship_height'),
    outer_ring_min_radius_for_1p3m_bells: (v('booster_outer_engine_count') * v('raptor_diameter')) / (2 * Math.PI),
  };
}

// In a SpaceX quote "X m / Y ft", the two figures must agree within their rounding
// (metres to 0.5 of the last printed digit, feet likewise).
function metricImperialErrors(dims: any): string[] {
  const errs: string[] = [];
  for (const [k, d] of Object.entries<any>(dims)) {
    const m = String(d.quote ?? '').match(/([\d.]+) m(?:eters)? \/ ([\d.]+) ft/);
    if (!m) continue;
    const half = (s: string) => 0.5 * 10 ** -((s.split('.')[1] ?? '').length);
    const metres = Number(m[1]);
    const feetAsM = Number(m[2]) * 0.3048;
    const tol = half(m[1]) + half(m[2]) * 0.3048;
    if (Math.abs(metres - feetAsM) > tol + 1e-9) errs.push(`${k}: ${m[1]} m vs ${m[2]} ft`);
  }
  return errs;
}

// The independent reading must agree with data/vehicle.yaml.
const VEHICLE_MAP: Record<string, string> = {
  super_heavy_height: 'super_heavy.height_block3',
  super_heavy_diameter: 'super_heavy.diameter',
  ship_height: 'ship.height_block3',
  ship_diameter: 'ship.diameter',
  grid_fin_count: 'super_heavy.grid_fin_count',
  booster_engine_count: 'super_heavy.engine_count',
  booster_center_engine_count: 'super_heavy.gimballed_engine_count',
  ship_sea_level_engine_count: 'ship.sea_level_engine_count',
  ship_vacuum_engine_count: 'ship.rvac_engine_count_block3',
  raptor_diameter: 'raptor.raptor3.diameter',
  raptor_height: 'raptor.raptor3.height',
};
function vehicleErrors(dims: any, v: any): string[] {
  const errs: string[] = [];
  for (const [k, p] of Object.entries(VEHICLE_MAP)) {
    const a = dims[k];
    const b = at(v, p);
    if (!a || !b) {
      errs.push(`${k}: missing on one side`);
      continue;
    }
    if (a.value !== b.value || a.unit !== b.unit) errs.push(`${k}: ${a.value} ${a.unit} vs vehicle.yaml ${b.value} ${b.unit}`);
  }
  return errs;
}

// Quantities named in the D-62 row.
const COVERAGE: Record<string, string[]> = {
  height: ['stack_height', 'super_heavy_height', 'ship_height'],
  diameter: ['super_heavy_diameter', 'ship_diameter'],
  grid_fin_count: ['grid_fin_count'],
  grid_fin_size: ['grid_fin_width', 'grid_fin_depth', 'grid_fin_radial_extent'],
  flap_size: ['forward_flap_root', 'forward_flap_span', 'aft_flap_root', 'aft_flap_span'],
  hot_stage_ring: ['hot_stage_integrated', 'hot_stage_ring_height'],
  chine: ['chine_width', 'chine_length'],
  engine_layout: ['booster_center_engine_count', 'booster_outer_engine_count', 'engine_ring_radius_outer', 'ship_engine_arrangement'],
};

describe('D-62 V3 dimension sources', () => {
  const dims = src.dimensions;

  it('documents are complete', () => {
    expect(auditDocuments(src.documents)).toEqual([]);
    expect(src.read_date).toMatch(/^\d{4}-\d{2}-\d{2}$/);
  });

  it('every dimension passes the audit', () => {
    expect(auditDimensions(dims, src.documents, repo.dimensions, repo.photos)).toEqual([]);
  });

  it('every photo estimate rests on an official scale (9 m diameter or its 4.5 m radius)', () => {
    for (const [k, d] of Object.entries<any>(dims)) {
      if (d.status !== 'photo_estimate') continue;
      const e = repo.dimensions[d.repo_key].photo_estimate;
      expect([9, 4.5], k).toContain(e.scale_m);
      expect(String(e.scale_basis), k).toMatch(/9 m/);
    }
  });

  it('derived values recompute', () => {
    const r = derived(dims);
    for (const [k, v] of Object.entries(r)) expect(Math.abs(v - dims[k].value), k).toBeLessThan(5e-4);
    expect(r.stack_height_sum).toBe(dims.stack_height.value);
  });

  it('metric and imperial figures in the quotes agree', () => {
    expect(metricImperialErrors(dims)).toEqual([]);
    const n = Object.values<any>(dims).filter((d) => /m \/ [\d.]+ ft/.test(String(d.quote))).length;
    expect(n).toBeGreaterThanOrEqual(6);
  });

  it('official numbers agree with data/vehicle.yaml', () => {
    expect(vehicleErrors(dims, veh)).toEqual([]);
  });

  it('envelopes are larger than the V3 numbers they could be confused with', () => {
    expect(dims.stack_height_envelope_faa.value).toBeGreaterThan(dims.stack_height.value);
    expect(dims.ship_length_envelope_faa.value).toBeGreaterThan(dims.ship_height.value);
    expect(dims.super_heavy_length_envelope_faa.value).toBeGreaterThan(dims.super_heavy_height.value);
  });

  it('covers every quantity named in D-62', () => {
    for (const [q, keys] of Object.entries(COVERAGE)) for (const k of keys) expect(dims[k], `${q}: ${k}`).toBeDefined();
  });

  it('secondary stack height agrees with the official one to the metre', () => {
    expect(Math.round(dims.stack_height_secondary.value)).toBe(dims.stack_height.value);
  });

  it('report only: outer engine ring bounds', () => {
    const rMin = derived(dims).outer_ring_min_radius_for_1p3m_bells;
    const rMax = dims.super_heavy_diameter.value / 2 - dims.raptor_diameter.value / 2;
    const e = repo.dimensions['super_heavy.engine_ring_radius_outer'].photo_estimate;
    const reading = (e.measured_px * e.scale_m) / e.scale_px;
    console.log(
      `outer ring: no-overlap needs r >= ${rMin.toFixed(3)} m, inside-skirt needs r <= ${rMax.toFixed(3)} m, photo reading ${reading.toFixed(3)} m`,
    );
    expect(rMin).toBeGreaterThan(rMax); // the conflict described in the yaml note
  });

  describe('counterexamples are rejected', () => {
    const clone = () => structuredClone(dims);
    const docsClone = () => structuredClone(src.documents);
    const run = (d: any, docs = src.documents) => auditDimensions(d, docs, repo.dimensions, repo.photos);
    const cases: [string, () => string[]][] = [
      ['http url', () => { const d = docsClone(); d.spacex_vehicle_page.url = 'http://x'; return auditDocuments(d); }],
      ['pdf without sha256', () => { const d = docsClone(); delete d.faa_ea_2025.sha256; return auditDocuments(d); }],
      ['unknown status', () => { const d = clone(); d.ship_height.status = 'guess'; return run(d); }],
      ['missing label', () => { const d = clone(); delete d.stack_height_secondary.label; return run(d); }],
      ['wrong label', () => { const d = clone(); d.stack_height_envelope_faa.label = '【推導】'; return run(d); }],
      ['number not in quote', () => { const d = clone(); d.ship_height.value = 53; return run(d); }],
      ['word count disagrees', () => { const d = clone(); d.ship_vacuum_engine_count.value = 4; return run(d); }],
      ['percent disagrees', () => { const d = clone(); d.grid_fin_size_relative_to_v2.value = 1.4; return run(d); }],
      ['printed without conversion', () => { const d = clone(); delete d.grid_fin_size_relative_to_v2.conversion; return run(d); }],
      ['unknown source', () => { const d = clone(); d.ship_height.source = 'nowhere'; return run(d); }],
      ['unverified with a number', () => { const d = clone(); d.chine_width.value = 1; return run(d); }],
      ['short search log', () => { const d = clone(); d.chine_length.search_log = ['one']; return run(d); }],
      ['photo estimate copying a number', () => { const d = clone(); d.grid_fin_width.value = 3.58; return run(d); }],
      ['photo estimate on a missing repo key', () => { const d = clone(); d.grid_fin_width.repo_key = 'super_heavy.nothing'; return run(d); }],
      ['Block 2 photo without version note', () => { const d = clone(); delete d.engine_ring_radius_outer.version_note; return run(d); }],
      ['metric and imperial disagree', () => { const d = clone(); d.ship_height.quote = 'Height 52 m / 180 ft'; return metricImperialErrors(d); }],
      ['vehicle.yaml disagreement', () => { const d = clone(); d.grid_fin_count.value = 4; return vehicleErrors(d, veh); }],
    ];
    for (const [name, f] of cases) it(name, () => expect(f().length).toBeGreaterThan(0));
  });
});
