// C131 / D-53 — audit of data/reference/c131/sources.yaml: public data used
// as analogs for (1) plume impingement on the lower stage at staging and
// plume-induced flow separation, (2) aerodynamic moments in rarefied flow
// and (3) launch-tower and jet-induced ground effects. Pass: every document,
// record, value and claim carries its source fields and page; every number
// appears in its quote; every analog states similarity, dissimilarity and
// scope; every derived value is tagged 【推導】 with its method and is
// recomputed here; a secondary record names its unread primary, which
// carries no number; the Starship record carries no number. Values are then
// checked against each other, against a second document and against
// kinetic theory (mean free path ∝ 1/n). Each check has a counterexample that
// it rejects. Thresholds and their reasons are in the comments; the PR says
// which were set after the numbers were read.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const ref = parse(readFileSync(root('data/reference/c131/sources.yaml'), 'utf8'));
const vehicle = parse(readFileSync(root('data/vehicle.yaml'), 'utf8'));
const clone = <T>(x: T): T => structuredClone(x);
type Rec = Record<string, any>;

const numbersIn = (v: unknown): number[] =>
  typeof v === 'number' ? [v] : Array.isArray(v) ? v.flatMap(numbersIn) : v && typeof v === 'object' ? Object.values(v).flatMap(numbersIn) : [];

// A number counts as quoted if the quote holds it as written, with en-US
// thousands grouping ("283,000"), with a dropped leading zero (".25") or with
// trailing zeros ("10.0", "100.90"); never rounded, and never as part of a
// longer number.
const decimals = (x: number) => (String(x).split('.')[1] ?? '').length;
function quoted(n: number, quote: string): boolean {
  const s = String(n);
  const padded = [1, 2, 3].filter((d) => d > decimals(n)).map((d) => n.toFixed(d));
  const grouped = Math.abs(n) >= 1000 ? [n.toLocaleString('en-US', { maximumFractionDigits: 6 })] : [];
  const forms = [s, ...padded, ...grouped].flatMap((f) => [f, f.replace(/^(-?)0\./, '$1.')]);
  const esc = (f: string) => f.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return forms.some((f) => new RegExp(`(?<![\\d.,])${esc(f)}(?![\\d]|[.,]\\d|/)`).test(quote));
}

const rec = (r: Rec, id: string): Rec => (r.records as Rec[]).find((x) => x.id === id)!;
const val = (r: Rec, id: string, name: string): any => (rec(r, id).values as Rec[]).find((v) => v.name === name)!.value;
const der = (r: Rec, id: string, name: string): any => (rec(r, id).derived as Rec[]).find((v) => v.name === name)!.value;
const claim = (r: Rec, id: string, cid: string): string => (rec(r, id).claims as Rec[]).find((c) => c.id === cid)!.quote;

function auditDocuments(docs: Rec): string[] {
  const err: string[] = [];
  for (const [k, d] of Object.entries(docs)) {
    for (const f of ['title', 'author', 'publisher', 'date', 'url', 'pdf_url', 'page_note'])
      if (typeof d[f] !== 'string' || d[f].length === 0) err.push(`${k}.${f}`);
    if (!/^\d{11}$/.test(d.ntrs)) err.push(`${k}.ntrs`);
    if (d.url !== `https://ntrs.nasa.gov/citations/${d.ntrs}`) err.push(`${k}.url`);
    if (d.pdf_url !== `https://ntrs.nasa.gov/api/citations/${d.ntrs}/downloads/${d.ntrs}.pdf`) err.push(`${k}.pdf_url`);
    if (!/^[0-9a-f]{64}$/.test(d.pdf_sha256)) err.push(`${k}.pdf_sha256`);
    if (!Number.isInteger(d.pdf_bytes)) err.push(`${k}.pdf_bytes`);
  }
  return err;
}

const CATEGORIES = ['plume_impingement', 'plume_induced_separation', 'rarefied_moment', 'ground_effect', 'target'];

function auditGap(rc: Rec, err: string[]): void {
  if (rc.values || rc.claims || rc.derived) err.push(`${rc.id}: ${rc.status} record carries data`);
  if (typeof rc.note !== 'string' || !rc.note.includes('【找不到】')) err.push(`${rc.id}.note`);
  if ((rc.search_log ?? []).length < 3) err.push(`${rc.id}.search_log`);
  for (const s of rc.search_log ?? []) for (const f of ['date', 'where', 'query', 'result']) if (!s[f]) err.push(`${rc.id}.search_log.${f}`);
}

