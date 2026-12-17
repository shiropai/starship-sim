// C126 data (Duet D-48) — sea state off Starbase from NOAA NDBC buoy 42020,
// reduced by tools/c126_ndbc_sea_state.py into
// data/reference/sea_state/ndbc_42020_stats.json, with sources and the
// spectrum form in data/reference/sea_state/sources.yaml. Appearance only
// (SPEC C126 note (e)). The raw files are not in git, so this test checks
// everything that can be checked without them.
//
// Pass (fixed before the test was run; README "Checks"):
//  1. Provenance: the generator SHA-256 recorded in the statistics is that of
//     the committed tool; every file has the pinned URL form, a 64-hex
//     SHA-256 and a size; the tool pins exactly the files listed.
//  2. Station choice, recomputed here: great-circle distances from the pad
//     coordinates in data/vehicle.yaml; 42020 is the nearest candidate with
//     at least 10 complete years; 42045's files hold no valid wave value.
//  3. Complete years: the flag is exactly "all three coverages >= 0.75" and
//     the list of complete years is exactly the flagged files.
//  4. Every statistic is recomputed here from the committed exact histograms
//     (type-7 percentiles, sample sd, sectors, vector mean), each month and
//     all months, and the per-variable counts agree.
//  5. Physics, independent of the tool:
//     - every DPD is the reciprocal of an NDBC band centre (WPM or (D)WA
//       table, NDBC "Description of NDBC wave spectra") within 0.05 s, the
//       rounding of the oldest files; a parser that reads the APD or MWD
//       column as DPD fails this;
//     - the steepest record, max Hs at each DPD over the wavelength from
//       omega^2 = g k tanh(k h) at the buoy depth, is below the limiting
//       steepness 1/7 (WMO-No. 702 p. 5, Eqs. 1.3a and 1.8 p. 4).
//  6. Sources: every source has URL, title and read date; the spectrum form
//     cites a page; parameters without a number are primary_cited_not_yet_read
//     and carry no value.
// Each check is also run on a broken copy that it must reject.
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
const read = (p: string) => readFileSync(`${root}${p}`, 'utf8');
const sha = (s: string) => createHash('sha256').update(s).digest('hex');
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x));

type Hist = Record<string, number>;
interface Scalar { n: number; mean: number; sd: number; max: number; percentiles: Record<string, number> }
interface Dir { n: number; sector_frequency: number[]; vector_mean_from_deg: number; mean_resultant_length: number }
interface Summary { wvht_m: Scalar; dpd_s: Scalar; mwd: Dir }
interface FileRow { year: number; url: string; sha256: string; bytes: number; coverage: Record<string, number>; complete?: boolean; joint_hours: number }
interface Cand { id: string; lat: number; lon: number; history: number[] | null; verdict: string; distance_km: number }
interface Stats {
  generator: { path: string; sha256: string };
  dataset: { base_url: string; downloaded: string; station: string };
  rules: { complete_fraction: number; min_complete_years: number };
  selection: { pad: { lat: number; lon: number }; earth_radius_km: number; selected_water_depth_m: number; candidates: Cand[]; rejected_42045_files: FileRow[] };
  files: FileRow[];
  complete_years: number[];
  all_months: Summary;
  monthly: (Summary & { month: number })[];
  histograms: { month: number; wvht_cm: Hist; dpd_cs: Hist; mwd_deg: Hist }[];
  max_wvht_cm_by_dpd_cs: Hist;
}

const STATS_PATH = 'data/reference/sea_state/ndbc_42020_stats.json';
const TOOL_PATH = 'tools/c126_ndbc_sea_state.py';
const stats: Stats = JSON.parse(read(STATS_PATH));
const tool = read(TOOL_PATH);
const sources = parse(read('data/reference/sea_state/sources.yaml'));
const vehicle = parse(read('data/vehicle.yaml'));

const PERCENTILES = [0.05, 0.25, 0.5, 0.75, 0.95, 0.99];
const close = (a: number, b: number, tol = 1e-9) => Math.abs(a - b) <= tol * Math.max(1, Math.abs(b));

