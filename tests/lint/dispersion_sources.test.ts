// C116 / D-58 — audit of data/reference/dispersions/sources.yaml, the sources
// of the Monte Carlo dispersion parameters. Pass: every parameter names its
// source and the kind of statistic the source gives; printed values and
// quotes agree; analogs state why they are and are not similar; unverified
// parameters carry no number and a search log; numbers copied from other
// repository files still equal those files; derived dispersions are
// recomputed from the transcribed table; the J-2 table agrees with the
// report's own narrative; sensor σ values are recomputed from the data-sheet
// bound with the GUM rule. Each check has a counterexample that it rejects.
// Thresholds and their reasons are in the comments; the PR says which were
// set after the numbers were read.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const load = (p: string) => (p.endsWith('.json') ? JSON.parse(readFileSync(root(p), 'utf8')) : parse(readFileSync(root(p), 'utf8')));
const ref = load('data/reference/dispersions/sources.yaml');
const clone = <T>(x: T): T => structuredClone(x);
type Rec = Record<string, any>;
const par = (r: Rec, id: string): Rec => (r.parameters as Rec[]).find((p) => p.id === id)!;

const CATEGORIES = ['thrust', 'specific_impulse', 'mixture_ratio', 'propellant_mass', 'dry_mass', 'drag_coefficient', 'density', 'wind', 'sensor', 'table'];
const STATUSES = ['analog', 'sourced_in_repo', 'unverified'];
const LABELS = ['【類比】', '【推導】', '【非正規】'];

const numbersIn = (v: unknown): number[] =>
  typeof v === 'number' ? [v] : Array.isArray(v) ? v.flatMap(numbersIn) : v && typeof v === 'object' ? Object.values(v).flatMap(numbersIn) : [];

function auditDocuments(docs: Rec): string[] {
  const err: string[] = [];
  for (const [k, d] of Object.entries(docs)) {
    for (const f of ['title', 'author', 'publisher', 'date', 'rights', 'page_note'])
      if (typeof d[f] !== 'string' || d[f].length === 0) err.push(`${k}.${f}`);
    if (!/^\d{11}$/.test(d.ntrs)) err.push(`${k}.ntrs`);
    if (d.url !== `https://ntrs.nasa.gov/citations/${d.ntrs}`) err.push(`${k}.url`);
    if (d.pdf_url !== `https://ntrs.nasa.gov/api/citations/${d.ntrs}/downloads/${d.ntrs}.pdf`) err.push(`${k}.pdf_url`);
    if (!/^[0-9a-f]{64}$/.test(d.pdf_sha256)) err.push(`${k}.pdf_sha256`);
    if (!Number.isInteger(d.pdf_bytes)) err.push(`${k}.pdf_bytes`);
  }
  return err;
}

