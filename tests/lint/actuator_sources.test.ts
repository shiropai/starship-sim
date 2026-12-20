// C111, C133 / D-76 — audit of data/reference/actuators/sources.yaml: public
// specifications of thrust vector control (TVC) and control-surface
// actuators used as analogs (MSFC electromechanical TVC actuator test,
// Space Shuttle SRB TVC, Saturn V F-1 and J-2 engine TVC, SLS core stage TVC,
// X-38 body flap actuator). Pass: every document, record, value and claim
// carries its source fields and page; every number appears in its quote;
// every analog states similarity, dissimilarity and applicability; every
// derived value is tagged 【推導】 with its method and is recomputed here;
// unverified records carry no number and a search log; the Starship record
// carries no number. Values are then checked against each other and against
// textbook formulas: the second-order step overshoot for the damping ratio
// the MSFC paper reports, the paper's own requirement against its test
// result, unit conversions printed side by side in the source, and the
// X-38 flap rate bound from motor speed and drive ratio. Each check has a
// counterexample that it rejects. Thresholds and their reasons are in the
// comments; see the PR for which were fixed before the comparison.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const ref = parse(readFileSync(root('data/reference/actuators/sources.yaml'), 'utf8'));
const clone = <T>(x: T): T => structuredClone(x);
type Rec = Record<string, any>;

const numbersIn = (v: unknown): number[] =>
  typeof v === 'number' ? [v] : Array.isArray(v) ? v.flatMap(numbersIn) : v && typeof v === 'object' ? Object.values(v).flatMap(numbersIn) : [];

// A number counts as quoted if the quote holds it as written, with en-US
// thousands grouping ("35,000"), with a dropped leading zero (".25") or with
// trailing zeros ("3.0", "47.330"); never rounded, and never as part of a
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

function auditDocuments(docs: Rec): string[] {
  const err: string[] = [];
  for (const [k, d] of Object.entries(docs)) {
    for (const f of ['title', 'author', 'publisher', 'date', 'url', 'pdf_url', 'page_note'])
      if (typeof d[f] !== 'string' || d[f].length === 0) err.push(`${k}.${f}`);
    if (!/^\d{11}$/.test(d.ntrs)) err.push(`${k}.ntrs`);
    if (d.url !== `https://ntrs.nasa.gov/citations/${d.ntrs}`) err.push(`${k}.url`);
    // NTRS download names are not always <id>.pdf (two of these are not), so
    // only the record prefix and the .pdf ending are fixed.
    if (typeof d.pdf_url !== 'string' || !d.pdf_url.startsWith(`https://ntrs.nasa.gov/api/citations/${d.ntrs}/downloads/`) || !d.pdf_url.endsWith('.pdf'))
      err.push(`${k}.pdf_url`);
    if (!/^[0-9a-f]{64}$/.test(d.pdf_sha256)) err.push(`${k}.pdf_sha256`);
    if (!Number.isInteger(d.pdf_bytes)) err.push(`${k}.pdf_bytes`);
  }
  return err;
}

const CATEGORIES = ['tvc', 'aerosurface', 'target'];