function pct(sorted: number[], p: number): number {
  const h = (sorted.length - 1) * p;
  const lo = Math.floor(h);
  const hi = Math.min(lo + 1, sorted.length - 1);
  return sorted[lo] + (h - lo) * (sorted[hi] - sorted[lo]);
}

function scalar(h: Hist, scale: number): Scalar {
  const flat: number[] = [];
  for (const [k, c] of Object.entries(h).sort((a, b) => Number(a[0]) - Number(b[0]))) for (let i = 0; i < c; i++) flat.push(Number(k) * scale);
  const n = flat.length;
  const mean = flat.reduce((s, x) => s + x, 0) / n;
  const sd = Math.sqrt(flat.reduce((s, x) => s + (x - mean) ** 2, 0) / (n - 1));
  const percentiles: Record<string, number> = {};
  for (const p of PERCENTILES) percentiles[`p${String(Math.round(p * 100)).padStart(2, '0')}`] = pct(flat, p);
  return { n, mean, sd, max: flat[n - 1], percentiles };
}

function direction(h: Hist): Dir {
  const sector = new Array(16).fill(0);
  let n = 0, sx = 0, sy = 0;
  for (const [k, c] of Object.entries(h)) {
    const d = Number(k);
    n += c;
    sector[Math.floor(((d % 360) + 11.25) / 22.5) % 16] += c;
    sx += c * Math.sin((d * Math.PI) / 180);
    sy += c * Math.cos((d * Math.PI) / 180);
  }
  return { n, sector_frequency: sector.map((s) => s / n), vector_mean_from_deg: (((Math.atan2(sx, sy) * 180) / Math.PI) + 360) % 360, mean_resultant_length: Math.hypot(sx, sy) / n };
}

function haversineKm(a: [number, number], b: [number, number], r: number): number {
  const p1 = (a[0] * Math.PI) / 180, p2 = (b[0] * Math.PI) / 180, dl = ((b[1] - a[1]) * Math.PI) / 180;
  const c = Math.sin(p1) * Math.sin(p2) + Math.cos(p1) * Math.cos(p2) * Math.cos(dl);
  return r * Math.acos(Math.max(-1, Math.min(1, c)));
}

// 1. provenance
function provenanceProblems(s: Stats, toolText: string): string[] {
  const out: string[] = [];
  if (s.generator.path !== TOOL_PATH || s.generator.sha256 !== sha(toolText)) out.push('generator SHA-256 is not that of the committed tool');
  if (!/^\d{4}-\d{2}-\d{2}$/.test(s.dataset.downloaded)) out.push('no download date');
  const pins = new Map<string, [string, number]>();
  for (const m of toolText.matchAll(/\('(\w+)', (\d{4})\): \('([0-9a-f]{64})', (\d+)\)/g)) pins.set(`${m[1]}/${m[2]}`, [m[3], Number(m[4])]);
  const listed = [...s.files.map((f) => ['42020', f] as const), ...s.selection.rejected_42045_files.map((f) => ['42045', f] as const)];
  for (const [st, f] of listed) {
    if (f.url !== `${s.dataset.base_url}${st}h${f.year}.txt.gz`) out.push(`${st} ${f.year}: URL form`);
    const pin = pins.get(`${st}/${f.year}`);
    if (!pin || pin[0] !== f.sha256 || pin[1] !== f.bytes) out.push(`${st} ${f.year}: not the pinned SHA-256 and size`);
  }
  if (pins.size !== listed.length) out.push(`tool pins ${pins.size} files, statistics list ${listed.length}`);
  return out;
}