function auditParameters(r: Rec): string[] {
  const err: string[] = [];
  const ids = new Set<string>();
  for (const p of r.parameters as Rec[]) {
    if (ids.has(p.id)) err.push(`duplicate ${p.id}`);
    ids.add(p.id);
    if (!CATEGORIES.includes(p.category)) err.push(`${p.id}.category`);
    for (const c of p.also_covers ?? []) if (!CATEGORIES.includes(c)) err.push(`${p.id}.also_covers`);
    if (!STATUSES.includes(p.status)) err.push(`${p.id}.status`);
    if (p.status === 'unverified') {
      // No number, a 【找不到】 note and a search log of at least three places.
      const data = { ...p };
      delete data.search_log;
      if (numbersIn(data).length > 0) err.push(`${p.id}: unverified parameter carries a number`);
      if (typeof p.note !== 'string' || !p.note.includes('【找不到】')) err.push(`${p.id}.note`);
      if ((p.search_log ?? []).length < 3) err.push(`${p.id}.search_log`);
      for (const s of p.search_log ?? []) for (const f of ['date', 'where', 'query', 'result']) if (!s[f]) err.push(`${p.id}.search_log.${f}`);
      continue;
    }
    if (!(p.statistic in r.statistic_kinds)) err.push(`${p.id}.statistic`);
    if (p.also_statistic !== undefined && !(p.also_statistic in r.statistic_kinds)) err.push(`${p.id}.also_statistic`);
    if (p.category !== 'table' && !LABELS.includes(p.label)) err.push(`${p.id}.label`);
    if (p.status === 'analog') {
      if (!(p.document in r.documents)) err.push(`${p.id}.document`);
      if (!Number.isInteger(p.page_pdf)) err.push(`${p.id}.page_pdf`);
      for (const f of ['analog_of', 'similarity', 'not_similar', 'applicability'])
        if (typeof p[f] !== 'string' || p[f].length < 20) err.push(`${p.id}.${f}`);
    } else {
      if (!(p.repo_source in r.repo_sources)) err.push(`${p.id}.repo_source`);
    }
    // A value printed in a source keeps its printed form; both must agree and
    // the printed form must be in the quote.
    if (p.printed !== undefined) {
      if (Number(p.printed) !== p.value) err.push(`${p.id}.printed`);
      if (!String(p.quote ?? '').includes(p.printed)) err.push(`${p.id}: printed value not in quote`);
    }
    // A sensor's unit is its own noise_sigma.unit in sensors.yaml (checked below).
    if (p.category !== 'sensor' && typeof p.unit !== 'string' && typeof p.units !== 'object') err.push(`${p.id}.unit`);
    // The IGRA statistics carry the D-09 flag wherever they are used.
    if (p.repo_source === 'igra_starbase' && p.category !== 'table' && p.flag !== r.repo_sources.igra_starbase.flag) err.push(`${p.id}.flag`);
    for (const d of (p.derived ?? []) as Rec[]) {
      if (d.tag !== '【推導】') err.push(`${p.id}.${d.name}.tag`);
      if (typeof d.method !== 'string' || d.method.length < 20) err.push(`${p.id}.${d.name}.method`);
    }
  }
  for (const k of ['repo_sources'] as const)
    for (const [key, s] of Object.entries(r[k] as Rec)) if (typeof s.file !== 'string' || typeof s.primary !== 'string') err.push(`${k}.${key}`);
  return err;
}

describe('C116 dispersion sources: documents and parameters', () => {
  it('every document has title, author, publisher, date, NTRS links, rights, size and hash', () => {
    expect(auditDocuments(ref.documents)).toEqual([]);
    expect(ref.read_date).toBe('2026-12-16');
  });
  it('rejects a document with a wrong link or a missing hash', () => {
    const d = clone(ref.documents);
    d.hanson_beard_2010.url = 'https://ntrs.nasa.gov/citations/20100038454';
    delete d.rocketdyne_r7450_1968.pdf_sha256;
    expect(auditDocuments(d).sort()).toEqual(['hanson_beard_2010.url', 'rocketdyne_r7450_1968.pdf_sha256']);
  });
  it('passes the audit: source, statistic kind, label, printed values, similarity, flags', () => {
    expect(auditParameters(ref)).toEqual([]);
  });
  it('covers every quantity named in D-58', () => {
    const covered = new Set((ref.parameters as Rec[]).flatMap((p) => [p.category, ...(p.also_covers ?? [])]));
    for (const c of ['thrust', 'specific_impulse', 'propellant_mass', 'dry_mass', 'drag_coefficient', 'density', 'wind', 'sensor']) expect(covered.has(c), c).toBe(true);
  });
  it('rejects counterexamples', () => {
    const cases: [string, (r: Rec) => void, string][] = [
      ['statistic kind swapped for an unknown one', (r) => (par(r, 'j2x_thrust_sample_3sigma').statistic = 'sigma'), 'j2x_thrust_sample_3sigma.statistic'],
      ['printed value disagrees with value', (r) => (par(r, 'j2x_isp_sample_3sigma').value = 0.48 / 3), 'j2x_isp_sample_3sigma.printed'],
      ['quote lost its printed value', (r) => (par(r, 'lo2_loaded_sample_3sigma').quote = 'LO2 loaded 238,186.68 lbm % Normal'), 'lo2_loaded_sample_3sigma: printed value not in quote'],
      ['unverified parameter with a number', (r) => (par(r, 'starship_ch4_and_dry_mass').value = 1.0), 'starship_ch4_and_dry_mass: unverified parameter carries a number'],
      ['unverified parameter with a short search log', (r) => par(r, 'raptor3_performance_dispersion').search_log.splice(1), 'raptor3_performance_dispersion.search_log'],
      ['analog without its dissimilarity', (r) => delete par(r, 'j2_as501_s2_mainstage').not_similar, 'j2_as501_s2_mainstage.not_similar'],
      ['IGRA wind without the D-09 flag', (r) => delete par(r, 'wind_starbase_igra').flag, 'wind_starbase_igra.flag'],
      ['label missing', (r) => delete par(r, 'density_ksc_tm2008').label, 'density_ksc_tm2008.label'],
      ['unknown repo source', (r) => (par(r, 'ascent_cd_relative_bound_c28').repo_source = 'c28'), 'ascent_cd_relative_bound_c28.repo_source'],
      ['derived value not tagged', (r) => (par(r, 'j2_as501_s2_mainstage').derived[0].tag = ''), 'j2_as501_s2_mainstage.flight_minus_tag_thrust_percent.tag'],
    ];
    for (const [name, mutate, expected] of cases) {
      const r = clone(ref);
      mutate(r);
      expect(auditParameters(r), name).toEqual([expected]);
    }
  });
});

