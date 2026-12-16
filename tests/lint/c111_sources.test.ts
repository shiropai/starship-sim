// C111 / D-56 — audit of data/reference/c111/sources.yaml (grid-fin and
// large control-surface aerodynamic analogs) and of the vector-read figure
// file data/reference/c111/orion_fig23_fig27.yaml. Pass: every document,
// record, value and claim carries its source fields and page; every number
// appears in its quote; every analog states similarity, dissimilarity,
// applicability and a Mach range; unverified records carry no number and a
// search log; the Starship record carries no number. Values are then checked
// against a second number in the same report (Orion heat-shield area against
// the reference length and scale; Shuttle wing chords against area and span),
// against the report's own words (the Orion fin-force statements of p. 13
// against the digitized Figs. 23 and 27), against physics (the units of the
// Shuttle Table II) and against data/aero_analogs.yaml (read only). Each check
// has a counterexample that it rejects. Thresholds were fixed before the data
// were compared (see the PR's threshold note).
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const ref = parse(readFileSync(root('data/reference/c111/sources.yaml'), 'utf8'));
const figs = parse(readFileSync(root('data/reference/c111/orion_fig23_fig27.yaml'), 'utf8'));
const analogs = parse(readFileSync(root('data/aero_analogs.yaml'), 'utf8'));
const clone = <T>(x: T): T => structuredClone(x);
type Rec = Record<string, any>;
type Pt = [number, number];

const DEG = Math.PI / 180;

const numbersIn = (v: unknown): number[] =>
  typeof v === 'number' ? [v] : Array.isArray(v) ? v.flatMap(numbersIn) : v && typeof v === 'object' ? Object.values(v).flatMap(numbersIn) : [];

// A number counts as quoted if the quote holds it as written, with a dropped
// leading zero (".8") or with trailing zeros ("2.30", "1.60"); never rounded,
// and never as part of a longer number.
const decimals = (x: number) => (String(x).split('.')[1] ?? '').length;
function quoted(n: number, quote: string): boolean {
  const s = String(n);
  const padded = [1, 2].filter((d) => d > decimals(n)).map((d) => n.toFixed(d));
  const forms = [s, ...padded].flatMap((f) => [f, f.replace(/^(-?)0\./, '$1.')]);
  // 30800 is printed "30,800", 3030 "3,030"
  const grouped = Number.isInteger(n) && Math.abs(n) >= 1000 ? [n.toLocaleString('en-US')] : [];
  // whole-number match: "249.9" must not match inside "249.91", nor "249" inside it
  const esc = (f: string) => f.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return [...forms, ...grouped].some((f) => new RegExp(`(?<![\\d.])${esc(f)}(?!\\.?\\d)`).test(quote));
}

const rec = (id: string): Rec => (ref.records as Rec[]).find((r) => r.id === id)!;
const val = (r: Rec, name: string): any => (r.values as Rec[]).find((v) => v.name === name)!.value;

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

const CATEGORIES = ['grid_fin', 'control_surface', 'target'];

function auditRecords(r: Rec): string[] {
  const err: string[] = [];
  const ids = new Set<string>();
  for (const rc of r.records as Rec[]) {
    if (ids.has(rc.id)) err.push(`duplicate ${rc.id}`);
    ids.add(rc.id);
    if (!CATEGORIES.includes(rc.category)) err.push(`${rc.id}.category`);
    if (rc.status === 'unverified') {
      if (rc.values || rc.table || rc.claims) err.push(`${rc.id}: unverified record carries data`);
      if (typeof rc.note !== 'string' || !rc.note.includes('【找不到】')) err.push(`${rc.id}.note`);
      if ((rc.search_log ?? []).length < 3) err.push(`${rc.id}.search_log`);
      for (const s of rc.search_log ?? []) for (const f of ['date', 'where', 'query', 'result']) if (!s[f]) err.push(`${rc.id}.search_log.${f}`);
      continue;
    }
    if (rc.category === 'target') err.push(`${rc.id}: a Starship target record must be unverified`);
    if (!(rc.document in r.documents)) err.push(`${rc.id}.document`);
    if (rc.source_kind !== 'primary') err.push(`${rc.id}.source_kind`);
    if (rc.analog !== true) err.push(`${rc.id}.analog`);
    for (const f of ['analog_of', 'similarity', 'not_similar', 'applicability'])
      if (typeof rc[f] !== 'string' || rc[f].length < 20) err.push(`${rc.id}.${f}`);
    const m = rc.mach_range;
    if (!Array.isArray(m) || m.length !== 2 || !m.every((x: unknown) => typeof x === 'number') || m[0] > m[1] || m[0] < 0 || m[1] > 30)
      err.push(`${rc.id}.mach_range`);
    const values = (rc.values ?? []) as Rec[];
    if (values.filter((v) => String(v.name).startsWith('condition_')).length < 2) err.push(`${rc.id}: fewer than 2 test conditions`);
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
      if (c.mach === undefined) err.push(`${rc.id}.${c.id}.mach`);
    }
    if (rc.table) {
      const t = rc.table;
      if (!Number.isInteger(t.page_pdf) || typeof t.read_from !== 'string') err.push(`${rc.id}.table source`);
      for (const row of t.rows) if (row.length !== t.columns.length) err.push(`${rc.id}.table row length`);
    }
    if (rc.digitized !== undefined && !existsSync(root(rc.digitized))) err.push(`${rc.id}.digitized missing`);
    if (values.length === 0 && !rc.table && !rc.digitized) err.push(`${rc.id}: no data`);
  }
  return err;
}

