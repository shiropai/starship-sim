// C101 — aerodynamic analog data (spec §16.9), D-98 (Duet): JIANG2022
// (Jiang, Wang, Li, Mao, Entropy 24(6) 836, 2022), the X38-like lifting body,
// written into rarefied.x38 of data/aero_analogs.yaml from the G-17
// transcription and D-98's own reading of the publisher's HTML article.
// Pass (fixed before the values were written):
//  (1) JIANG2022 is kind primary, points to the read record, and the record
//      names how Eq. (27) was confirmed (method, date, screenshot checksum,
//      exponent of M_inf with its evidence) and keeps G-17's PDF checksum,
//      saying that D-98 did not re-check it;
//  (2) every value of rarefied.x38 has pages and an uncertainty, and the
//      transcribed values equal the record (aero_analogs.yaml holds what the
//      paper prints, nothing else);
//  (3) bridge_kn_m is still null and unverified, and its search log names
//      the full reading by G-17 and D-98 and [找不到];
//  (4) Table 2 as printed: each relative error column equals
//      (model - UGKS) / UGKS of the printed coefficients, within the interval
//      that their print rounding allows (and the same for the total C_m of
//      case 1 on p. 15). This checks the transcription against the paper's own
//      arithmetic;
//  (5) Eq. (27) against independent physics. Solving Eq. (27) for nu'_inf at
//      the Table 2 model value of the 80 km case and dividing by
//      M_inf / sqrt(Re_L,inf) from the U.S. Standard Atmosphere 1976 (80 km
//      row of data/reference/us1976_table1.yaml, gamma = 1.40, R* and M0 of
//      US1976 Table 2-3, Sutherland viscosity US1976 eq. (51); L = 4.67 m,
//      Mach 15) gives sqrt(C'). C' = mu' T_inf / (mu_inf T') must lie in
//      [C'(T_0), 1]: T' lies between T_inf and the total temperature
//      T_0 = T_inf (1 + 0.2 M^2) of a perfect gas (the paper's gas model), and
//      with Sutherland's law mu/T decreases for T above S = 110.4 K, so C'
//      falls from 1 at T' = T_inf to C'(T_0). [推導] the free stream of the
//      paper is US1976 (the paper names no atmosphere) and its mu' follows
//      Sutherland (the paper's solver uses a power law; any power law with
//      exponent at least 0.5 gives a bracket that holds the same values).
//      Disclosed: before writing this rule I had estimated C' ≈ 0.56 for the
//      printed Eq. (27); the bracket comes from the physics above, not from
//      that number. The same rule rejects Eq. (27) with M_inf^1 or M_inf^0;
//      it cannot tell M_inf^2 from M_inf^3 (both land inside), which the
//      rendered equation decides. nu'_inf itself must be positive;
//  (6) the model's nu'_inf grows from 80 km to 90 km (density falls), and the
//      force shares are fractions with the trends p. 13 states (C_A viscous
//      share grows with altitude, C_N pressure share falls, and C_N stays
//      pressure-dominated).
// Each rule also runs on a broken copy, which it must reject.
// Report-only (printed, not asserted): nu'_inf of both Table 2 cases and the
// implied C' of the 80 km case.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = fileURLToPath(new URL('../../', import.meta.url));
type Obj = Record<string, unknown>;
const read = (p: string) => parse(readFileSync(`${root}${p}`, 'utf8')) as Obj;
const clone = <T>(x: T): T => JSON.parse(JSON.stringify(x)) as T;
const REC = 'data/reference/aero_analogs/jiang2022/read_record.yaml';
const doc = () => read('data/aero_analogs.yaml');
const rec = () => read(REC);
const x38 = (d: Obj) => (d.rarefied as Obj).x38 as Obj;
const isObj = (v: unknown): v is Obj => typeof v === 'object' && v !== null && !Array.isArray(v);