// 2. station choice
function selectionProblems(s: Stats, padLat: number, padLon: number): string[] {
  const out: string[] = [];
  if (s.selection.pad.lat !== padLat || s.selection.pad.lon !== padLon) out.push('pad coordinates differ from data/vehicle.yaml');
  for (const c of s.selection.candidates) {
    const d = haversineKm([padLat, padLon], [c.lat, c.lon], s.selection.earth_radius_km);
    if (!close(c.distance_km, d, 1e-9)) out.push(`${c.id}: distance ${c.distance_km} != ${d}`);
  }
  const sorted = [...s.selection.candidates].sort((a, b) => a.distance_km - b.distance_km);
  const qualifies = (c: Cand) => c.id === s.dataset.station && s.complete_years.length >= s.rules.min_complete_years;
  const first = sorted.find(qualifies);
  if (!first || first.id !== '42020' || first.verdict !== 'selected') out.push('42020 is not the nearest qualifying candidate');
  for (const c of sorted) {
    if (c === first) break;
    if (c.id === '42045') {
      if (s.selection.rejected_42045_files.length === 0) out.push('42045 rejected without its files');
      for (const f of s.selection.rejected_42045_files) if (f.joint_hours !== 0 || Object.values(f.coverage).some((v) => v !== 0)) out.push(`42045 ${f.year} has wave data`);
    } else if (c.history !== null) out.push(`${c.id} is nearer and has history but was not checked`);
  }
  return out;
}

// 3. complete years
function completeProblems(s: Stats): string[] {
  const out: string[] = [];
  for (const f of s.files) {
    const want = ['WVHT', 'DPD', 'MWD'].every((k) => f.coverage[k] >= s.rules.complete_fraction);
    if (f.complete !== want) out.push(`${f.year}: complete flag`);
  }
  const want = s.files.filter((f) => f.complete).map((f) => f.year);
  if (JSON.stringify(want) !== JSON.stringify(s.complete_years)) out.push('complete_years is not the flagged files');
  if (s.complete_years.length < s.rules.min_complete_years) out.push('fewer complete years than the rule');
  return out;
}

// 4. statistics from the histograms
function summaryProblems(got: Summary, h: { wvht_cm: Hist; dpd_cs: Hist; mwd_deg: Hist }, where: string): string[] {
  const out: string[] = [];
  const cmp = (a: Scalar, b: Scalar, name: string) => {
    for (const k of ['n', 'mean', 'sd', 'max'] as const) if (!close(a[k], b[k])) out.push(`${where} ${name}.${k}: ${a[k]} != ${b[k]}`);
    for (const k of Object.keys(b.percentiles)) if (!close(a.percentiles[k], b.percentiles[k])) out.push(`${where} ${name}.${k}`);
  };
  cmp(got.wvht_m, scalar(h.wvht_cm, 0.01), 'wvht');
  cmp(got.dpd_s, scalar(h.dpd_cs, 0.01), 'dpd');
  const d = direction(h.mwd_deg);
  if (got.mwd.n !== d.n || !close(got.mwd.vector_mean_from_deg, d.vector_mean_from_deg) || !close(got.mwd.mean_resultant_length, d.mean_resultant_length)
    || got.mwd.sector_frequency.some((v, i) => !close(v, d.sector_frequency[i]))) out.push(`${where} direction`);
  if (got.wvht_m.n !== got.dpd_s.n || got.dpd_s.n !== got.mwd.n) out.push(`${where}: counts of the three variables differ`);
  return out;
}

function statisticsProblems(s: Stats): string[] {
  const out: string[] = [];
  const total = { wvht_cm: {} as Hist, dpd_cs: {} as Hist, mwd_deg: {} as Hist };
  for (let m = 1; m <= 12; m++) {
    const h = s.histograms[m - 1];
    if (h.month !== m || s.monthly[m - 1].month !== m) out.push(`month order at ${m}`);
    out.push(...summaryProblems(s.monthly[m - 1], h, `month ${m}`));
    for (const k of ['wvht_cm', 'dpd_cs', 'mwd_deg'] as const) for (const [v, c] of Object.entries(h[k])) total[k][v] = (total[k][v] ?? 0) + c;
  }
  out.push(...summaryProblems(s.all_months, total, 'all months'));
  const joint = s.files.filter((f) => f.complete).reduce((a, f) => a + f.joint_hours, 0);
  if (joint !== s.all_months.wvht_m.n) out.push(`joint hours of complete years ${joint} != n ${s.all_months.wvht_m.n}`);
  for (const [tp, hs] of Object.entries(s.max_wvht_cm_by_dpd_cs)) {
    const seen = s.histograms.some((h) => h.dpd_cs[tp] !== undefined);
    if (!seen) out.push(`max_wvht for DPD ${tp} that is not in the histograms`);
    if (hs > Number(Object.keys(total.wvht_cm).reduce((a, b) => (Number(a) > Number(b) ? a : b)))) out.push(`max_wvht ${hs} above the largest Hs`);
  }
  if (Object.keys(s.max_wvht_cm_by_dpd_cs).length !== Object.keys(total.dpd_cs).length) out.push('max_wvht_cm_by_dpd_cs does not cover every DPD');
  return out;
}