describe('C111 sources: documents', () => {
  it('every document has title, author, publisher, date, NTRS links, size and hash', () => {
    expect(auditDocuments(ref.documents)).toEqual([]);
    expect(ref.read_date).toBe('2026-12-16');
  });
  it('rejects a document with a wrong link or a missing hash', () => {
    const d = clone(ref.documents);
    d.suit_1989.url = 'https://ntrs.nasa.gov/citations/19890018301';
    delete d.pruzan_2011.pdf_sha256;
    expect(auditDocuments(d)).toHaveLength(2);
    expect(auditDocuments(d)).toContain('suit_1989.url');
    expect(auditDocuments(d)).toContain('pruzan_2011.pdf_sha256');
  });
});

describe('C111 sources: records', () => {
  it('passes the audit: pages, quotes, units, Mach ranges, similarity, conditions', () => {
    expect(auditRecords(ref)).toEqual([]);
  });
  it('covers both halves of the dispatch: grid fins and large control surfaces, with unverified gaps logged', () => {
    const recs = ref.records as Rec[];
    const data = (c: string) => recs.filter((r) => r.category === c && r.status !== 'unverified');
    expect(data('grid_fin').length).toBeGreaterThanOrEqual(2);
    expect(data('control_surface').length).toBeGreaterThanOrEqual(3);
    expect(recs.filter((r) => r.status === 'unverified').map((r) => r.id).sort()).toEqual(
      ['grid_fin_hinge_moment', 'grid_fin_transonic_choking', 'starship_v3_control_surfaces'],
    );
  });
  it('rejects each kind of fault', () => {
    const cases: [string, (r: Rec) => void, string][] = [
      ['missing page', (r) => delete r.records[0].values[0].page_pdf, 'orion_grid_fin_test.condition_model_scale.page_pdf'],
      ['number not in quote', (r) => (r.records[0].values[0].value = 7), 'orion_grid_fin_test.condition_model_scale: 7 not in quote'],
      ['rounded number', (r) => (rec2(r, 'shuttle_flight_elevon_effectiveness').values[0].value = 249.9), 'shuttle_flight_elevon_effectiveness.condition_wing_reference_area: 249.9 not in quote'],
      ['missing Mach range', (r) => delete rec2(r, 'x38_hypersonic_elevon').mach_range, 'x38_hypersonic_elevon.mach_range'],
      ['reversed Mach range', (r) => (rec2(r, 'x38_hypersonic_elevon').mach_range = [20, 6]), 'x38_hypersonic_elevon.mach_range'],
      ['missing similarity', (r) => delete rec2(r, 'shuttle_flap_design_findings').similarity, 'shuttle_flap_design_findings.similarity'],
      ['one condition only', (r) => (rec2(r, 'orion_grid_fin_normal_force').values = rec2(r, 'orion_grid_fin_normal_force').values.slice(0, 1)), 'orion_grid_fin_normal_force: fewer than 2 test conditions'],
      ['claim without page', (r) => delete r.records[0].claims[0].page_pdf, 'orion_grid_fin_test.low_hinge_moment.page_pdf'],
      ['number on Starship', (r) => (rec2(r, 'starship_v3_control_surfaces').values = [{ name: 'flap_area', value: 1 }]), 'starship_v3_control_surfaces: unverified record carries data'],
      ['Starship marked verified', (r) => (rec2(r, 'starship_v3_control_surfaces').status = 'sourced'), 'starship_v3_control_surfaces: a Starship target record must be unverified'],
      ['short search log', (r) => rec2(r, 'grid_fin_hinge_moment').search_log.pop(), 'grid_fin_hinge_moment.search_log'],
      ['table row cut', (r) => rec2(r, 'shuttle_flight_elevon_effectiveness').table.rows[0].pop(), 'shuttle_flight_elevon_effectiveness.table row length'],
      ['digitized file missing', (r) => (rec2(r, 'orion_grid_fin_normal_force').digitized = 'data/reference/c111/nope.yaml'), 'orion_grid_fin_normal_force.digitized missing'],
    ];
    for (const [label, mutate, expected] of cases) {
      const r = clone(ref);
      mutate(r);
      expect(auditRecords(r), label).toContain(expected);
    }
  });
});