function auditRecords(r: Rec): string[] {
  const err: string[] = [];
  const ids = new Set<string>();
  for (const rc of r.records as Rec[]) {
    if (ids.has(rc.id)) err.push(`duplicate ${rc.id}`);
    ids.add(rc.id);
    if (!CATEGORIES.includes(rc.category)) err.push(`${rc.id}.category`);
    if (rc.status === 'unverified') {
      if (rc.values || rc.claims || rc.derived) err.push(`${rc.id}: unverified record carries data`);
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

describe('actuator sources: documents', () => {
  it('every document has title, author, publisher, date, NTRS links, size and hash', () => {
    expect(auditDocuments(ref.documents)).toEqual([]);
    expect(ref.read_date).toBe('2026-12-16');
  });
  it('rejects a document with a wrong link or a missing hash', () => {
    const d = clone(ref.documents);
    d.hagen_2004.url = 'https://ntrs.nasa.gov/citations/20040084280';
    d.stuart_mcenulty_2023.pdf_url = 'https://ntrs.nasa.gov/api/citations/20230001024/downloads/AAS_CSTVC_Overview_01-25-2023.pdf';
    delete d.cowan_weir_1993.pdf_sha256;
    expect(auditDocuments(d).sort()).toEqual(['cowan_weir_1993.pdf_sha256', 'hagen_2004.url', 'stuart_mcenulty_2023.pdf_url']);
  });
});

describe('actuator sources: records', () => {
  it('passes the audit: pages, quotes, units, similarity reasons, derived tags', () => {
    expect(auditRecords(ref)).toEqual([]);
  });
  it('covers the dispatch: TVC (SLS, Shuttle, Saturn V, an electromechanical actuator) and a control surface, gaps logged', () => {
    const recs = ref.records as Rec[];
    const sourced = recs.filter((r) => r.status !== 'unverified');
    expect(sourced.filter((r) => r.category === 'tvc').map((r) => r.id).sort()).toEqual([
      'msfc_ema_tvc_actuator', 'saturn_v_engine_tvc', 'shuttle_srb_tvc', 'sls_core_stage_tvc',
    ]);
    expect(sourced.filter((r) => r.category === 'aerosurface').map((r) => r.id)).toEqual(['x38_body_flap_ema']);
    expect(recs.filter((r) => r.status === 'unverified').map((r) => r.id).sort()).toEqual([
      'grid_fin_actuator', 'hydraulic_tvc_rate_bandwidth', 'shuttle_elevon_rate', 'starship_v3_actuators',
    ]);
    // every document is used by a record
    expect(new Set(sourced.map((r) => r.document))).toEqual(new Set(Object.keys(ref.documents)));
  });
  it('the Starship record carries no number at all', () => {
    const st = rec(ref, 'starship_v3_actuators');
    expect(st.category).toBe('target');
    expect(st.values ?? st.claims ?? st.derived).toBeUndefined();
    expect(numbersIn(st.note).length).toBe(0);
  });
  it('rejects each kind of fault', () => {
    const cases: [string, (r: Rec) => void, string][] = [
      ['missing page', (r) => delete rec(r, 'shuttle_srb_tvc').values[0].page_pdf, 'shuttle_srb_tvc.gimbal_range_normal_and_max.page_pdf'],
      ['number not in quote', (r) => (rec(r, 'saturn_v_engine_tvc').values[1].value = [7, 10]), 'saturn_v_engine_tvc.j2_s_ii_gimbal_limit_and_rate: 10 not in quote'],
      ['rounded number', (r) => (rec(r, 'x38_body_flap_ema').values[1].value = 2487), 'x38_body_flap_ema.drive_ratio: 2487 not in quote'],
      ['grouping is not a decimal point', (r) => (rec(r, 'msfc_ema_tvc_actuator').values[0].value = 35), 'msfc_ema_tvc_actuator.design_dynamic_load: 35 not in quote'],
      ['missing unit', (r) => delete rec(r, 'sls_core_stage_tvc').values[1].unit, 'sls_core_stage_tvc.supply_pressure.unit'],
      ['missing dissimilarity', (r) => delete rec(r, 'x38_body_flap_ema').not_similar, 'x38_body_flap_ema.not_similar'],
      ['missing similarity', (r) => (rec(r, 'saturn_v_engine_tvc').similarity = 'similar'), 'saturn_v_engine_tvc.similarity'],
      ['claim without page', (r) => delete rec(r, 'shuttle_srb_tvc').claims[0].page_pdf, 'shuttle_srb_tvc.cross_strapped_power.page_pdf'],
      ['derived value not tagged', (r) => delete rec(r, 'x38_body_flap_ema').derived[0].tag, 'x38_body_flap_ema.peak_flap_rate_upper_bound.tag'],
      ['unknown document', (r) => (rec(r, 'sls_core_stage_tvc').document = 'nope'), 'sls_core_stage_tvc.document'],
      ['number on Starship', (r) => (rec(r, 'starship_v3_actuators').values = [{ name: 'rate', value: 1 }]), 'starship_v3_actuators: unverified record carries data'],
      ['Starship marked verified', (r) => (rec(r, 'starship_v3_actuators').status = 'sourced'), 'starship_v3_actuators: a Starship target record must be unverified'],
      ['short search log', (r) => rec(r, 'grid_fin_actuator').search_log.pop(), 'grid_fin_actuator.search_log'],
      ['gap without 【找不到】', (r) => (rec(r, 'shuttle_elevon_rate').note = 'not found'), 'shuttle_elevon_rate.note'],
    ];
    for (const [label, mutate, expected] of cases) {
      const r = clone(ref);
      mutate(r);
      expect(auditRecords(r), label).toContain(expected);
    }
  });
});

// ---- cross-checks ------------------------------------------------------------

// Peak overshoot of a second-order step response, M_p = exp(-pi*zeta/sqrt(1-zeta^2))
// (Ogata, Modern Control Engineering, 5th ed., eq. 5-21). The MSFC actuator
// on its inertia stand is not exactly second order, so the check is only
// that the reported overshoots lie inside the band the reported damping
// ratios give, with no added tolerance.
const overshootPct = (z: number) => 100 * Math.exp((-Math.PI * z) / Math.sqrt(1 - z * z));
function overshootFits(zeta: [number, number], pcts: number[]): boolean {
  const [hi, lo] = [overshootPct(zeta[0]), overshootPct(zeta[1])];
  return pcts.every((p) => p >= lo && p <= hi);
}

describe('actuator sources: MSFC electromechanical TVC actuator', () => {
  const R = 'msfc_ema_tvc_actuator';
  const zeta = val(ref, R, 'damping_ratio_from_peak') as [number, number];
  const small = (val(ref, R, 'small_step_overshoot') as number[])[1];
  const large = val(ref, R, 'large_step_overshoot') as number;

  it('the 15 % and 14 % overshoots fit the damping ratio 0.5-0.6 (second order)', () => {
    expect(overshootPct(0.5)).toBeCloseTo(16.3, 1);
    expect(overshootPct(0.6)).toBeCloseTo(9.48, 2);
    expect(overshootFits(zeta, [small, large])).toBe(true);
  });
  it('rejects a damping ratio that does not fit the overshoot', () => {
    expect(overshootFits([0.8, 0.9], [small, large])).toBe(false);
    expect(overshootFits([0.2, 0.3], [small, large])).toBe(false);
  });
  it('test results meet the paper\'s own requirements; the load resonance lies above the bandwidth', () => {
    const req = val(ref, R, 'design_bandwidth_min') as number;
    const bw = val(ref, R, 'measured_bandwidth') as number;
    const [step, vel] = val(ref, R, 'large_step_velocity') as number[];
    const [res] = val(ref, R, 'load_resonance') as number[];
    expect(bw).toBeGreaterThan(req);
    expect(vel).toBeGreaterThan(val(ref, R, 'design_linear_velocity'));
    expect(step).toBeLessThanOrEqual(val(ref, R, 'design_max_stroke'));
    expect(res).toBeGreaterThan(bw);
  });
  it('the second-generation unit keeps the stroke and velocity and raises load and bandwidth', () => {
    const [load2, , stroke2, vel2, bw2] = val(ref, R, 'second_generation_requirements') as number[];
    expect(load2).toBeGreaterThan(val(ref, R, 'design_dynamic_load'));
    expect(bw2).toBeGreaterThan(val(ref, R, 'design_bandwidth_min'));
    expect(stroke2).toBe(val(ref, R, 'design_max_stroke'));
    expect(vel2).toBe(val(ref, R, 'design_linear_velocity'));
  });
  it('【推導】 angular equivalent on the 65 in test arm is recomputed, and is of the order of the F-1 gimbal (factor 2)', () => {
    const [, arm] = val(ref, R, 'condition_load_stand') as number[];
    const d = der(ref, R, 'angular_equivalent_on_test_arm');
    const strokeDeg = (Math.asin(val(ref, R, 'design_max_stroke') / arm) * 180) / Math.PI;
    const rateDeg = ((val(ref, R, 'design_linear_velocity') / arm) * 180) / Math.PI;
    expect(d.stroke_deg).toBeCloseTo(strokeDeg, 2);
    expect(d.rate_deg_s).toBeCloseTo(rateDeg, 2);
    // Factor 2 band: only a check that the test geometry is of launch-vehicle
    // gimbal scale (set after reading the F-1 numbers, see the PR).
    const [f1Rate, f1Max] = val(ref, 'saturn_v_engine_tvc', 'f1_gimbal_rate_and_limit') as number[];
    const within2 = (a: number, b: number) => a / b <= 2 && b / a <= 2;
    expect(within2(strokeDeg, f1Max) && within2(rateDeg, f1Rate)).toBe(true);
    // counterexample: the same stroke on a 6.5 in arm would be about 67 deg
    expect(within2((Math.asin(6 / 6.5) * 180) / Math.PI, f1Max)).toBe(false);
  });
});

describe('actuator sources: Shuttle SRB, Saturn V and X-38', () => {
  const IN = 2.54; // cm per inch, exact
  const INLB = 0.0254 * 4.4482216152605; // N·m per in·lbf, exact by definition

  it('SRB actuator length and stroke agree in cm and in to the printed rounding', () => {
    const [cm, inch] = val(ref, 'shuttle_srb_tvc', 'actuator_length') as number[];
    const [scm, sin] = val(ref, 'shuttle_srb_tvc', 'actuator_stroke') as number[];
    // "approximately 135" is to the nearest cm, 16.3 to the nearest mm
    expect(Math.abs(inch * IN - cm)).toBeLessThanOrEqual(0.5);
    expect(Math.abs(sin * IN - scm)).toBeLessThanOrEqual(0.05);
    // counterexample: stroke read as 6.4 cm against 16.3 cm fails
    expect(Math.abs(6.4 - scm) <= 0.05).toBe(false);
  });
  it('SRB normal gimbal range lies under the maximum', () => {
    const [normal, max] = val(ref, 'shuttle_srb_tvc', 'gimbal_range_normal_and_max') as number[];
    expect(normal).toBeLessThan(max);
  });
  it('Saturn V: rates and limits are positive and the J-2 range is wider than the F-1 square', () => {
    const [f1Rate, f1Max] = val(ref, 'saturn_v_engine_tvc', 'f1_gimbal_rate_and_limit') as number[];
    const [j2Max, j2Rate] = val(ref, 'saturn_v_engine_tvc', 'j2_s_ii_gimbal_limit_and_rate') as number[];
    for (const x of [f1Rate, f1Max, j2Max, j2Rate]) expect(x).toBeGreaterThan(0);
    expect(j2Max).toBeGreaterThan(f1Max);
    expect(j2Rate).toBeGreaterThan(f1Rate);
  });
  it('X-38 flap torque agrees in N·m and in·lbf to 1 N·m', () => {
    const [nm, inlb] = val(ref, 'x38_body_flap_ema', 'flap_torque_requirement') as number[];
    expect(Math.abs(inlb * INLB - nm)).toBeLessThanOrEqual(1);
    // counterexample: ft·lbf instead of in·lbf is off by a factor of 12
    expect(Math.abs((inlb * INLB * 12) - nm) <= 1).toBe(false);
  });
  it('【推導】 X-38 peak flap rate is the motor speed through the drive ratio', () => {
    const ratio = val(ref, 'x38_body_flap_ema', 'drive_ratio') as number;
    const rpm = val(ref, 'x38_body_flap_ema', 'peak_motor_speed') as number;
    const d = der(ref, 'x38_body_flap_ema', 'peak_flap_rate_upper_bound');
    const rate = ((rpm / ratio) * 360) / 60;
    expect(d.rate_deg_s).toBeCloseTo(rate, 1);
    expect(d.full_travel_s).toBeCloseTo(45 / rate, 2);
    // counterexample: forgetting rpm -> deg/s (x6) gives 6.15, which is rejected
    expect(Math.abs(d.rate_deg_s - rpm / ratio) < 0.05).toBe(false);
  });
});