// ---- (1) source and record ----
function sourceProblems(d: Obj, r: Obj): string[] {
  const bad: string[] = [];
  const s = (d.sources as Record<string, Obj>).JIANG2022;
  if (s.kind !== 'primary') bad.push(`kind ${String(s.kind)}`);
  if (s.record !== REC) bad.push('does not point to the record');
  if ((x38(d).record as string) !== REC) bad.push('x38 does not point to the record');
  const a = r.article as Obj;
  if (s.url !== a.html) bad.push('url differs from the record');
  if (!/^[0-9a-f]{64}$/.test(String(a.pdf_sha256_g17))) bad.push('no G-17 PDF checksum');
  if (a.pdf_rechecked_by_d98 !== false) bad.push('PDF check status not stated');
  const e = r.eq27_confirmation as Obj;
  if (typeof e.method !== 'string' || e.method.length < 80) bad.push('eq27: no confirmation method');
  if (!/^\d{4}-\d{2}-\d{2}$/.test(String(e.confirmed_on))) bad.push('eq27: no date');
  if (!/^[0-9a-f]{64}$/.test(String(e.screenshot_sha256))) bad.push('eq27: no screenshot checksum');
  if (e.mach_exponent !== 2) bad.push('eq27: Mach exponent not 2');
  if (typeof e.mach_exponent_evidence !== 'string' || !/superscript 2/.test(e.mach_exponent_evidence)) bad.push('eq27: no exponent evidence');
  if (!Array.isArray(e.as_rendered) || e.as_rendered.length !== 4) bad.push('eq27: rendered lines missing');
  return bad;
}

// ---- (2) values against the record ----
type Coef = [string, number, number, string];
function recordValues(r: Obj): Map<string, number> {
  const m = new Map<string, number>();
  m.set('l_ref', (r.reference_length as Obj).value as number);
  const fs = r.force_shares as Obj;
  const ca = fs.ca_viscous_share as Obj;
  const cn = fs.cn_pressure_share as Obj;
  m.set('ca_viscous_share_70km', ca['70'] as number);
  m.set('ca_viscous_share_110km', ca['110'] as number);
  m.set('cn_pressure_share_70km', cn['70'] as number);
  m.set('cn_pressure_share_110km', cn['110'] as number);
  for (const [n, v] of (r.eq27_confirmation as Obj).coefficients as Coef[]) m.set(`delta_ca_eq27.${n}`, v);
  const rows = (r.table2_validation as Obj).rows as number[][];
  m.set('case80_dca_ugks', rows[0][2]);
  m.set('case80_dca_model', rows[0][5]);
  m.set('case90_dca_ugks', rows[1][2]);
  m.set('case90_dca_model', rows[1][5]);
  m.set('max_fit_deviation_dca', ((r.fit_quality as Obj).max_fit_deviation_dca as Obj).value as number);
  return m;
}
function valuesOf(n: Obj, path: string, out: [string, Obj][] = []): [string, Obj][] {
  for (const [k, v] of Object.entries(n)) {
    if (!isObj(v)) continue;
    const p = path ? `${path}.${k}` : k;
    if ('value' in v) out.push([p, v]);
    else valuesOf(v, p, out);
  }
  return out;
}
function valueProblems(d: Obj, r: Obj): string[] {
  const bad: string[] = [];
  const want = recordValues(r);
  const seen = new Set<string>();
  for (const [p, v] of valuesOf(x38(d), '')) {
    if (p === 'bridge_kn_m') continue;
    seen.add(p);
    if (v.status !== 'analog') bad.push(`${p}: not analog`);
    if (typeof v.pages !== 'string' || !/p\. \d+/.test(v.pages)) bad.push(`${p}: no page`);
    if (typeof v.uncertainty !== 'string' || v.uncertainty.trim().length < 10) bad.push(`${p}: no uncertainty`);
    if (!want.has(p)) bad.push(`${p}: not in the record`);
    else if (v.value !== want.get(p)) bad.push(`${p}: ${String(v.value)} differs from the record ${String(want.get(p))}`);
  }
  for (const k of want.keys()) if (!seen.has(k)) bad.push(`${k}: missing`);
  return bad;
}

// ---- (3) bridge ----
function bridgeProblems(d: Obj): string[] {
  const b = x38(d).bridge_kn_m as Obj;
  const bad: string[] = [];
  if (b.value !== null) bad.push('bridge_kn_m has a value');
  if (b.status !== 'unverified') bad.push('bridge_kn_m not unverified');
  const log = String(b.search_log);
  for (const w of ['G-17', 'D-98', '18 PDF pages', '[找不到]']) if (!log.includes(w)) bad.push(`search log lacks ${w}`);
  return bad;
}