const rec2 = (r: Rec, id: string): Rec => (r.records as Rec[]).find((x) => x.id === id)!;

// ---- Orion LAV grid fins (Pruzan et al. 2011) --------------------------------

// Least-squares slope and coefficient of determination.
function fit(pts: Pt[]): { slope: number; intercept: number; r2: number } {
  const n = pts.length;
  const mx = pts.reduce((s, p) => s + p[0], 0) / n;
  const my = pts.reduce((s, p) => s + p[1], 0) / n;
  const sxx = pts.reduce((s, p) => s + (p[0] - mx) ** 2, 0);
  const sxy = pts.reduce((s, p) => s + (p[0] - mx) * (p[1] - my), 0);
  const syy = pts.reduce((s, p) => s + (p[1] - my) ** 2, 0);
  const slope = sxy / sxx;
  return { slope, intercept: my - slope * mx, r2: (sxy * sxy) / (sxx * syy) };
}
const nearZero = (pts: Pt[]): number => pts.reduce((b, p) => (Math.abs(p[0]) < Math.abs(b[0]) ? p : b))[1];

// p. 13: horizontal fins (2, 4) give no normal force at 0° and vary linearly;
// unswept upper and lower fins give a sizeable radially outward force, which
// in the vehicle system is + on fin 1 (top) and - on fin 3 (bottom), and
// fin 1 stays positive at -15°; p. 13 and Fig. 27: for swept fins it is
// radially inwards. Thresholds fixed before the data were compared:
// |CZ| <= 0.003 counts as "no normal force" (about 5 % of the fins' range
// 0.06); "sizeable" is >= 0.02; "linear" is r^2 >= 0.98.
function figureClaims(f: Rec): string[] {
  const err: string[] = [];
  const u = f.fig23_run1575_unswept;
  const s = f.fig27_run1613_swept;
  for (const [tag, set] of [['unswept', u], ['swept', s]] as const) {
    for (const k of ['F2', 'F4']) {
      if (Math.abs(nearZero(set[k])) > 0.003) err.push(`${tag} ${k} not zero at 0°`);
      const { slope, r2 } = fit(set[k]);
      if (!(slope > 0) || r2 < 0.98) err.push(`${tag} ${k} not linear`);
    }
  }
  if (!(nearZero(u.F1) >= 0.02 && nearZero(u.F3) <= -0.02)) err.push('unswept not radially outward');
  if (!(u.F1[0][0] <= -14 && u.F1[0][1] > 0)) err.push('unswept top fin not positive at -15°');
  if (!(nearZero(s.F1) < 0 && nearZero(s.F3) > 0)) err.push('swept not radially inward');
  return err;
}

describe('C111 Orion grid fins: conditions against each other', () => {
  const o = rec('orion_grid_fin_test');
  it('the 6 % reference length scales to the quoted full-scale heat-shield area (within 0.1 %)', () => {
    const dFull = val(o, 'condition_reference_length') / (val(o, 'condition_model_scale') / 100); // in
    const area = Math.PI * (dFull / 2) ** 2;
    expect(Math.abs(area / val(o, 'full_scale_heat_shield_area') - 1)).toBeLessThan(0.001);
    // counterexample: reading 11.88 in as the radius misses by a factor 4
    const wrong = Math.PI * dFull ** 2;
    expect(Math.abs(wrong / val(o, 'full_scale_heat_shield_area') - 1)).toBeGreaterThan(0.001);
  });
  it('the defined transonic range lies inside the tested Mach range; the two tunnels leave only Mach 1.3-1.6 untested', () => {
    const [t0, t1] = val(o, 'transonic_range_definition');
    const tr = val(o, 'condition_transonic_tunnel_mach');
    const su = val(o, 'condition_supersonic_tunnel_mach');
    expect(t0).toBeGreaterThanOrEqual(tr[0]);
    expect(t1).toBeLessThanOrEqual(su[1]);
    expect(o.mach_range).toEqual([tr[0], su[1]]);
    expect(su[0] - tr[1]).toBeCloseTo(0.3, 10);
  });
});