function auditRecords(r: Rec): string[] {
  const err: string[] = [];
  const ids = new Set<string>();
  for (const rc of r.records as Rec[]) {
    if (ids.has(rc.id)) err.push(`duplicate ${rc.id}`);
    ids.add(rc.id);
    if (!CATEGORIES.includes(rc.category)) err.push(`${rc.id}.category`);
    if (rc.status === 'unverified') {
      auditGap(rc, err);
      continue;
    }
    if (rc.status === 'primary_cited_not_yet_read') {
      auditGap(rc, err);
      if (!(rc.cited_by in r.documents)) err.push(`${rc.id}.cited_by`);
      if (typeof rc.citation !== 'string' || rc.citation.length < 20) err.push(`${rc.id}.citation`);
      continue;
    }
    if (rc.status !== undefined) err.push(`${rc.id}.status`);
    if (rc.category === 'target') err.push(`${rc.id}: a Starship target record must be unverified`);
    if (!(rc.document in r.documents)) err.push(`${rc.id}.document`);
    if (rc.source_kind === 'secondary') {
      // A secondary record names the primary it quotes; that primary is a
      // record of its own, logged as not yet read and carrying no number.
      const p = (r.records as Rec[]).find((x) => x.id === rc.primary);
      if (!p || p.status !== 'primary_cited_not_yet_read' || p.cited_by !== rc.document) err.push(`${rc.id}.primary`);
    } else if (rc.source_kind !== 'primary') err.push(`${rc.id}.source_kind`);
    if (rc.analog !== true) err.push(`${rc.id}.analog`);
    for (const f of ['analog_of', 'similarity', 'not_similar', 'applicability'])
      if (typeof rc[f] !== 'string' || rc[f].length < 20) err.push(`${rc.id}.${f}`);
    const values = (rc.values ?? []) as Rec[];
    if (values.length === 0) err.push(`${rc.id}: no data`);
    for (const v of values) {
      const tag = `${rc.id}.${v.name}`;
      if (typeof v.unit !== 'string' || v.unit.length === 0) err.push(`${tag}.unit`);
      if (!Number.isInteger(v.page_pdf)) err.push(`${tag}.page_pdf`);
      if (typeof v.quote !== 'string' || v.quote.length < 10) err.push(`${tag}.quote`);
      const nums = numbersIn(v.value);
      if (nums.length === 0) err.push(`${tag}: no number`);
      for (const n of nums) if (!quoted(n, v.quote ?? '')) err.push(`${tag}: ${n} not in quote`);
    }
    for (const c of (rc.claims ?? []) as Rec[]) {
      if (!Number.isInteger(c.page_pdf)) err.push(`${rc.id}.${c.id}.page_pdf`);
      if (typeof c.quote !== 'string' || c.quote.length < 20) err.push(`${rc.id}.${c.id}.quote`);
    }
    for (const d of (rc.derived ?? []) as Rec[]) {
      if (d.tag !== '【推導】') err.push(`${rc.id}.${d.name}.tag`);
      if (typeof d.method !== 'string' || d.method.length < 20) err.push(`${rc.id}.${d.name}.method`);
      if (numbersIn(d.value).length === 0) err.push(`${rc.id}.${d.name}: no number`);
    }
  }
  return err;
}

describe('C131 sources: documents', () => {
  it('every document has title, author, publisher, date, NTRS links, size and hash', () => {
    expect(auditDocuments(ref.documents)).toEqual([]);
    expect(ref.read_date).toBe('2026-12-16');
  });
  it('rejects a document with a wrong link or a missing hash', () => {
    const d = clone(ref.documents);
    d.deere_2011.url = 'https://ntrs.nasa.gov/citations/20110004016';
    d.pinier_2015.pdf_url = 'https://ntrs.nasa.gov/api/citations/20150006862/downloads/other.pdf';
    delete d.wilmoth_1997.pdf_sha256;
    expect(auditDocuments(d).sort()).toEqual(['deere_2011.url', 'pinier_2015.pdf_url', 'wilmoth_1997.pdf_sha256']);
  });
});