// ---- (4) Table 2 arithmetic ----
/** Interval of (m - u) / u in percent for printed m, u with print rounding h. */
function relErrRange(m: number, u: number, h: number): [number, number] {
  const c: number[] = [];
  for (const dm of [-h, h]) for (const du of [-h, h]) c.push((100 * (m + dm - (u + du))) / (u + du));
  return [Math.min(...c), Math.max(...c)];
}
function table2Problems(r: Obj): string[] {
  const t = r.table2_validation as Obj;
  const h = (t.u_print as Obj).coefficient as number;
  const hp = (t.u_print as Obj).percent as number;
  const bad: string[] = [];
  for (const row of t.rows as number[][]) {
    for (let k = 0; k < 3; k++) {
      const [lo, hi] = relErrRange(row[5 + k], row[2 + k], h);
      const e = row[8 + k];
      if (!(e >= lo - hp && e <= hi + hp)) bad.push(`case ${row[0]} column ${k}: ${e} % outside [${lo.toFixed(2)}, ${hi.toFixed(2)}]`);
    }
  }
  const cm = t.total_cm_case1 as Obj;
  const [lo, hi] = relErrRange(cm.model as number, cm.ugks as number, h);
  if (!((cm.err_pct as number) >= lo - hp && (cm.err_pct as number) <= hi + hp)) bad.push(`total C_m: ${String(cm.err_pct)} % outside [${lo.toFixed(2)}, ${hi.toFixed(2)}]`);
  return bad;
}

// ---- (5), (6) Eq. (27) and physics ----
type Coefs = Record<string, number>;
const coefs = (r: Obj): Coefs => Object.fromEntries(((r.eq27_confirmation as Obj).coefficients as Coef[]).map(([n, v]) => [n, v]));
/** a, b, c of Eq. (27) at Mach M, alpha [deg]; `p` is the Mach exponent. */
function abc(c: Coefs, M: number, al: number, p: number): [number, number, number] {
  const f = (x: string) => c[`${x}0`] + c[`${x}_m`] / M ** p + c[`${x}1`] * al + c[`${x}2`] * al * al;
  return [f('a'), f('b'), f('c')];
}
/** The root of a + b nu + c nu^2 = dca that tends to (dca - a)/b as c -> 0. */
function nuPrime(c: Coefs, dca: number, M: number, al: number, p: number): number {
  const [a, b, cc] = abc(c, M, al, p);
  return (2 * (dca - a)) / (b + Math.sqrt(b * b + 4 * cc * (dca - a)));
}
// US1976: R* = 8314.32 J/(kmol K) (Table 2), M0 = 28.9644 kg/kmol (Table 3,
// as core/src/env/us1976.rs computes it), gamma = 1.40 (eq. 50),
// Sutherland beta = 1.458e-6, S = 110.4 K (eq. 51).
const R_AIR = 8314.32 / 28.9644;
const SUTH_B = 1.458e-6;
const SUTH_S = 110.4;
const mu = (t: number) => (SUTH_B * t ** 1.5) / (t + SUTH_S);
function us1976Row80(): { t: number; rho: number } {
  const rows = read('data/reference/us1976_table1.yaml').rows as Obj[];
  const r = rows.find((x) => x.z === 80000) as Obj;
  return { t: r.t as number, rho: r.rho as number };
}
function cPrime80(r: Obj, p: number): { nu80: number; nu90: number; cp: number; lo: number } {
  const c = coefs(r);
  const t = r.table2_validation as Obj;
  const M = (t.condition as Obj).mach as number;
  const al = (t.condition as Obj).alpha_deg as number;
  const rows = t.rows as number[][];
  const nu80 = nuPrime(c, rows[0][5], M, al, p);
  const nu90 = nuPrime(c, rows[1][5], M, al, p);
  const { t: T, rho } = us1976Row80();
  const L = (r.reference_length as Obj).value as number;
  const V = M * Math.sqrt(1.4 * R_AIR * T);
  const re = (rho * V * L) / mu(T);
  const cp = ((nu80 * Math.sqrt(re)) / M) ** 2;
  const T0 = T * (1 + 0.2 * M * M);
  const lo = (mu(T0) * T) / (mu(T) * T0);
  return { nu80, nu90, cp, lo };
}
function physicsProblems(r: Obj, p = 2): string[] {
  const bad: string[] = [];
  const { nu80, nu90, cp, lo } = cPrime80(r, p);
  if (!(nu80 > 0)) bad.push(`nu' = ${nu80.toFixed(4)} at 80 km is not positive`);
  if (!(cp >= lo && cp <= 1)) bad.push(`C' = ${cp.toFixed(3)} outside [${lo.toFixed(3)}, 1]`);
  if (!(nu90 > nu80)) bad.push(`nu' does not grow with altitude (${nu80.toFixed(4)} -> ${nu90.toFixed(4)})`);
  const fs = r.force_shares as Obj;
  const ca = fs.ca_viscous_share as Obj;
  const cn = fs.cn_pressure_share as Obj;
  for (const v of [ca['70'], ca['110'], cn['70'], cn['110']] as number[]) if (!(v > 0 && v < 1)) bad.push(`share ${v} not a fraction`);
  if (!((ca['110'] as number) > (ca['70'] as number))) bad.push('C_A viscous share does not grow with altitude');
  if (!((cn['110'] as number) < (cn['70'] as number))) bad.push('C_N pressure share does not fall with altitude');
  if (!((cn['110'] as number) > 0.5)) bad.push('C_N not pressure-dominated at 110 km');
  return bad;
}

