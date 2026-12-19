// C106 / D-75 — audit of data/reference/c106/sources.yaml (first bending and
// longitudinal mode frequency and damping of large liquid launch vehicles,
// and the pogo record) and of the digitized Saturn V AS-503 file
// data/reference/c106/saturn_v_as503_modes.yaml. Pass: every document, record,
// value and claim carries its source fields and page; every number appears
// in its quote; every analog states similarity, dissimilarity and
// applicability; unverified records carry no number and a search log; the
// Starship record carries no number. Values are then checked against the
// formulas the reports print (SP-8055 damping gain margin, the 3-sigma
// probability), against other numbers in the same table (Saturn IB summary
// range and composite column, Shuttle MVGVT percent error), against another
// report (Larsen 2008 AS-502 pogo window and F-1 frequency against the
// digitized AS-503 longitudinal mode) and against the physics SP-8055 states
// (mode frequency rises as propellant is burned). Each check has a
// counterexample that it rejects. Thresholds and their reasons are in the
// comments; see the PR for which were fixed before the comparison.
import { existsSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const ref = parse(readFileSync(root('data/reference/c106/sources.yaml'), 'utf8'));
const s5 = parse(readFileSync(root('data/reference/c106/saturn_v_as503_modes.yaml'), 'utf8'));
const clone = <T>(x: T): T => structuredClone(x);
type Rec = Record<string, any>;
type Row = [number, number, number, number];

const numbersIn = (v: unknown): number[] =>
  typeof v === 'number' ? [v] : Array.isArray(v) ? v.flatMap(numbersIn) : v && typeof v === 'object' ? Object.values(v).flatMap(numbersIn) : [];

// A number counts as quoted if the quote holds it as written, with a dropped
// leading zero (".28"), with trailing zeros ("0.60", "30.0"), or for x.5 as
// the printed mixed fraction ("5-1/2"); never rounded, and never as part of a
// longer number.
const decimals = (x: number) => (String(x).split('.')[1] ?? '').length;
function quoted(n: number, quote: string): boolean {
  const s = String(n);
  const padded = [1, 2].filter((d) => d > decimals(n)).map((d) => n.toFixed(d));
  const forms = [s, ...padded].flatMap((f) => [f, f.replace(/^(-?)0\./, '$1.')]);
  const frac = Number.isInteger(n - 0.5) ? [`${n - 0.5}-1/2`] : [];
  const esc = (f: string) => f.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  return [...forms, ...frac].some((f) => new RegExp(`(?<![\\d.])${esc(f)}(?![\\d]|\\.\\d|/)`).test(quote));
}

const rec = (r: Rec, id: string): Rec => (r.records as Rec[]).find((x) => x.id === id)!;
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

const CATEGORIES = ['modal', 'pogo', 'target'];

function auditRecords(r: Rec): string[] {
  const err: string[] = [];
  const ids = new Set<string>();
  for (const rc of r.records as Rec[]) {
    if (ids.has(rc.id)) err.push(`duplicate ${rc.id}`);
    ids.add(rc.id);
    if (!CATEGORIES.includes(rc.category)) err.push(`${rc.id}.category`);
    if (rc.status === 'unverified') {
      if (rc.values || rc.table || rc.claims || rc.digitized) err.push(`${rc.id}: unverified record carries data`);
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
      if (c.document !== undefined && !(c.document in r.documents)) err.push(`${rc.id}.${c.id}.document`);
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

describe('C106 sources: documents', () => {
  it('every document has title, author, publisher, date, NTRS links, size and hash', () => {
    expect(auditDocuments(ref.documents)).toEqual([]);
    expect(ref.read_date).toBe('2026-12-16');
  });
  it('rejects a document with a wrong link or a missing hash', () => {
    const d = clone(ref.documents);
    d.larsen_2008.url = 'https://ntrs.nasa.gov/citations/20080018680';
    delete d.sp8055_1970.pdf_sha256;
    expect(auditDocuments(d).sort()).toEqual(['larsen_2008.url', 'sp8055_1970.pdf_sha256']);
  });
});

describe('C106 sources: records', () => {
  it('passes the audit: pages, quotes, units, similarity reasons', () => {
    expect(auditRecords(ref)).toEqual([]);
  });
  it('covers the dispatch: Saturn V, Saturn IB, Shuttle and SLS modal data, pogo events and suppression, gaps logged', () => {
    const recs = ref.records as Rec[];
    const docs = new Set(recs.filter((r) => r.category === 'modal' && r.status !== 'unverified').map((r) => r.document));
    expect([...docs].sort()).toEqual(['as503_1969', 'dtv_damping_1967', 'mvgvt_1980', 'sls_imt_2023']);
    expect(recs.filter((r) => r.category === 'pogo' && r.status !== 'unverified').length).toBeGreaterThanOrEqual(2);
    expect(recs.filter((r) => r.status === 'unverified').map((r) => r.id).sort()).toEqual(['sls_first_bending_absolute', 'starship_v3_structural_dynamics']);
  });
  it('the Starship record carries no number at all', () => {
    const st = rec(ref, 'starship_v3_structural_dynamics');
    expect(st.category).toBe('target');
    expect(st.values ?? st.table ?? st.digitized ?? st.claims).toBeUndefined();
  });
  it('rejects each kind of fault', () => {
    const cases: [string, (r: Rec) => void, string][] = [
      ['missing page', (r) => delete rec(r, 'pogo_flight_events').values[0].page_pdf, 'pogo_flight_events.gemini_v_pogo.page_pdf'],
      ['number not in quote', (r) => (rec(r, 'pogo_flight_events').values[0].value = [92, 46, 0.4]), 'pogo_flight_events.gemini_v_pogo: 0.4 not in quote'],
      ['rounded number', (r) => (rec(r, 'pogo_prevention_criteria').values[3].value = 0.0013), 'pogo_prevention_criteria.probability_of_instability: 0.0013 not in quote'],
      ['wrong fraction', (r) => (rec(r, 'pogo_flight_events').values[4].value = 5.25), 'pogo_flight_events.f1_chamber_vibration: 5.25 not in quote'],
      ['missing dissimilarity', (r) => delete rec(r, 'shuttle_mvgvt_liftoff_modes').not_similar, 'shuttle_mvgvt_liftoff_modes.not_similar'],
      ['claim without page', (r) => delete rec(r, 'pogo_flight_events').claims[0].page_pdf, 'pogo_flight_events.mechanism_mode_tracks_engine.page_pdf'],
      ['claim with unknown document', (r) => (rec(r, 'pogo_prevention_criteria').claims[1].document = 'nope'), 'pogo_prevention_criteria.shuttle_half_percent_damping.document'],
      ['number on Starship', (r) => (rec(r, 'starship_v3_structural_dynamics').values = [{ name: 'f1', value: 1 }]), 'starship_v3_structural_dynamics: unverified record carries data'],
      ['Starship marked verified', (r) => (rec(r, 'starship_v3_structural_dynamics').status = 'sourced'), 'starship_v3_structural_dynamics: a Starship target record must be unverified'],
      ['short search log', (r) => rec(r, 'sls_first_bending_absolute').search_log.pop(), 'sls_first_bending_absolute.search_log'],
      ['table row cut', (r) => rec(r, 'saturn_ib_dtv_bending_damping').table.rows[0].pop(), 'saturn_ib_dtv_bending_damping.table row length'],
      ['digitized file missing', (r) => (rec(r, 'saturn_v_first_lateral_mode').digitized = 'data/reference/c106/nope.yaml'), 'saturn_v_first_lateral_mode.digitized missing'],
    ];
    for (const [label, mutate, expected] of cases) {
      const r = clone(ref);
      mutate(r);
      expect(auditRecords(r), label).toContain(expected);
    }
  });
});

// ---- Saturn V AS-503 digitized modes ----------------------------------------

// Spectral resolution of a 5-second slice is 1/(5 s) = 0.2 Hz (the report's
// method, PDF pp. 234 and 238); a frequency step between slices smaller than
// that is not a resolved decrease.
const BIN_HZ = 1 / 5;
function rises(rows: Row[]): string[] {
  const err: string[] = [];
  for (let i = 1; i < rows.length; i++) {
    if (!(rows[i][0] > rows[i - 1][0])) err.push(`time not increasing at ${i}`);
    if (rows[i][1] - rows[i - 1][1] < -BIN_HZ) err.push(`resolved frequency drop at ${rows[i][0]} s`);
  }
  if (!(rows[rows.length - 1][1] > rows[0][1] + BIN_HZ)) err.push('no net rise over the burn');
  return err;
}
const interp = (rows: Row[], t: number): number => {
  const i = rows.findIndex((r) => r[0] >= t);
  const [a, b] = [rows[i - 1], rows[i]];
  return a[1] + ((b[1] - a[1]) * (t - a[0])) / (b[0] - a[0]);
};

describe('C106 Saturn V AS-503 modes (digitized Figs. 9-7 and 9-9)', () => {
  const lon = s5.first_longitudinal_mode_measured as Row[];
  const lat = s5.first_lateral_mode_measured as Row[];
  const doc = ref.documents.as503_1969;

  it('the capture names the same PDF as the source document, and every point lies on its chart', () => {
    expect(s5.source).toBe(doc.pdf_url);
    expect(s5.capture.pdf_sha256).toBe(doc.pdf_sha256);
    expect(s5.capture.pdf_bytes).toBe(doc.pdf_bytes);
    expect(s5.columns).toEqual(['range_time_s', 'frequency_hz', 'u_time_s', 'u_frequency_hz']);
    // chart frames: Fig. 9-7 frequency axis 3.0-6.0 Hz (lines read), Fig. 9-9 0-4.5 Hz; time 0-160 s
    for (const [rows, lo, hi] of [[lon, 3, 6], [s5.tank_bulging_mode_measured, 3, 6], [lat, 0, 4.5]] as [Row[], number, number][])
      for (const [t, f, ut, uf] of rows) {
        expect(t).toBeGreaterThanOrEqual(0);
        expect(t).toBeLessThanOrEqual(160);
        expect(f).toBeGreaterThanOrEqual(lo);
        expect(f).toBeLessThanOrEqual(hi);
        expect(ut).toBeGreaterThan(0);
        // reading error must be below the 5-second slice resolution, else the read adds to the data's own error
        expect(uf).toBeGreaterThan(0);
        expect(uf).toBeLessThan(BIN_HZ);
      }
  });
  it('calibrations are straight lines through the snapped grid (residual below 1 % of the axis span)', () => {
    for (const fig of [s5.capture.fig_9_7_longitudinal, s5.capture.fig_9_9_lateral]) {
      expect(fig.x_cal.rms).toBeLessThan(0.01 * 160);
      const ys = fig.y_cal.lines.map((l: number[]) => l[1]);
      expect(fig.y_cal.rms).toBeLessThan(0.01 * (Math.max(...ys) - Math.min(...ys)));
      for (const [px, v] of fig.x_cal.lines) expect(Math.abs(fig.x_cal.a + fig.x_cal.b * px - v)).toBeLessThan(3 * fig.x_cal.rms + 1e-9);
    }
  });
  it('SP-8055 p. 1: the first-mode frequency rises as propellant decreases (no drop larger than one 0.2 Hz slice bin)', () => {
    expect(rises(lon)).toEqual([]);
    expect(rises(lat)).toEqual([]);
    // counterexample: the same points in reverse time order
    const rev = lon.map(([t, f, a, b]) => [160 - t, f, a, b] as Row).reverse();
    expect(rises(rev)).toContain('no net rise over the burn');
  });
  it('Larsen 2008 p. 7 and p. 9: across the AS-502 pogo window (105-140 s) the mode sweeps through the F-1 frequency 5-1/2 Hz inside the 5-6 Hz band', () => {
    const pogo = rec(ref, 'pogo_flight_events');
    const [, t0, t1] = val(pogo, 'as502_s_ic_pogo');
    const fF1 = val(pogo, 'f1_chamber_vibration');
    const [b0, b1] = val(rec(ref, 'saturn_v_first_longitudinal_mode'), 'as502_pogo_frequency_band');
    const f0 = interp(lon, t0);
    const f1 = interp(lon, t1);
    expect(f0).toBeGreaterThanOrEqual(b0);
    expect(f1).toBeLessThanOrEqual(b1);
    expect(fF1).toBeGreaterThan(f0);
    expect(fF1).toBeLessThan(f1);
    // counterexample: the first lateral mode (about 1 Hz) never reaches the band
    expect(Math.max(...lat.map((r) => r[1]))).toBeLessThan(b0);
  });
  it('the tank bulging mode at liftoff lies below the first longitudinal mode at liftoff', () => {
    expect(s5.tank_bulging_mode_measured[0][1]).toBeLessThan(lon[0][1]);
  });
});

// ---- Saturn IB dynamic test vehicle damping ---------------------------------

describe('C106 Saturn IB DTV damping (Table 1)', () => {
  const d = rec(ref, 'saturn_ib_dtv_bending_damping');
  const cols: string[] = d.table.columns;
  const rows: any[][] = d.table.rows;
  const c = (row: any[], name: string) => row[cols.indexOf(name)];
  const methods = ['phase_angle_pct', 'response_pct', 'reference_pct'];

  it('the summary range 0.28-2.26 % is exactly the phase-angle column extremes, not all methods', () => {
    const [lo, hi] = val(d, 'damping_range_all_cases');
    const pa = rows.map((r) => c(r, 'phase_angle_pct'));
    expect([Math.min(...pa), Math.max(...pa)]).toEqual([lo, hi]);
    // counterexample: over all methods the top is 2.84, which the summary does not give
    const all = rows.flatMap((r) => methods.map((m) => c(r, m)));
    expect(Math.max(...all)).toBeGreaterThan(hi);
  });
  it('each composite value lies within the range of the other three methods', () => {
    for (const r of rows) {
      const m = methods.map((k) => c(r, k));
      expect(c(r, 'composite_pct')).toBeGreaterThanOrEqual(Math.min(...m));
      expect(c(r, 'composite_pct')).toBeLessThanOrEqual(Math.max(...m));
    }
  });
  it('the median composite damping lies in the recommended 1-1.5 % (p. 22)', () => {
    const comp = rows.map((r) => c(r, 'composite_pct')).sort((a, b) => a - b);
    const med = (comp[comp.length / 2 - 1] + comp[comp.length / 2]) / 2;
    const [lo, hi] = val(d, 'recommended_damping_first_three_bending');
    expect(med).toBeGreaterThanOrEqual(lo);
    expect(med).toBeLessThanOrEqual(hi);
  });
  it('mode order holds at each condition, and the first mode stiffens with burn time (0 < 110 < 147 s)', () => {
    for (const axis of ['pitch', 'yaw']) {
      const f1 = [0, 110, 147].map((t) => c(rows.find((r) => r[0] === axis && r[1] === t && r[2] === 1)!, 'freq_hz'));
      expect(f1[1]).toBeGreaterThan(f1[0]);
      expect(f1[2]).toBeGreaterThan(f1[1]);
      for (const t of [0, 110, 147]) {
        const f = [1, 2, 3].map((m) => c(rows.find((r) => r[0] === axis && r[1] === t && r[2] === m)!, 'freq_hz'));
        expect(f[0]).toBeLessThan(f[1]);
        expect(f[1]).toBeLessThan(f[2]);
      }
    }
  });
  it('SP-8055 p. 22: measured composite damping exceeds 1 % in most cases, which is the experimental evidence SP-8055 asks for before using more than 1 %', () => {
    const cap = val(rec(ref, 'pogo_prevention_criteria'), 'max_assumed_structural_damping');
    const over = rows.filter((r) => c(r, 'composite_pct') > cap).length;
    expect(over).toBeGreaterThan(rows.length / 2);
    // but not everywhere: three composite values (0.78, 0.90, 0.71) are below 1 %
    expect(rows.filter((r) => c(r, 'composite_pct') < cap).length).toBe(3);
  });
});

// ---- Space Shuttle MVGVT -----------------------------------------------------

describe('C106 Shuttle MVGVT liftoff symmetric modes (Table 7)', () => {
  const m = rec(ref, 'shuttle_mvgvt_liftoff_modes');
  const cols: string[] = m.table.columns;
  const rows: any[][] = m.table.rows;
  const c = (row: any[], name: string) => row[cols.indexOf(name)];
  // Printed percent error is a whole number: rounding contributes up to 0.5;
  // the two-decimal frequencies contribute up to 0.005/2 Hz each, about 0.1
  // percentage point at 2 Hz. Limit 0.6.
  const TOL = 0.6;
  const pct = (fa: number, ft: number) => ((fa - ft) / ft) * 100;
  const mismatches = (rs: any[][]) =>
    rs.filter((r) => c(r, 'percent_error') !== null)
      .filter((r) => Math.abs(pct(c(r, 'analysis_freq_hz'), c(r, 'test_freq_hz')) - c(r, 'percent_error')) > TOL)
      .map((r) => `${c(r, 'test_mode')}/${c(r, 'analysis_mode')}`);

  it('printed percent error equals (analysis - test)/test except the one disclosed row', () => {
    expect(mismatches(rows)).toEqual(['7/5']);
    // that row matches the other base and sign: (test - analysis)/analysis = 7.8
    const r = rows.find((x) => c(x, 'test_mode') === 7 && c(x, 'analysis_mode') === 5)!;
    expect(Math.abs(pct(c(r, 'test_freq_hz'), c(r, 'analysis_freq_hz')) - c(r, 'percent_error'))).toBeLessThan(TOL);
    // counterexample: a misread frequency (2.11 read as 2.17) is caught
    const bad = clone(rows);
    bad[0][cols.indexOf('analysis_freq_hz')] = 2.17;
    expect(mismatches(bad)).toContain('5/4');
  });
  it('the "<1" row (null) agrees: |3.87 - 3.88| / 3.88 < 1 %', () => {
    const r = rows.find((x) => c(x, 'percent_error') === null)!;
    expect(Math.abs(pct(c(r, 'analysis_freq_hz'), c(r, 'test_freq_hz')))).toBeLessThan(1);
  });
  it('test frequencies are listed in ascending order inside the transverse survey range', () => {
    const f = rows.map((r) => c(r, 'test_freq_hz'));
    expect(f).toEqual([...f].sort((a, b) => a - b));
    const [lo, hi] = val(m, 'transverse_survey_range');
    for (const x of f) {
      expect(x).toBeGreaterThanOrEqual(lo);
      expect(x).toBeLessThanOrEqual(hi);
    }
  });
  it('【推導】 damping read as fraction of critical: all values between 0.1 % and 5 %, the Saturn IB order of magnitude', () => {
    for (const r of rows) {
      expect(c(r, 'test_damping')).toBeGreaterThan(0.001);
      expect(c(r, 'test_damping')).toBeLessThan(0.05);
    }
  });
});

// ---- Pogo criteria and events -----------------------------------------------

// erfc by Abramowitz & Stegun 7.1.26 (|error| < 1.5e-7).
function erfc(x: number): number {
  const t = 1 / (1 + 0.3275911 * x);
  const p = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
  return p * Math.exp(-x * x);
}

describe('C106 pogo prevention criteria (SP-8055, Shuttle)', () => {
  const p = rec(ref, 'pogo_prevention_criteria');
  it('SP-8055 p. 27: A = 20 log10(zeta / zeta_N) reproduces the printed examples (within 0.05 dB of the printed whole dB)', () => {
    const v: number[] = val(p, 'damping_gain_margin_examples');
    const zeta = v[0];
    const pairs = [[v[1], v[2]], [v[3], v[4]], [v[5], v[6]]];
    const A = (zN: number) => 20 * Math.log10(zeta / zN);
    for (const [zN, dB] of pairs) expect(Math.abs(A(zN) - dB)).toBeLessThan(0.05);
    // counterexample: a power ratio (10 log10) gives 3 dB, not 6
    expect(Math.abs(10 * Math.log10(zeta / pairs[1][0]) - pairs[1][1])).toBeGreaterThan(2);
  });
  it('SP-8055 p. 14: 0.00135 is the one-sided normal tail at 3 sigma (within 1 %)', () => {
    const tail = 0.5 * erfc(3 / Math.SQRT2);
    expect(Math.abs(tail / val(p, 'probability_of_instability') - 1)).toBeLessThan(0.01);
    // counterexample: the two-sided 3-sigma probability is twice as large
    expect(Math.abs((2 * tail) / val(p, 'probability_of_instability') - 1)).toBeGreaterThan(0.5);
  });
});

describe('C106 pogo flight events (Larsen 2008) against SP-8055', () => {
  const e = rec(ref, 'pogo_flight_events');
  const p = rec(ref, 'pogo_prevention_criteria');
  const [lo, hi] = val(p, 'observed_pogo_frequency_range');
  it('every pogo frequency in Larsen lies in the SP-8055 5-60 Hz range', () => {
    const freqs = [
      ...val(e, 'gemini_suppressed_oscillations').filter((_: number, i: number) => i % 3 === 1),
      ...val(e, 'atlas_pogo').slice(0, 3),
      val(e, 'as502_s_ic_pogo')[0],
      val(e, 'f1_chamber_vibration'),
      val(e, 'as503_s_ii_center_engine_vibration'),
      val(e, 'as504_s_ii_pogo')[0],
      val(e, 'as505_s_ivb_pogo')[0],
      val(e, 'late_apollo_buzz'),
    ];
    expect(freqs).toHaveLength(11);
    for (const f of freqs) {
      expect(f).toBeGreaterThanOrEqual(lo);
      expect(f).toBeLessThanOrEqual(hi);
    }
  });
  it('the 34 g engine amplitude in SP-8055 (1970) is the Apollo 13 S-II centre-engine value in Larsen (p. 13)', () => {
    expect(val(p, 'observed_pogo_amplitudes')[1]).toBe(val(e, 'apollo13_center_engine'));
  });
  it('AS-504 S-II peak (12 g) was below but near the 15 g structural limit; Apollo 13 (34 g) exceeded it', () => {
    const lim = val(e, 's_ii_structural_limit');
    expect(val(e, 'as504_s_ii_pogo')[3]).toBeLessThan(lim);
    expect(val(e, 'as504_s_ii_pogo')[3] / lim).toBeGreaterThan(0.75);
    expect(val(e, 'apollo13_center_engine')).toBeGreaterThan(lim);
  });
  it('time windows are ordered (start before end)', () => {
    const [, s0, s1] = val(e, 'as502_s_ic_pogo');
    const [, a0, a1] = val(e, 'as504_s_ii_pogo');
    const [, b0, b1] = val(e, 'as505_s_ivb_pogo');
    for (const [x, y] of [[s0, s1], [a0, a1], [b0, b1]]) expect(x).toBeLessThan(y);
  });
});