describe('C131 sources: records', () => {
  it('passes the audit: pages, quotes, units, similarity reasons, derived tags', () => {
    expect(auditRecords(ref)).toEqual([]);
  });

  it('covers the three dispatch classes, each with sourced data, and logs the gaps', () => {
    const recs = ref.records as Rec[];
    const sourced = recs.filter((r) => r.status === undefined);
    const by = (c: string) => sourced.filter((r) => r.category === c).map((r) => r.id).sort();
    expect(by('plume_impingement')).toEqual(['shuttle_staging_plume_on_booster']);
    expect(by('plume_induced_separation')).toEqual(['saturn_v_pifs_flight']);
    expect(by('rarefied_moment')).toEqual(['stardust_transitional_moment']);
    expect(by('ground_effect')).toEqual(['jet_suckdown_scope', 'sls_liftoff_tower_interference']);
    expect(recs.filter((r) => r.status !== undefined).map((r) => `${r.id}:${r.status}`).sort()).toEqual([
      'as506_flight_evaluation_report:primary_cited_not_yet_read',
      'starship_v3_c131:unverified',
    ]);
    // every document is used by a record
    expect(new Set(sourced.map((r) => r.document))).toEqual(new Set(Object.keys(ref.documents)));
  });

  it('rejects counterexamples of the audit', () => {
    const cases: [string, (r: Rec) => void, string][] = [
      ['number not in quote', (r) => { rec(r, 'saturn_v_pifs_flight').values[2].value[3] = 16; }, 'saturn_v_pifs_flight.flight_pifs_length: 16 not in quote'],
      ['rounded number', (r) => { rec(r, 'stardust_transitional_moment').values[5].value[3] = 2.9; }, 'stardust_transitional_moment.trajectory_knudsen: 2.9 not in quote'],
      ['part of a longer number', (r) => { rec(r, 'shuttle_staging_plume_on_booster').values[0].value[0] = 283; }, 'shuttle_staging_plume_on_booster.staging_altitude_and_mach: 283 not in quote'],
      ['missing page', (r) => { delete rec(r, 'sls_liftoff_tower_interference').values[0].page_pdf; }, 'sls_liftoff_tower_interference.model_scale.page_pdf'],
      ['missing dissimilarity', (r) => { delete rec(r, 'jet_suckdown_scope').not_similar; }, 'jet_suckdown_scope.not_similar'],
      ['derived without tag', (r) => { rec(r, 'stardust_transitional_moment').derived[0].tag = '推導'; }, 'stardust_transitional_moment.bridging_constants_from_chosen_limits.tag'],
      ['secondary without its primary', (r) => { delete rec(r, 'saturn_v_pifs_flight').primary; }, 'saturn_v_pifs_flight.primary'],
      ['unread primary given a number', (r) => { rec(r, 'as506_flight_evaluation_report').values = [{ name: 'L', value: 33 }]; }, 'as506_flight_evaluation_report: primary_cited_not_yet_read record carries data'],
      ['Starship given a number', (r) => { rec(r, 'starship_v3_c131').values = [{ name: 'x', value: 1 }]; }, 'starship_v3_c131: unverified record carries data'],
      ['Starship record marked sourced', (r) => { delete rec(r, 'starship_v3_c131').status; }, 'starship_v3_c131: a Starship target record must be unverified'],
      ['short search log', (r) => { rec(r, 'as506_flight_evaluation_report').search_log.splice(2); }, 'as506_flight_evaluation_report.search_log'],
      ['unknown category', (r) => { rec(r, 'jet_suckdown_scope').category = 'ground'; }, 'jet_suckdown_scope.category'],
    ];
    for (const [name, mutate, expected] of cases) {
      const r = clone(ref);
      mutate(r);
      expect(auditRecords(r), name).toContain(expected);
    }
  });
});

// Knudsen regime boundaries from two documents written 27 years apart for
// different problems (plume impingement on a booster, capsule entry).
function regimeLimitsAgree(r: Rec): boolean {
  const a = val(r, 'shuttle_staging_plume_on_booster', 'knudsen_regime_limits');
  const b = val(r, 'stardust_transitional_moment', 'guideline_limits');
  return a[0] === b[0] && a[1] === b[1] && a[0] < a[1];
}

// Stardust Table 1: Kn = λ/D_b with λ ∝ 1/(n σ). With a constant collision
// cross-section n·Kn would be constant; the variable-hard-sphere model the
// paper uses makes σ depend on temperature, and between T∞ = 199 K and 577 K
// (same table) that changes σ by about (577/199)^0.25 ≈ 1.3 for air (ω ≈
// 0.75). Bound: max/min of n·Kn ≤ 1.5 (set after reading the table; the
// spread found is 1.27). Kn must also fall monotonically with altitude.
function knudsenFollowsDensity(r: Rec): { spread: number; monotonic: boolean } {
  const kn = val(r, 'stardust_transitional_moment', 'trajectory_knudsen') as number[];
  const nd = val(r, 'stardust_transitional_moment', 'trajectory_number_density') as number[];
  const prod: number[] = [];
  let monotonic = true;
  for (let i = 0; i < 6; i++) {
    prod.push(nd[2 * i] * 10 ** nd[2 * i + 1] * kn[2 * i + 1]);
    if (i > 0 && !(kn[2 * i] < kn[2 * i - 2] && kn[2 * i + 1] < kn[2 * i - 1])) monotonic = false;
  }
  return { spread: Math.max(...prod) / Math.min(...prod), monotonic };
}