describe('C111 Orion grid fins: Figs. 23 and 27 (vector-read) against the text', () => {
  it('the series hold 15 points from about -15° to 15° in nominal 2° steps (p. 4)', () => {
    for (const set of [figs.fig23_run1575_unswept, figs.fig27_run1613_swept])
      for (const k of ['F1', 'F2', 'F3', 'F4']) {
        const pts = set[k] as Pt[];
        expect(pts.length, k).toBe(15);
        expect(pts[0][0]).toBeGreaterThanOrEqual(-15);
        expect(pts[14][0]).toBeLessThanOrEqual(15);
        const steps = pts.slice(1, 14).map((p, i) => p[0] - pts[i][0]);
        for (const d of steps) expect(Math.abs(d - 2), `${k} step ${d}`).toBeLessThan(0.6);
      }
    expect(figs.capture.top_label_check.fig23).toBeCloseTo(0.08, 3);
    expect(figs.capture.top_label_check.fig27).toBeCloseTo(0.08, 3);
  });
  it('the p. 13 statements hold on the digitized data', () => {
    expect(figureClaims(figs)).toEqual([]);
  });
  it('rejects the figures with their labels swapped or the fins mislabelled', () => {
    const sw = clone(figs);
    [sw.fig23_run1575_unswept, sw.fig27_run1613_swept] = [sw.fig27_run1613_swept, sw.fig23_run1575_unswept];
    expect(figureClaims(sw)).toEqual(expect.arrayContaining(['unswept not radially outward', 'swept not radially inward']));
    const ml = clone(figs);
    [ml.fig23_run1575_unswept.F1, ml.fig23_run1575_unswept.F2] = [ml.fig23_run1575_unswept.F2, ml.fig23_run1575_unswept.F1];
    expect(figureClaims(ml)).toContain('unswept F2 not zero at 0°');
  });
  it('【推導】 per-fin normal-force slope, referred to the fin area, is a few hundredths per degree', () => {
    // CZ is per model heat-shield area; the fin area ratio is scale-free.
    const o = rec('orion_grid_fin_test');
    const ratio = val(o, 'full_scale_fin_area') / val(o, 'full_scale_heat_shield_area');
    const slopes = ['F2', 'F4'].flatMap((k) => [figs.fig23_run1575_unswept[k], figs.fig27_run1613_swept[k]]).map((p: Pt[]) => fit(p).slope);
    const perFin = slopes.map((s) => s / ratio);
    // Recorded for the PR (not a pass criterion beyond sign and a factor-2
    // spread): the four horizontal-fin slopes agree with each other.
    expect(Math.max(...perFin) / Math.min(...perFin)).toBeLessThan(2);
    for (const s of perFin) expect(s).toBeGreaterThan(0);
  });
});

// ---- Space Shuttle (Suit 1989; Young et al. 1985) ----------------------------