// ---- J-2 AS-501 Table 10 ---------------------------------------------------
const COL = { acceptance: 0, vehicle: 1, tag: 2, flight: 3, actual: 4 } as const;
const mean = (x: number[]) => x.reduce((a, b) => a + b, 0) / x.length;
const sd = (x: number[]) => Math.sqrt(x.reduce((a, b) => a + (b - mean(x)) ** 2, 0) / (x.length - 1));
const r3 = (x: number) => Math.round(x * 1000) / 1000;

function j2Derived(p: Rec): Rec {
  const e = p.engines as Rec[];
  const pct = (q: string) => e.map((x) => (100 * (x[q][COL.flight] - x[q][COL.tag])) / x[q][COL.tag]);
  const acc = (q: string) => e.map((x) => x[q][COL.acceptance]);
  const t = pct('thrust');
  const i = pct('isp');
  return {
    flight_minus_tag_thrust_percent: { per_engine: t.map(r3), mean: r3(mean(t)), sd: r3(sd(t)) },
    flight_minus_tag_isp_percent: { per_engine: i.map(r3), mean: r3(mean(i)), sd: r3(sd(i)) },
    engine_to_engine_acceptance_percent: {
      thrust_sd: r3((100 * sd(acc('thrust'))) / mean(acc('thrust'))),
      isp_sd: r3((100 * sd(acc('isp'))) / mean(acc('isp'))),
      mixture_ratio_sd: r3((100 * sd(acc('mixture_ratio'))) / mean(acc('mixture_ratio'))),
    },
  };
}
const storedDerived = (p: Rec): Rec => Object.fromEntries((p.derived as Rec[]).map((d) => [d.name, d.value]));

// The report's narrative (pp. 70 and 74) against the table (p. 68): which
// engines' tag values equal their acceptance values, and the flight-minus-
// prediction differences it states. Tolerances: the narrative writes thrust
// to 100 lbf (±50 lbf) and mixture ratio to the digits printed (half a unit
// in the last digit: ±0.0005 for -0.073, ±0.005 for -0.04). Set after the
// table had been transcribed (disclosed in the PR).
function j2NarrativeErrors(p: Rec): string[] {
  const err: string[] = [];
  const e = Object.fromEntries((p.engines as Rec[]).map((x) => [x.serial, x]));
  const same = (s: string) => ['thrust', 'mixture_ratio', 'isp'].every((q) => e[s][q][COL.tag] === e[s][q][COL.acceptance]);
  for (const s of ['J2026', 'J2030', 'J2035']) if (!same(s)) err.push(`${s}: narrative says tag = acceptance`);
  for (const s of ['J2043', 'J2028']) if (same(s)) err.push(`${s}: narrative says the tag was compensated`);
  const n = (s: string, k: string) => (p.narrative as Rec[]).find((x) => x.serial === s && x[k] !== undefined)!;
  const d = (s: string, q: string) => e[s][q][COL.flight] - e[s][q][COL.tag];
  if (Math.abs(d('J2030', 'thrust') - n('J2030', 'thrust_lbf').thrust_lbf) > 50) err.push('J2030 thrust');
  if (Math.abs(d('J2030', 'mixture_ratio') - n('J2030', 'mixture_ratio').mixture_ratio) > 0.0005 + 1e-12) err.push('J2030 mixture ratio');
  if (Math.abs(d('J2035', 'mixture_ratio') - n('J2035', 'mixture_ratio').mixture_ratio) > 0.005 + 1e-12) err.push('J2035 mixture ratio');
  const [lo, hi] = n('J2026', 'range').range;
  const acc = e.J2026.mixture_ratio[COL.acceptance];
  if (!(acc >= lo && acc <= hi)) err.push('J2026 acceptance mixture ratio outside the test-to-test range');
  for (const q of ['thrust', 'mixture_ratio', 'isp']) for (const x of p.engines as Rec[]) if (x[q].length !== p.columns.length) err.push(`${x.serial}.${q} columns`);
  return err;
}