// 5. physics
function bandProblems(s: Stats, wpm: number[], wa: number[]): string[] {
  const out: string[] = [];
  const periods = [...wpm, ...wa].map((f) => 1 / f);
  const all = new Set<string>();
  for (const h of s.histograms) for (const k of Object.keys(h.dpd_cs)) all.add(k);
  for (const k of all) {
    const t = Number(k) / 100;
    if (!periods.some((p) => Math.abs(p - t) <= 0.05)) out.push(`DPD ${t} s is not 1/f of an NDBC band`);
  }
  return out;
}

function wavelength(T: number, h: number, g: number): number {
  const w = (2 * Math.PI) / T;
  let k = (w * w) / g;
  for (let i = 0; i < 60; i++) {
    const f = g * k * Math.tanh(k * h) - w * w;
    const df = g * Math.tanh(k * h) + g * k * h / Math.cosh(k * h) ** 2;
    k -= f / df;
  }
  return (2 * Math.PI) / k;
}

function steepnessProblems(s: Stats, limit: number, g: number): string[] {
  const out: string[] = [];
  for (const [tp, hs] of Object.entries(s.max_wvht_cm_by_dpd_cs)) {
    const T = Number(tp) / 100, H = hs / 100;
    const r = H / wavelength(T, s.selection.selected_water_depth_m, g);
    if (!(r < limit)) out.push(`Hs ${H} m at DPD ${T} s: steepness ${r.toFixed(3)} >= ${limit.toFixed(3)}`);
  }
  return out;
}