describe('C111 Shuttle elevons: Table I and Table II', () => {
  const s = rec('shuttle_flight_elevon_effectiveness');
  const cols: string[] = s.table.columns;
  const col = (row: number[], c: string) => row[cols.indexOf(c)];

  it('Table I chords agree with area and span: 1 <= MAC / (S/b) <= 4/3 for a tapered wing', () => {
    // For a straight-tapered wing MAC / mean geometric chord = (4/3)(1+l+l^2)/(1+l)^2,
    // which runs from 4/3 (l = 0, pure delta) to 1 (l = 1, rectangle).
    const r = val(s, 'condition_wing_mac') / (val(s, 'condition_wing_reference_area') / val(s, 'condition_wing_span'));
    expect(r).toBeGreaterThanOrEqual(1);
    expect(r).toBeLessThanOrEqual(4 / 3);
    // counterexample: the elevon chord in place of the wing MAC fails
    const bad = val(s, 'elevon_mac') / (val(s, 'condition_wing_reference_area') / val(s, 'condition_wing_span'));
    expect(bad >= 1 && bad <= 4 / 3).toBe(false);
  });
  it('control surfaces are a small part of the wing area (both elevons ~16 %, body flap ~5 %)', () => {
    const w = val(s, 'condition_wing_reference_area');
    expect((2 * val(s, 'elevon_area_per_side')) / w).toBeCloseTo(0.156, 3);
    expect(val(s, 'body_flap_area') / w).toBeCloseTo(0.0502, 3);
  });
  it('Table II: Mach in the record range, descending through the entry; Cm_q held fixed at -2.2', () => {
    const rows: number[][] = s.table.rows;
    for (const row of rows) {
      expect(col(row, 'mach')).toBeGreaterThanOrEqual(s.mach_range[0]);
      expect(col(row, 'mach')).toBeLessThanOrEqual(s.mach_range[1]);
      expect(col(row, 'Cm_q')).toBe(-2.2);
      expect([null, 0]).toContain(col(row, 'sd_Cm_q'));
    }
    const m = rows.map((r) => col(r, 'mach'));
    expect(m).toEqual([...m].sort((a, b) => b - a));
  });
  it('Table II: estimated parameters are identified (sd < |value|) with the expected signs', () => {
    for (const row of s.table.rows as number[][])
      for (const p of ['Cz0', 'Cz_alpha', 'Cz_delta_e', 'Cm_alpha', 'Cm_delta_e']) {
        expect(col(row, p), p).toBeLessThan(0);
        expect(col(row, `sd_${p}`)).toBeGreaterThan(0);
        expect(col(row, `sd_${p}`)).toBeLessThan(Math.abs(col(row, p)));
      }
  });
  it('【推導】 units: per degree is impossible, per radian is plausible', () => {
    for (const row of s.table.rows as number[][]) {
      const cz0 = Math.abs(col(row, 'Cz0'));
      const czA = Math.abs(col(row, 'Cz_alpha'));
      // per degree: one degree would change CZ by more than the whole trimmed CZ
      expect(czA * 1).toBeGreaterThan(cz0);
      // per radian: one degree changes CZ by less than 10 % of the trimmed CZ
      expect(czA * DEG).toBeLessThan(0.1 * cz0);
    }
  });
  it('trim angle of attack 39-40° agrees with the Shuttle hypersonic attitude in data/aero_analogs.yaml (within 1°)', () => {
    const alpha = analogs.rarefied.shuttle_blm1994.alpha.value;
    for (const row of s.table.rows as number[][]) expect(Math.abs(col(row, 'alpha_T_deg') - alpha)).toBeLessThanOrEqual(1);
  });
  it('the flight correction is larger near Mach 1 than elsewhere (p. 7)', () => {
    expect(val(s, 'cm_delta_e_flight_vs_preflight_mach1')).toBeGreaterThan(val(s, 'cm_delta_e_flight_vs_preflight_other'));
  });
});

describe('C111 Shuttle flap design findings (Young 1985)', () => {
  const y = rec('shuttle_flap_design_findings');
  it('heating lowers the elevon limit and the pitch reserve grows above Mach 10', () => {
    const [lo, mLo] = val(y, 'aft_cg_elevon_limit_low_mach');
    const [hi, mHi] = val(y, 'aft_cg_elevon_limit_high_mach');
    expect(mLo).toBe(mHi);
    expect(hi).toBeLessThan(lo);
    const [r1, r2] = val(y, 'forward_cg_pitch_reserve');
    expect(r2).toBeGreaterThan(r1);
  });
  it('flight elevon positions STS-2..4 lie inside the aft-cg limit', () => {
    const [a, b] = val(y, 'flight_elevon_range_sts2_sts4');
    expect(a).toBeLessThan(b);
    expect(b).toBeLessThanOrEqual(val(y, 'aft_cg_elevon_limit_low_mach')[0]);
  });
});

describe('C111 X-38 (Campbell et al. 1997)', () => {
  const x = rec('x38_hypersonic_elevon');
  it('trim and crossover elevon settings lie inside the tested deflections', () => {
    const [d0, d1] = val(x, 'condition_elevon_deflections');
    const [t0, t1] = val(x, 'hypersonic_trim_elevon');
    const [c0, c1] = val(x, 'pitch_increment_crossover_elevon');
    expect(t0).toBeGreaterThanOrEqual(d0);
    expect(t1).toBeLessThanOrEqual(d1);
    expect(c0).toBeGreaterThanOrEqual(t0);
    expect(c1).toBeLessThanOrEqual(t1);
  });
  it('CF4 runs at lower Reynolds number than the Mach 6 air runs; helium at higher', () => {
    expect(val(x, 'condition_cf4_reynolds')).toBeLessThan(val(x, 'condition_mach6_air_reynolds')[0]);
    expect(val(x, 'condition_helium_reynolds')).toBeGreaterThan(val(x, 'condition_mach6_air_reynolds')[1]);
  });
});