// Altitude at which Kn crosses a given value, by linear interpolation in
// log10(Kn) between the two Table 1 points that bracket it.
function crossingAltitude(r: Rec, knTarget: number): { alt: number; spacing: number } {
  const t = val(r, 'stardust_transitional_moment', 'trajectory_knudsen') as number[];
  for (let i = 0; i + 1 < 6; i++) {
    const [h1, k1, h2, k2] = [t[2 * i], t[2 * i + 1], t[2 * i + 2], t[2 * i + 3]];
    if (k1 >= knTarget && knTarget >= k2) {
      const f = (Math.log10(k1) - Math.log10(knTarget)) / (Math.log10(k1) - Math.log10(k2));
      return { alt: h1 + f * (h2 - h1), spacing: h1 - h2 };
    }
  }
  return { alt: NaN, spacing: NaN };
}

// "about X km" is accepted when the interpolated crossing lies within the
// spacing of the two bracketing table points (the resolution of the table).
function regimeAltitudesConsistent(r: Rec): boolean {
  const [fmAlt, contAlt] = val(r, 'stardust_transitional_moment', 'regime_altitudes');
  const fmKn = val(r, 'stardust_transitional_moment', 'chosen_limits')[1];
  const contKn = val(r, 'stardust_transitional_moment', 'guideline_limits')[0];
  const fm = crossingAltitude(r, fmKn);
  const cont = crossingAltitude(r, contKn);
  return Math.abs(fm.alt - fmAlt) <= fm.spacing && Math.abs(cont.alt - contAlt) <= cont.spacing;
}

// The unstable and neutral points named in the stability claim must be
// Table 1 points, the unstable one beyond the free-molecular limit and the
// neutral one inside the transitional range the paper chose.
function stabilityPointsConsistent(r: Rec): boolean {
  const q = claim(r, 'stardust_transitional_moment', 'stability_changes_with_knudsen');
  const m = [...q.matchAll(/Kn=([\d.]+)/g)].map((x) => Number(x[1]));
  if (m.length !== 2) return false;
  const kn = (val(r, 'stardust_transitional_moment', 'trajectory_knudsen') as number[]).filter((_, i) => i % 2 === 1);
  const [lo, hi] = val(r, 'stardust_transitional_moment', 'chosen_limits');
  return kn.includes(m[0]) && kn.includes(m[1]) && m[0] > hi && m[1] > lo && m[1] < hi;
}

// Bridging constants from eq. (2): sin²φ = 0 at the continuum limit and 1 at
// the free-molecular limit, so π(a1 + a2 log Kn) runs from 0 to π/2.
function bridgingFromLimits(kc: number, kf: number) {
  const a2 = 0.5 / (Math.log10(kf) - Math.log10(kc));
  const a1 = -a2 * Math.log10(kc);
  const knMid = 10 ** ((0.25 - a1) / a2);
  const sin2 = (kn: number) => Math.sin(Math.PI * (a1 + a2 * Math.log10(kn))) ** 2;
  return { a1, a2, knMid, sin2 };
}