// 6. sources
function sourceProblems(src: any): string[] {
  const out: string[] = [];
  for (const [id, x] of Object.entries<any>(src.sources)) {
    if (!x.title) out.push(`${id}: no title`);
    if (x.status === 'primary_cited_not_yet_read') {
      if (!Array.isArray(x.search_log) || x.search_log.length === 0) out.push(`${id}: unread source without a search log`);
    } else {
      if (!/^https:\/\//.test(x.url ?? '')) out.push(`${id}: no URL`);
      if (!/^\d{4}-\d{2}-\d{2}$/.test(x.read ?? '')) out.push(`${id}: no read date`);
      if (!x.pages_read) out.push(`${id}: no pages read`);
    }
  }
  const form = src.spectrum_form;
  if (!src.sources[form?.source] || src.sources[form.source].status || !/p\. \d+ \(PDF page \d+\)/.test(form.pages ?? '')) out.push('spectrum form without a read source and page');
  for (const [k, p] of Object.entries<any>(src.parameters)) {
    if (!src.sources[p.source]) out.push(`${k}: unknown source`);
    const unread = src.sources[p.source]?.status === 'primary_cited_not_yet_read';
    if (unread && (p.status !== 'primary_cited_not_yet_read' || p.value !== null)) out.push(`${k}: a number from an unread source`);
    if (p.value === null && !/【找不到】|not_yet_read/.test(`${p.note} ${p.status}`)) out.push(`${k}: no value and no flag`);
  }
  for (const [k, p] of Object.entries<any>(src.physics)) {
    if (p.source && !/p\. \d+ \(PDF page \d+\)/.test(p.pages ?? '')) out.push(`physics ${k}: no page`);
  }
  return out;
}

const padLat = vehicle.launch_site.starbase_latitude.value;
const padLon = vehicle.launch_site.starbase_longitude.value;
const g = sources.physics.standard_gravity.value;
const limit = sources.physics.limiting_steepness.value;

describe('C126 sea state (D-48)', () => {
  it('1. provenance: pinned files and the generator hash', () => {
    expect(provenanceProblems(stats, tool)).toEqual([]);
    const a = clone(stats); a.files[3].sha256 = 'f'.repeat(64);
    expect(provenanceProblems(a, tool).join()).toMatch(/pinned/);
    expect(provenanceProblems(stats, tool + '\n# edited\n').join()).toMatch(/generator/);
    const b = clone(stats); b.files.pop();
    expect(provenanceProblems(b, tool).join()).toMatch(/tool pins/);
  });

  it('2. station choice recomputed from the pad coordinates', () => {
    expect(selectionProblems(stats, padLat, padLon)).toEqual([]);
    const a = clone(stats); a.selection.candidates[3].lat += 0.5;
    expect(selectionProblems(a, padLat, padLon).join()).toMatch(/distance/);
    const b = clone(stats); b.selection.rejected_42045_files[0].coverage.WVHT = 0.9;
    expect(selectionProblems(b, padLat, padLon).join()).toMatch(/42045 2004 has wave data/);
    const c = clone(stats); c.selection.candidates[2].history = [2000, 2020];
    expect(selectionProblems(c, padLat, padLon).join()).toMatch(/kopm is nearer/);
    expect(selectionProblems(stats, padLat + 0.01, padLon).join()).toMatch(/vehicle/);
  });

  it('3. complete years follow the fixed rule', () => {
    expect(completeProblems(stats)).toEqual([]);
    const a = clone(stats); const f = a.files.find((x) => !x.complete)!; f.complete = true;
    expect(completeProblems(a).join()).toMatch(/complete flag/);
    const b = clone(stats); b.complete_years.pop();
    expect(completeProblems(b).join()).toMatch(/flagged files/);
  });

  it('4. every statistic recomputes from the committed histograms', () => {
    expect(statisticsProblems(stats)).toEqual([]);
    const a = clone(stats); a.monthly[6].wvht_m.percentiles.p95 += 0.01;
    expect(statisticsProblems(a).join()).toMatch(/month 7 wvht.p95/);
    const b = clone(stats); const k = Object.keys(b.histograms[0].mwd_deg)[0]; b.histograms[0].mwd_deg[k] += 1;
    expect(statisticsProblems(b).join()).toMatch(/month 1 direction/);
    const c = clone(stats); c.all_months.dpd_s.mean += 1e-6;
    expect(statisticsProblems(c).join()).toMatch(/all months dpd.mean/);
    const d = clone(stats); d.files.find((x) => x.complete)!.joint_hours += 1;
    expect(statisticsProblems(d).join()).toMatch(/joint hours/);
  });

  it('5. physics: DPD on NDBC bands, steepness below 1/7', () => {
    expect(bandProblems(stats, sources.ndbc_bands.wpm, sources.ndbc_bands.wa)).toEqual([]);
    expect(steepnessProblems(stats, limit, g)).toEqual([]);
    // an APD-like value between bands, and a breaking sea
    const a = clone(stats); a.histograms[0].dpd_cs['572'] = 1; // between 1/0.18 and 1/0.17 s
    expect(bandProblems(a, sources.ndbc_bands.wpm, sources.ndbc_bands.wa).join()).toMatch(/5.72 s/);
    const b = clone(stats); b.max_wvht_cm_by_dpd_cs['400'] = 400;
    expect(steepnessProblems(b, limit, g).join()).toMatch(/Hs 4 m at DPD 4 s/);
    // deep-water check of the solver: T = 6 s in 86 m is deep, lambda = g T^2 / 2 pi
    expect(close(wavelength(6, 86, g), (g * 36) / (2 * Math.PI), 1e-6)).toBe(true);
  });

  it('6. sources: pages, read dates and no number from an unread source', () => {
    expect(sourceProblems(sources)).toEqual([]);
    const a = clone(sources); a.parameters.gamma_peak.value = 3.3;
    expect(sourceProblems(a).join()).toMatch(/gamma_peak: a number from an unread source/);
    const b = clone(sources); delete b.sources.WMO702_1998.read;
    expect(sourceProblems(b).join()).toMatch(/WMO702_1998: no read date/);
    const c = clone(sources); c.spectrum_form.pages = 'section 1.3.9';
    expect(sourceProblems(c).join()).toMatch(/spectrum form/);
    const d = clone(sources); d.sources.HASSELMANN1973.search_log = [];
    expect(sourceProblems(d).join()).toMatch(/search log/);
  });
});