describe('C116 J-2 AS-501 engine data (Rocketdyne R-7450-1, Table 10)', () => {
  const j2 = par(ref, 'j2_as501_s2_mainstage');
  it('derived dispersions equal a recomputation from the transcribed table', () => {
    expect(storedDerived(j2)).toEqual(j2Derived(j2));
  });
  it('the table agrees with the report narrative', () => {
    expect(j2NarrativeErrors(j2)).toEqual([]);
  });
  it('rejects transcription errors the narrative would catch', () => {
    const a = clone(j2);
    a.engines[2].thrust[COL.flight] = 222056; // J2030 flight digits swapped
    expect(j2NarrativeErrors(a)).toEqual(['J2030 thrust']);
    const b = clone(j2);
    b.engines[3].mixture_ratio[COL.tag] = 5.533; // J2035 tag misread
    expect(j2NarrativeErrors(b)).toEqual(['J2035: narrative says tag = acceptance', 'J2035 mixture ratio']);
    const c = clone(j2);
    c.engines[1].thrust[COL.tag] = c.engines[1].thrust[COL.acceptance];
    c.engines[1].mixture_ratio[COL.tag] = c.engines[1].mixture_ratio[COL.acceptance];
    c.engines[1].isp[COL.tag] = c.engines[1].isp[COL.acceptance];
    expect(j2NarrativeErrors(c)).toEqual(['J2043: narrative says the tag was compensated']);
    const d = clone(j2);
    d.engines[0].isp[COL.flight] = 425.9;
    expect(storedDerived(d)).not.toEqual(j2Derived(d));
  });
  it('report only: J-2 flight-minus-tag 1σ against the J-2X sample table 3σ/3', () => {
    const der = storedDerived(j2);
    const report = {
      thrust_1sigma_percent: { j2_as501_flight_minus_tag: der.flight_minus_tag_thrust_percent.sd, j2x_sample_3sigma_over_3: r3(par(ref, 'j2x_thrust_sample_3sigma').value / 3) },
      isp_1sigma_percent: { j2_as501_flight_minus_tag: der.flight_minus_tag_isp_percent.sd, j2x_sample_3sigma_over_3: r3(par(ref, 'j2x_isp_sample_3sigma').value / 3) },
    };
    console.log('C116 propulsion dispersion cross-check (report only, n = 5)', JSON.stringify(report));
    expect(Number.isFinite(report.thrust_1sigma_percent.j2_as501_flight_minus_tag)).toBe(true);
  });
});

// ---- copies of other repository files ---------------------------------------
const sig4 = (x: number) => (x === 0 ? 0 : Number(x.toPrecision(4)));