describe('C131 sources: rarefied flow (Stardust) and Knudsen regimes', () => {
  it('two documents give the same continuum and free-molecular Knudsen limits', () => {
    expect(regimeLimitsAgree(ref)).toBe(true);
    const r = clone(ref);
    rec(r, 'shuttle_staging_plume_on_booster').values[2].value = [0.1, 10.0];
    expect(regimeLimitsAgree(r)).toBe(false);
  });

  it('Table 1 Knudsen numbers scale as 1/n (kinetic theory) and fall with altitude', () => {
    const k = knudsenFollowsDensity(ref);
    expect(k.monotonic).toBe(true);
    expect(k.spread).toBeLessThanOrEqual(1.5);
    // counterexample: one Knudsen number off by a factor of ten
    const r = clone(ref);
    rec(r, 'stardust_transitional_moment').values[5].value[5] = 1.36;
    expect(knudsenFollowsDensity(r).spread).toBeGreaterThan(1.5);
    // counterexample: two altitudes out of order
    const r2 = clone(ref);
    rec(r2, 'stardust_transitional_moment').values[5].value[2] = 140;
    expect(knudsenFollowsDensity(r2).monotonic).toBe(false);
  });

  it('the stated regime altitudes match where Table 1 crosses the Knudsen limits', () => {
    expect(regimeAltitudesConsistent(ref)).toBe(true);
    const r = clone(ref);
    rec(r, 'stardust_transitional_moment').values[3].value = [100, 80];
    expect(regimeAltitudesConsistent(r)).toBe(false);
  });

  it('the unstable point is free-molecular and the neutral point transitional', () => {
    expect(stabilityPointsConsistent(ref)).toBe(true);
    const r = clone(ref);
    (rec(r, 'stardust_transitional_moment').claims as Rec[])[1].quote =
      'the vehicle exhibits a static instability in the free-molecular regime (Kn=2.92), approaches neutral stability at Kn=0.136';
    expect(stabilityPointsConsistent(r)).toBe(false);
  });

  it('【推導】 bridging constants recompute from the chosen limits', () => {
    const [kc, kf] = val(ref, 'stardust_transitional_moment', 'chosen_limits');
    const b = bridgingFromLimits(kc, kf);
    const d = der(ref, 'stardust_transitional_moment', 'bridging_constants_from_chosen_limits');
    expect(b.a1).toBeCloseTo(d.a1, 12);
    expect(b.a2).toBeCloseTo(d.a2, 12);
    expect(b.knMid).toBeCloseTo(d.kn_midpoint, 12);
    // the relation reaches both limits and is monotonic between them
    expect(b.sin2(kc)).toBeCloseTo(0, 12);
    expect(b.sin2(kf)).toBeCloseTo(1, 12);
    expect(b.sin2(0.01)).toBeLessThan(b.sin2(0.1));
    // counterexample: constants from the guideline limits differ
    const g = bridgingFromLimits(...(val(ref, 'stardust_transitional_moment', 'guideline_limits') as [number, number]));
    expect(Math.abs(g.a1 - d.a1)).toBeGreaterThan(0.01);
  });
});

