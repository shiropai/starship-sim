// C108 / D-71 — Goulard catalytic factor: primary-source check of the D-13
// 【推導】 form (docs/duet-review/D-13-review-1.md, item 3).
// Pass: (1) data/reference/c108_goulard/sources.yaml records, for every source,
// the NTRS id, PDF SHA-256, page and equation number, and the original paper's
// status; (2) source A (Reddy, NASA CR-760, 1967, eq. 1.5), coded here from the
// printed terms, equals the D-13 form for j = 1 at every sampled state; (3) the
// dimensional check that motivated D-13 holds for the D-13 form and fails for
// the forms without the square root and without the −1; (4) source B (Scott,
// NASA TN D-7113, 1973, eq. 2) with u_inf^(1/2) is dimensionless and equals the
// D-13 form under the substitutions recorded in the yaml, to the 3-digit
// rounding of 0.665, while the printed u_inf^1 is not dimensionless; (5) the
// core source still has the confirmed structure.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { parse } from 'yaml';

const root = (p: string) => fileURLToPath(new URL(`../../${p}`, import.meta.url));
const read = (p: string) => readFileSync(root(p), 'utf8');
const ref = parse(read('data/reference/c108_goulard/sources.yaml'));

// ---- (2) the two printed forms -------------------------------------------
// D-13 / core form, written out again here (not imported from core).
const phiD13 = (sc: number, beta: number, rhoE: number, muE: number, rhoW: number, kw: number) =>
  1 / (1 + (0.47 * sc ** (-2 / 3) * Math.sqrt(2 * beta * rhoE * muE)) / (rhoW * kw));
// Source A, CR-760 eq. (1.5): phi = k_w/(k_w + S), S = 0.47·2^(j/2)(β μ_e ρ_e)^(1/2) Sc^(-2/3) ρ_w^(-1).
const phiReddy = (sc: number, beta: number, rhoE: number, muE: number, rhoW: number, kw: number, j = 1) => {
  const s = 0.47 * 2 ** (j / 2) * Math.sqrt(beta * muE * rhoE) * sc ** (-2 / 3) / rhoW;
  return kw / (kw + s);
};

// Sample states spanning arc-jet and entry stagnation conditions (test inputs,
// not vehicle data): Sc, β [1/s], ρ_e [kg/m³], μ_e [Pa s], ρ_w [kg/m³], k_w [m/s].
const states: [number, number, number, number, number, number][] = [];
for (const sc of [0.4, 0.5, 0.7])
  for (const beta of [1e3, 2e4, 3e5])
    for (const rhoE of [1e-4, 3e-3])
      for (const kw of [0.1, 3, 50, 1e3])
        states.push([sc, beta, rhoE, 1.5e-4, rhoE * 4, kw]);

// ---- (3) dimensional analysis: exponents of [M, L, T, K] -------------------
type Dim = [number, number, number, number];
const dim: Record<string, Dim> = {
  one: [0, 0, 0, 0],
  beta: [0, 0, -1, 0], // 1/s
  rho: [1, -3, 0, 0],
  mu: [1, -1, -1, 0], // Pa s = kg/(m s)
  kw: [0, 1, -1, 0], // m/s
  u: [0, 1, -1, 0],
  R: [0, 1, 0, 0], // model radius
  T: [0, 0, 0, 1],
  P: [1, -1, -2, 0],
  Rbar: [1, 2, -2, -1], // J/(kmol K) = kg m²/(s² K kmol); kmol cancels with M
  Mw: [0, 0, 0, 0], // kg/kmol; kg cancels in Rbar/M, kmol not tracked
};
const mul = (...ds: [Dim, number][]): Dim =>
  ds.reduce<Dim>((acc, [d, p]) => acc.map((x, i) => x + p * d[i]) as Dim, [0, 0, 0, 0]);
const isDimensionless = (d: Dim) => d.every((x) => Math.abs(x) < 1e-12);
// Rbar/M together carry J/(kg K) = m²/(s² K): treat the pair explicitly.
const RbarOverM: Dim = [0, 2, -2, -1];