function repoCopyErrors(r: Rec): string[] {
  const err: string[] = [];
  const tm = load(r.repo_sources.tm2008_density.file);
  const tmRows = (tm.rows as Rec[]).map((x) => [x.altitude_km, x.max_percent, x.min_percent]);
  if (JSON.stringify(tmRows) !== JSON.stringify(par(r, 'density_ksc_tm2008').altitude_max_min)) err.push('tm2008 rows');
  const c28 = load(r.repo_sources.c28_cd.file);
  const cd = par(r, 'ascent_cd_relative_bound_c28');
  if (c28[cd.field] !== cd.value) err.push('c28 relative uncertainty');
  const a106 = load(r.repo_sources.ares_a106.file);
  const caf = par(r, 'ares_a106_caf_total_uncertainty');
  const fig = (a106.figures as Rec[]).find((f) => f.figure === caf.figure);
  if (!fig || fig.coefficient !== 'CAF') err.push('a106 figure');
  else if (JSON.stringify((fig.total as any[]).map((t) => [t[0], t[2]])) !== JSON.stringify(caf.mach_value)) err.push('a106 CAF total');
  const igra = load(r.repo_sources.igra_starbase.file);
  const rows = par(r, 'igra_levels').rows as Rec[];
  if (rows.length !== igra.levels.length) err.push('igra level count');
  rows.forEach((row, i) => {
    const L = igra.levels[i];
    const a = L?.all_months;
    if (!a || row.level !== L.level) return void err.push(`igra ${row.level}: level`);
    const want: Rec = {
      n_u: a.u.n, u_sd: sig4(a.u.sd), v_sd: sig4(a.v.sd), speed_p50: sig4(a.speed.percentiles.p50), speed_p95: sig4(a.speed.percentiles.p95),
      speed_p99: sig4(a.speed.percentiles.p99), rho_mean: sig4(a.rho.mean), rho_sd: sig4(a.rho.sd),
    };
    for (const [k, v] of Object.entries(want)) if (row[k] !== v) err.push(`igra ${row.level}.${k}`);
  });
  if (load('data/reports/c98_ncei_comparison.json').meta.flag !== r.repo_sources.igra_starbase.flag) err.push('igra flag');
  return err;
}

describe('C116 copies of repository data', () => {
  it('density, wind, drag copies equal their repository files (IGRA rounded to 4 significant figures)', () => {
    expect(repoCopyErrors(ref)).toEqual([]);
  });
  it('rejects a stale copy', () => {
    const r = clone(ref);
    par(r, 'density_ksc_tm2008').altitude_max_min[0][1] = 12.1;
    par(r, 'igra_levels').rows[9].u_sd = 19.0;
    par(r, 'ares_a106_caf_total_uncertainty').mach_value[4][1] = 0.1337;
    par(r, 'ascent_cd_relative_bound_c28').value = 0.5;
    expect(repoCopyErrors(r)).toEqual(['tm2008 rows', 'c28 relative uncertainty', 'a106 CAF total', 'igra 200 hPa.u_sd']);
  });
  it('report only: Starbase sample σ of density against KSC extremes / 3 near the surface, and the level of the largest u σ', () => {
    const rows = par(ref, 'igra_levels').rows as Rec[];
    const s = rows[0];
    const ksc0 = par(ref, 'density_ksc_tm2008').altitude_max_min[0];
    const top = rows.reduce((a, b) => (b.u_sd > a.u_sd ? b : a));
    const trop = rows.filter((x) => x.level === 'surface' || Number(x.level.split(' ')[0]) >= 100).reduce((a, b) => (b.u_sd > a.u_sd ? b : a));
    console.log('C116 density/wind (report only)', JSON.stringify({
      starbase_surface_rho_sd_percent: r3((100 * s.rho_sd) / s.rho_mean),
      ksc_0km_largest_extreme_over_3_percent: r3(Math.max(Math.abs(ksc0[1]), Math.abs(ksc0[2])) / 3),
      largest_u_sd_level: top.level, largest_u_sd_n: top.n_u, largest_u_sd_surface_to_100hPa: trop.level,
    }));
    expect(rows.length).toBeGreaterThan(0);
  });
});