describe('C131 sources: plume impingement and plume-induced separation', () => {
  it('【推導】 the 1970 staging altitude converts to 86.26 km', () => {
    const [ft] = val(ref, 'shuttle_staging_plume_on_booster', 'staging_altitude_and_mach');
    const km = der(ref, 'shuttle_staging_plume_on_booster', 'staging_altitude_km').altitude_km;
    expect(Math.abs((ft * 0.3048) / 1000 - km)).toBeLessThan(0.005);
    expect(Math.abs((ft * 0.3048) / 1000 - 86.3)).toBeGreaterThan(0.005); // a value rounded to 0.1 km is caught
  });

  it('the yaw and pitch claims, the negligible-aero claim and the heating order are consistent', () => {
    const [lead, side1, side2] = val(ref, 'shuttle_staging_plume_on_booster', 'vertical_tail_surface_temperatures');
    expect(lead).toBeGreaterThan(side1);
    expect(side1).toBeGreaterThan(side2);
    expect(claim(ref, 'shuttle_staging_plume_on_booster', 'aero_force_negligible')).toContain('283,000');
    expect(claim(ref, 'shuttle_staging_plume_on_booster', 'yaw_destabilizing')).toContain('augment');
  });

  // Saturn V flight data (Deere 2011 Table 6): the separation length grows
  // with Mach and altitude as the plumes widen; each ± equals the stated
  // flight uncertainty of 10 percent of L.
  function pifsConsistent(r: Rec): boolean {
    const L = val(r, 'saturn_v_pifs_flight', 'flight_pifs_length') as number[];
    const u = val(r, 'saturn_v_pifs_flight', 'flight_uncertainty') / 100;
    const cond = val(r, 'saturn_v_pifs_flight', 'flight_conditions') as number[];
    const mach = [0, 3, 6, 9].map((i) => cond[i]);
    const alt = [2, 5, 8, 11].map((i) => cond[i]);
    const len = [L[0], L[1], L[3], L[5]];
    const pm = [L[2], L[4], L[6]];
    const rising = (a: number[]) => a.every((x, i) => i === 0 || x > a[i - 1]);
    const lenRising = len.every((x, i) => i === 0 || x >= len[i - 1]) && len[3] > len[0];
    const pmOk = pm.every((p, i) => Math.abs(p - u * len[i + 1]) < 1e-9);
    return rising(mach) && rising(alt) && lenRising && pmOk;
  }

  it('flight separation length grows with Mach and altitude, ± is 10 percent', () => {
    expect(pifsConsistent(ref)).toBe(true);
    const r = clone(ref);
    rec(r, 'saturn_v_pifs_flight').values[2].value[4] = 3.0; // a ± of 20 percent
    expect(pifsConsistent(r)).toBe(false);
    const r2 = clone(ref);
    rec(r2, 'saturn_v_pifs_flight').values[2].value[5] = 12; // shorter at Mach 6.5
    expect(pifsConsistent(r2)).toBe(false);
  });

  it('the SST results in Table 8 lie inside the flight band at Mach 6.5', () => {
    const L = val(ref, 'saturn_v_pifs_flight', 'flight_pifs_length') as number[];
    const [lo, hi] = [L[5] - L[6], L[5] + L[6]];
    for (const x of val(ref, 'saturn_v_pifs_flight', 'cfd_sst_f1_mach_6_5') as number[]) {
      expect(x).toBeGreaterThanOrEqual(lo);
      expect(x).toBeLessThanOrEqual(hi);
    }
  });

  it('【推導】 L/D recomputes, and Saturn V and Super Heavy diameters are within 25 percent', () => {
    const D = (val(ref, 'saturn_v_pifs_flight', 'reference_diameter') as number) * 0.0254;
    const L = val(ref, 'saturn_v_pifs_flight', 'flight_pifs_length') as number[];
    const d = der(ref, 'saturn_v_pifs_flight', 'pifs_length_over_diameter');
    expect(Math.abs(L[1] / D - d.mach_2_7)).toBeLessThan(0.005);
    expect(Math.abs(L[3] / D - d.mach_4_4)).toBeLessThan(0.005);
    expect(Math.abs(L[5] / D - d.mach_6_5)).toBeLessThan(0.005);
    // "similar diameter" in the similarity text: ratio within 1/1.25..1.25
    // (a size class, set before the comparison; the ratio is 1.12)
    const shD = vehicle.super_heavy.diameter.value;
    expect(D / shD).toBeLessThan(1.25);
    expect(D / shD).toBeGreaterThan(1 / 1.25);
    expect(Math.abs(L[5] / (396 * 0.3048) - d.mach_6_5)).toBeGreaterThan(0.005); // feet in place of inches is caught
  });
});

describe('C131 sources: ground effects', () => {
  it('tower interference: zero height above the tested range, effect stated inside it', () => {
    const [hMin, hMax] = val(ref, 'sls_liftoff_tower_interference', 'liftoff_height_ratio_range');
    const [tested, zero] = val(ref, 'sls_liftoff_tower_interference', 'zero_interference_height');
    const [pct, hAt] = val(ref, 'sls_liftoff_tower_interference', 'side_force_increase_west_wind');
    expect(tested).toBe(hMax);
    expect(zero).toBeGreaterThan(hMax);
    expect(hAt).toBeGreaterThanOrEqual(hMin);
    expect(hAt).toBeLessThanOrEqual(hMax);
    expect(pct).toBeGreaterThan(0);
  });

  function planformToJet(diameter: number, count: number, exit: number) {
    const ratio = (diameter / exit) ** 2 / count;
    return { ratio, exitFor100: exit * Math.sqrt(ratio / 100) };
  }

  it('【推導】 Super Heavy base is far outside the STOVL data base range (from data/vehicle.yaml)', () => {
    const g = planformToJet(vehicle.super_heavy.diameter.value, vehicle.super_heavy.engine_count.value, vehicle.raptor.raptor3.diameter.value);
    const d = der(ref, 'jet_suckdown_scope', 'super_heavy_planform_to_jet_area');
    expect(Math.abs(g.ratio - d.ratio)).toBeLessThan(0.005);
    expect(Math.abs(g.exitFor100 - d.exit_diameter_for_ratio_100_m)).toBeLessThan(0.0005);
    const [, minRatio] = val(ref, 'jet_suckdown_scope', 'target_configuration_range');
    // an order of magnitude below the data base's lower bound
    expect(d.ratio * 10).toBeLessThan(minRatio);
    // counterexample: a stored value from radius in place of diameter
    expect(Math.abs(planformToJet(9.0, 33, 0.65).ratio - d.ratio)).toBeGreaterThan(0.005);
  });
});