describe('C108 Goulard source record (D-71)', () => {
  it('records each source with id, page, equation and checksum', () => {
    expect(ref.original.status).toMatch(/【找不到】/);
    expect(ref.original.citation).toMatch(/Jet Propulsion, vol\. 28, no\. 11, Nov\. 1958, pp\. 737-745/);
    expect(ref.sources.map((s: { id: string }) => s.id)).toEqual(['A', 'B', 'C']);
    for (const s of ref.sources) {
      expect(s.ntrs).toMatch(/^\d{11}$/);
      expect(s.url).toBe(`https://ntrs.nasa.gov/citations/${s.ntrs}`);
      expect(s.pdf_sha256).toMatch(/^[0-9a-f]{64}$/);
      expect(Number.isInteger(s.page_pdf)).toBe(true);
      expect(s.equation).toMatch(/^\(\d+(\.\d+)?\)$/);
    }
    const a = ref.sources[0];
    expect(a.publisher).toMatch(/CR-760/);
    expect([a.page_pdf, a.page_printed, a.equation]).toEqual([20, 6, '(1.5)']);
    expect(a.comparison_with_d13.verdict).toMatch(/identical/);
    expect(ref.search_log.length).toBeGreaterThanOrEqual(3);
  });

  it('source A (CR-760 eq. 1.5, j = 1) equals the D-13 form', () => {
    let worst = 0;
    for (const s of states) worst = Math.max(worst, Math.abs(phiReddy(...s) - phiD13(...s)));
    expect(worst).toBeLessThan(1e-15);
    // Two-dimensional flow (j = 0) is a different, non-matching case: guard that the
    // comparison would notice a wrong j.
    const s = states[10];
    expect(Math.abs(phiReddy(...s, 0) - phiD13(...s))).toBeGreaterThan(1e-3);
  });

  it('limits printed in source A hold for the D-13 form', () => {
    const [sc, beta, rhoE, muE, rhoW] = states[0];
    expect(phiD13(sc, beta, rhoE, muE, rhoW, 0)).toBe(0);
    expect(phiD13(sc, beta, rhoE, muE, rhoW, 1e15)).toBeGreaterThan(1 - 1e-9);
  });

  it('dimensional check: D-13 term is dimensionless, the two unrestored forms are not', () => {
    // 0.47 Sc^(-2/3) (2 β ρ_e μ_e)^(1/2) / (ρ_w k_w)
    const d13 = mul([dim.beta, 0.5], [dim.rho, 0.5], [dim.mu, 0.5], [dim.rho, -1], [dim.kw, -1]);
    expect(isDimensionless(d13)).toBe(true);
    // As printed in source C (Stewart, TM-112206, eq. 6): no square root.
    const noSqrt = mul([dim.beta, 1], [dim.rho, 1], [dim.mu, 1], [dim.rho, -1], [dim.kw, -1]);
    expect(isDimensionless(noSqrt)).toBe(false);
    // As printed: no −1 on the brace → φ = 1 + x runs from ∞ (k_w → 0) to 1, not 0 … 1.
    const [sc, beta, rhoE, muE, rhoW] = states[0];
    const noInverse = (kw: number) => 1 + (0.47 * sc ** (-2 / 3) * Math.sqrt(2 * beta * rhoE * muE)) / (rhoW * kw);
    expect(noInverse(1e-6)).toBeGreaterThan(1);
    expect(noInverse(1)).toBeGreaterThan(1);
  });

  it('source B (TN D-7113 eq. 2): u_inf^(1/2) matches D-13; printed u_inf^1 is not dimensionless', () => {
    // T_w/k_w · (Rbar μ_e/(R P_s T_e M))^(1/2) · u_inf^p · [...]^(1/4)
    const scott = (p: number) =>
      mul([dim.T, 1], [dim.kw, -1], [RbarOverM, 0.5], [dim.mu, 0.5], [dim.R, -0.5], [dim.P, -0.5], [dim.T, -0.5], [dim.u, p]);
    expect(isDimensionless(scott(0.5))).toBe(true);
    expect(isDimensionless(scott(1))).toBe(false);

    // Numerical equivalence under the yaml's substitutions (ideal gas at P_s for
    // ρ_w and ρ_e, β = (u/R)[ε(2 − ε)]^(1/2), ε = ρ_inf/ρ_e), test inputs only.
    const RbarM = 8314.462618 / 28.96; // J/(kg K), air-like test value
    let worstRel = 0;
    for (const [sc, uInf, radius, ps, tE, tW, eps, muE, kw] of [
      [0.5, 3000, 0.05, 2e4, 5000, 400, 0.1, 1.5e-4, 5],
      [0.6, 6000, 0.3, 5e3, 7000, 1200, 0.07, 2e-4, 50],
      [0.45, 7500, 1.0, 1e4, 6500, 1500, 0.06, 1.8e-4, 0.5],
    ]) {
      const rhoE = ps / (RbarM * tE);
      const rhoW = ps / (RbarM * tW);
      const beta = (uInf / radius) * Math.sqrt(eps * (2 - eps));
      const viaD13 = phiD13(sc, beta, rhoE, muE, rhoW, kw);
      const viaScott =
        1 /
        (1 +
          ((0.665 * tW) / (sc ** (2 / 3) * kw)) *
            Math.sqrt((RbarM * muE) / (radius * ps * tE)) *
            Math.sqrt(uInf) *
            (eps * (2 - eps)) ** 0.25);
      worstRel = Math.max(worstRel, Math.abs(viaScott - viaD13) / viaD13);
    }
    // 0.665 vs 0.47·√2 = 0.66468: relative coefficient difference 4.8e-4 bounds the φ difference.
    expect(Math.abs(0.665 - 0.47 * Math.SQRT2) / 0.665).toBeLessThan(5e-4);
    expect(worstRel).toBeLessThan(5e-4);
  });

  it('core/src/thermo/catalytic.rs keeps the confirmed structure', () => {
    const src = read('core/src/thermo/catalytic.rs');
    expect(src).toMatch(/pub const GOULARD_COEFF: f64 = 0\.47;/);
    expect(src).toMatch(/pow\(sc, -2\.0 \/ 3\.0\) \* \(2\.0 \* beta \* rho_e \* mu_e\)\.sqrt\(\)/);
    expect(src).toMatch(/let wall = rho_w \* k_w;/);
    expect(src).toMatch(/1\.0 \/ \(1\.0 \+ diffusion \/ wall\)/);
  });
});