describe('C101 JIANG2022 in rarefied.x38 (D-98)', () => {
  it('JIANG2022 is read, and the record says how Eq. (27) was confirmed', () => {
    expect(sourceProblems(doc(), rec())).toEqual([]);
    const d = doc();
    ((d.sources as Obj).JIANG2022 as Obj).kind = 'primary_cited_not_yet_read';
    const r = rec();
    (r.eq27_confirmation as Obj).mach_exponent = 1;
    delete (r.eq27_confirmation as Obj).screenshot_sha256;
    expect(sourceProblems(d, r)).toEqual([
      'kind primary_cited_not_yet_read',
      'eq27: no screenshot checksum',
      'eq27: Mach exponent not 2',
    ]);
  });

  it('every x38 value has a page and an uncertainty and equals the record', () => {
    expect(valueProblems(doc(), rec())).toEqual([]);
    const d = doc();
    const x = x38(d);
    (((x.delta_ca_eq27 as Obj).b_m) as Obj).value = 2.72;
    delete (x.case80_dca_model as Obj).pages;
    delete x.max_fit_deviation_dca;
    expect(valueProblems(d, rec())).toEqual([
      'delta_ca_eq27.b_m: 2.72 differs from the record 27.2',
      'case80_dca_model: no page',
      'max_fit_deviation_dca: missing',
    ]);
  });

  it('bridge_kn_m stays [找不到]', () => {
    expect(bridgeProblems(doc())).toEqual([]);
    const d = doc();
    (x38(d).bridge_kn_m as Obj).value = 0.1;
    expect(bridgeProblems(d)).toEqual(['bridge_kn_m has a value']);
  });

  it('Table 2 relative errors follow from its own coefficients', () => {
    expect(table2Problems(rec())).toEqual([]);
    const r = clone(rec());
    ((r.table2_validation as Obj).rows as number[][])[0][9] = 6.66;
    ((r.table2_validation as Obj).rows as number[][])[1][5] = 0.1939;
    const bad = table2Problems(r);
    expect(bad).toHaveLength(2);
    expect(bad[0]).toMatch(/^case 1 column 1: 6.66 %/);
    expect(bad[1]).toMatch(/^case 2 column 0: -3.07 %/);
  });

  it('Eq. (27) gives a physical C\' at 80 km; nu\' grows with altitude; shares follow p. 13', () => {
    const r = rec();
    const { nu80, nu90, cp, lo } = cPrime80(r, 2);
    console.log(`[report-only] Eq. (27) at Table 2: nu'_inf = ${nu80.toFixed(4)} (80 km), ${nu90.toFixed(4)} (90 km); C' = ${cp.toFixed(3)} at 80 km (bracket ${lo.toFixed(3)}-1)`);
    expect(physicsProblems(r)).toEqual([]);
    // Eq. (27) with the wrong Mach exponent.
    expect(physicsProblems(r, 1)).toEqual([expect.stringMatching(/^C' = 0\.11\d outside \[0\.22\d, 1\]$/)]);
    expect(physicsProblems(r, 0)).toEqual([expect.stringMatching(/^C' = 0\.00\d outside/)]);
    // a1 with the power of ten misread (6.14e-3 instead of 6.14e-4).
    const r2 = clone(r);
    ((r2.eq27_confirmation as Obj).coefficients as Coef[])[2][1] = 6.14e-3;
    expect(physicsProblems(r2)).toContainEqual(expect.stringMatching(/^nu' = -\d\.\d+ at 80 km is not positive$/));
    // Shares with the trend reversed.
    const r3 = clone(r);
    ((r3.force_shares as Obj).ca_viscous_share as Obj)['110'] = 0.3;
    expect(physicsProblems(r3)).toEqual(['C_A viscous share does not grow with altitude']);
  });
});