// ---- sensors -----------------------------------------------------------------
// σ = a/√3 for a bound ±a (GUM JCGM 100:2008 §4.3.7); σ = RW/60 · √f_s for a
// random walk RW per √h sampled at f_s. The data-sheet bound is recomputed
// here from the sensor's own range_max (full scale, already in SI in
// sensors.yaml) or reading, and compared with noise_sigma to the number of
// digits sensors.yaml prints (relative 2e-3: 995.2 Pa and 0.0577 % are the
// coarsest, at 4 and 3 significant figures). The tolerance was chosen after
// reading the stored values (disclosed in the PR).
const SQ3 = Math.sqrt(3);
function sensorErrors(r: Rec, sensors: Rec): string[] {
  const err: string[] = [];
  const byId = Object.fromEntries((sensors.sensors as Rec[]).map((s) => [s.id, s]));
  const close = (got: number, want: number) => Math.abs(got - want) <= 2e-3 * Math.abs(want);
  for (const p of (r.parameters as Rec[]).filter((x) => x.category === 'sensor' && x.status !== 'unverified')) {
    if (!(p.source_key in sensors.sources)) err.push(`${p.id}.source_key`);
    const ids: string[] = [...(p.sensor_ids ?? []), ...(p.sensor_ids_position ?? []), ...(p.sensor_ids_velocity ?? [])];
    for (const id of ids) {
      const s = byId[id];
      if (!s?.noise_sigma) {
        err.push(`${p.id}: ${id} missing`);
        continue;
      }
      if (!s.noise_sigma.sources?.includes(p.source_key)) err.push(`${p.id}: ${id} source`);
      if (typeof s.noise_sigma.unit !== 'string') err.push(`${p.id}: ${id} unit`);
      if (!JSON.stringify(s).includes(p.bound_quote)) err.push(`${p.id}: ${id} bound quote`);
      let sigma: number;
      if (p.statistic === 'one_sigma_from_random_walk') sigma = (p.random_walk.value / 60) * Math.sqrt(s.sample_rate.value);
      else if (p.bounds) sigma = (p.sensor_ids_position.includes(id) ? p.bounds.position_m : p.bounds.velocity_m_s) / SQ3;
      else if (p.bound.kind === 'fraction_of_range_max') sigma = (p.bound.fraction * s.range_max.value) / SQ3;
      else if (p.bound.kind === 'percent_of_reading') sigma = (p.bound.percent / 100) * p.bound.reading_celsius / SQ3;
      else sigma = p.bound.value / SQ3;
      if (!close(sigma, s.noise_sigma.value)) err.push(`${p.id}: ${id} sigma ${sigma} vs ${s.noise_sigma.value}`);
    }
  }
  return err;
}

describe('C116 sensor errors (data/sensors.yaml)', () => {
  const sensors = load('data/sensors.yaml');
  it('every sourced noise σ follows from its data-sheet bound', () => {
    expect(sensorErrors(ref, sensors)).toEqual([]);
  });
  it('every noise_sigma in sensors.yaml is covered, sourced or listed as unverified', () => {
    const listed = new Set((ref.parameters as Rec[]).filter((p) => p.category === 'sensor')
      .flatMap((p) => [...(p.sensor_ids ?? []), ...(p.sensor_ids_position ?? []), ...(p.sensor_ids_velocity ?? [])]));
    const unverified = (sensors.sensors as Rec[]).filter((s) => s.noise_sigma && !(s.noise_sigma.sources ?? []).length).map((s) => s.id);
    expect(unverified).toEqual(['ss_dynamic_pressure']);
    const missing = (sensors.sensors as Rec[]).filter((s) => s.noise_sigma && (s.noise_sigma.sources ?? []).length && !listed.has(s.id)).map((s) => s.id);
    expect(missing).toEqual([]);
  });
  it('rejects a wrong bound, a wrong rule or a wrong source', () => {
    const r = clone(ref);
    par(r, 'sensor_pressure_taber_2911').bound.fraction = 0.0025 * SQ3; // σ taken as the bound
    par(r, 'sensor_gyro_hg1700').random_walk.value = 0.7;
    par(r, 'sensor_level_cr190763').source_key = 'TABER_2911';
    const e = sensorErrors(r, sensors);
    expect(e.filter((x) => x.startsWith('sensor_pressure_taber_2911')).length).toBe(6);
    expect(e.filter((x) => x.startsWith('sensor_gyro_hg1700')).length).toBe(2);
    expect(e.filter((x) => x.startsWith('sensor_level_cr190763')).length).toBe(3);
  });
});
