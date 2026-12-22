# C76 independent reference values (Duet D-30)

Captured 2026-12-13. Each file in this folder names its source, page and
transcription method. Summary:

| File | Source | Pages | Method |
|---|---|---|---|
| `reshotko_beckwith_1958.yaml` | Reshotko & Beckwith, NACA Report 1379 (1958), NTRS 19930092361 | Table III(a), III(b) p. 19 (PDF p. 55); eqs. (65)–(68) p. 14 (PDF p. 20) | page image at 200 dpi, read by eye; text layer only to find the tables |
| `tm2008_ksc_density_cv.yaml` | NASA/TM-2008-215633, NTRS 20090022159 | Table 3-15, pp. 3-18–3-19 (PDF pp. 242–243) | text layer (`pdftotext -layout`); rows 0–45 checked against the page image |

## Files and hashes

- NACA Report 1379 PDF, 55 pp, SHA-256
  `e758a99fe75089be96fb13f560f6b3028a56e248f9c00de907d33b832a859dc3`
- NASA TP-2914 (Tauber 1989), NTRS 19890017745, 40 pp, SHA-256
  `16bc0fc2100b988653043a49949e9cc58842bf31a3e558d3900acbef10c3aa34`
  (eq. (41) and its assumptions, p. 7; read, no values taken)
- NASA/TM-2008-215633 PDF, SHA-256
  `896d715558417b1f47fe5c1dd888203598cfce63bbcdfb189ca7e482d8e4927f`

## Transcription checks

- NACA 1379 Table III prints a third column that is the ratio of the first
  two (f''/θ' for Pr 1, f''/g' for Pr 0.7). The test recomputes it and
  requires agreement within the error of printing all three to four decimal
  places. For Pr 0.7 the last column, ((t_w − t_0)/(t_w − t_aw)) θ'_w, equals
  θ'_w t_0/t_aw at t_w = 0; the test checks it against the adiabatic-wall
  temperatures printed in the insulated-wall block of the same table.
- Eq. (68): the exponent of cos Λ is 3/2 (enlarged crop of the page image;
  the text layer reads it as "l"). Eq. (67), the incompressible limit, is 1/2.

## How the references are used

- **Sweep dependence, Pr 1.** Eq. (68), M∞ → ∞, t_w/t_0 = 0:
  q(Λ)/q(0) = θ'_w(sec²Λ)/θ'_w(1) · cos^{3/2}Λ. For Pr 1 the recovery
  temperature is t_0 at every yaw, so the coefficient ratio is the flux ratio.
- **Sweep dependence, Pr 0.7 (air) 【推導】.** Eq. (68) is written for Pr 1.
  The same steps with Table III(b): at t_w = 0 the flux is ∝ θ'_w t_0 (the
  heat-transfer coefficient is ∝ θ'_w t_0/t_aw and multiplies t_aw − t_w), and
  the pressure and velocity-gradient factor of eq. (66) is the same
  cos^{3/2}Λ. So q(Λ)/q(0) = θ'_w(sec²Λ)/θ'_w(1) · cos^{3/2}Λ with the Pr 0.7
  θ'_w. This is a derivation from the report's definitions, not a printed
  result.
- **Radius and density scaling.** Eq. (65): at fixed Mach number and
  temperatures the coefficient is ∝ √(p∞ u∞ /(μ_w D R t_w)) times functions of
  Mach number only, so q ∝ D^−1/2 and ∝ ρ∞^1/2.
- **Band.** Decision record 0009 (±25 %), fixed 2026-12-05, before these
  comparisons.
- **σ (Stefan–Boltzmann).** σ = 2π⁵k⁴/(15h³c²) from the exact h, k, c that
  define the 2019 SI (26th CGPM, 2018, Resolution 1). The page of the SI
  Brochure and the NIST CODATA page could not be opened from this session
  (hosts not allowed) 【找不到 page】; the values are the defining constants
  themselves, also cited in core/src/env/constants.rs.

## Results (2026-12-13, at commit time)

- Pr 1, eq. (68): eq. (41) / reference = 1.003 … 1.097 over Λ = 24°–67°.
- Pr 0.7, Table III(b): 1.083 (37.8°), 1.185 (54.7°), 1.289 (66.9°). The last
  point is outside the ±25 % band; see the PR question.
- Radius and density scaling: exact (0.0).
- σ from SI constants vs radiative_equilibrium_flux: 3.3e−11.

## Searched and not used

- TP-2914 has no table of eq. (41) values and no swept-cylinder comparison
  figure in its figure list (Fig. 3 is the sphere data).
- TM-2008-215633 Table 3-15 σ(ρ)/ρ: the C76 density test compares
  `sigma_rel` with max(|max|, |min|)/3 of Table 3-14. Table 3-15 gives σ(ρ)/ρ
  directly; it equals (max − min)/6 of Table 3-14 at most levels and is up to
  2.2 times smaller than max(|max|, |min|)/3 (0 km) and larger at 20 km. Which
  of the two the model should follow is a model decision, asked in the PR.

## D-81: sweep law derived from TP-2914 eq. (36) (review 1 ruling (b))

`core/src/thermo/stagnation.rs::tauber_swept_cylinder` replaces the cos Λ of
TP-2914 eq. (41) with the sweep dependence derived from eq. (36); spec §16.1
rule 9 model adjustment, flag MA 【推導】.

1. Eq. (36), TP-2914 p. 5 (PDF p. 9): Nu_w/√Re_w = 0.57 Pr_wf^0.4
   (ρ_e μ_e/ρ_w μ_w)_s^n, n = 0.45 for a ratio ≤ 1 (36a), 0.67 for ≥ 1 (36b),
   so q_w ∝ √(ρ_w μ_w du_e/dx) (ρ_e μ_e/ρ_w μ_w)_s^n (h_aw − h_w).
2. Constant pressure across the boundary layer, perfect gas, μ ∝ T^0.71
   (TP-2914 p. 6, PDF p. 10): ρμ ∝ p T^(ω−1), so ρ_w μ_w ∝ p_s at a fixed wall
   state and (ρ_e μ_e/ρ_w μ_w)_s = (h_w/h_e)^0.29.
3. p_s ∝ cos²Λ: Newtonian stagnation pressure, TP-2914 eq. (39b) (p. 6, PDF
   p. 10), applied to the chordwise component V cos Λ (NACA Report 1379
   p. 13: "u∞ is the chordwise component of the free-stream velocity").
4. du_e/dx ∝ cos Λ: Newtonian velocity gradient, TP-2914 eq. (39a) (p. 6,
   PDF p. 10), with p_s − p∞ ∝ cos²Λ and ρ_s independent of Λ (NACA 1379
   eq. (62), modified Newtonian for M∞ cos Λ > 1.5, pp. 13–14).
5. h_e = h∞ + ½V²cos²Λ (chordwise flow stagnated, spanwise flow kept; NACA
   1379 p. 14, t_N0/t_0 = cos²Λ in the M∞ → ∞ limit).
6. h_aw = h∞ + ½V²(1 − 0.18 sin²Λ), TP-2914's own definition under eq. (41)
   (p. 7, PDF p. 11): the 0.18 is the unrecovered part of the spanwise
   kinetic energy (a recovery factor of 0.82). It is the source of the
   (1 − 0.18 sin²Λ) in eq. (41), so it enters through h_aw only and is not
   multiplied on again (ruling (b) condition 2).
7. Result: q(Λ) = q_41(0) · cos^1.5 Λ · R(Λ)^n(Λ)/R(0)^0.45 ·
   (h_aw(Λ) − h_w)/(h_aw(0) − h_w), R evaluated at every Λ with the actual
   wall enthalpy (condition 1). For a cold wall R < 1 everywhere and the
   law is cos^(1.5 + 2·0.45·(0.71 − 1)) = cos^1.239 Λ times the h_aw factor.

NACA 1379 Table III(a) and III(b) are the t_w/t_0 = 0 blocks (cold wall);
the C76 comparison uses h_w = 0 (`q_impl`), the same condition (condition 3,
checked 2026-12-19 against the transcription header).

Pass condition (condition 4, decision 0009, written into the test before the
rerun): Pr 0.7 and Pr 1, every tabulated point within ±25 %. Result
2026-12-19: Pr 0.7 1.023 – 1.038, Pr 1 0.873 – 0.981; the pre-D-81 eq. (41)
law gave Pr 0.7 1.083 – 1.289 and is the counterexample.

## Part 7: turbulent windward line (ruling 42, 2026-12-23)

Files: `tr_r104_fig4.csv` and `tn_d3094_fig12.csv` (digitized; method and reading error in their headers),
`equilibrium_air.csv` (NASA CEA v3, written by `tools/equilibrium_air_table.py`). Read from page images, not from
the text layer, which garbles the equations.

| Source | PDF SHA-256 |
|---|---|
| NASA TR R-104, https://archive.org/details/DTIC_ADA377149 | 9f6283a74b0cf706fcc2c28a4c9fd4765fd722713f12a4192d5669758bdb7f6e |
| NASA TN D-3094, https://ntrs.nasa.gov/citations/19660002863 | f1fa383edaf7597cc7206b6eece2168b949900f5d43b28108f2980a6d2530b0c |
| NASA TM-1998-112224, https://ntrs.nasa.gov/citations/19980037838 | 29ba383586c00fc415704850483a98c87cfc75f89a73bd1ffc341c718572252b |
| Coleman & Poll, https://ntrs.nasa.gov/citations/20000081770 | af5cbd4858ce746f19f346811ed46c5e65a4e9c2f284262e9f47d998d97ace5a |

TR R-104 eq. (2), report p. 7 (PDF p. 10):

    h_s D/k_inf = (u_R,inf D/nu_inf)^(n/(n+1)) N_Pr^(1/3) (a (mu_w/mu_0) (T_inf p_s)/(T_w p_inf))^(n/(n+1))
                  (sin L)^((n-1)/(n+1)) [ (49/376) (mu_0/mu_inf) cos L ((D/u_inf) du_1/dx)_s ]^(1/(n+1))

Constants, same page: "these values were taken as a=0.0228 and n=4". The 49/376 is E/delta, eq. (A10), report
p. 19 (PDF p. 22), from the profiles U/U_1 = (Z/delta)^(1/7), V/V_1 = (Z/delta)^(1/5), eq. (A9).

Eq. (A16), report p. 19:

    h_s l/k_0 = N_Pr^(1/3) (u_R,inf l/nu_0)^(n/(1+n)) (a mu_r rho_r/(mu_0 rho_0))_s^(n/(1+n))
                (sin L)^((n-1)/(n+1)) ( (49/376) cos L (l/u_inf) du_1/dx )_s^(1/(1+n))

Reference state, report p. 19, below eq. (A17): the reference quantities "were evaluated at the wall temperature
for comparison with the experimental data of the present report". In general r is "some reference point within the
boundary layer" (p. 18, below eq. (A5)). TN D-3094 p. 10 takes "the local value external to the boundary layer".

End region of TN D-3094 fig. 12(b), p. 10: the low heat transfer at the left of the curve "could be caused either
by end effects or by a tendency to retain laminar flow in this region". Of the 34 points at 40 and 60 deg, 28 are
judged; the 6 points with l/D <= 2 are left out on this ground, and 4 of those are outside 25 %.

Transition in TN D-3094, p. 13: undisturbed cylinder at 60 deg "approximately 1.4 x 10^5" (fig. 17(b)), "close to
that" at 45 deg (fig. 16(b)).

Transition, TM-1998-112224 section 1.3.2: p. 11, Poll's correlation with a gross disturbance begins at R* = 250 and
is complete at 384; p. 12, without trip wires "attachment-line transition occurred at" R_inf,D = 0.7-0.8e6
(R* = 650-700), independent of the tunnel noise (Mach 3.5, 45 and 60 deg).

## Part 8: stagnation point with two radii of curvature (rulings 44 and 45, 2026-12-23)

Files: `tn_d5121_table1.csv` (measured), `tm84580_sts2.csv` (calculated). Read from page images.

| Source | PDF SHA-256 |
|---|---|
| NASA TM-84580, https://ntrs.nasa.gov/citations/19830007318 | 7348ab6c2b472f803db76464fd2d49d984d9925bdeef9fa08d19acd8597f37f3 |
| NASA TN D-5121, https://ntrs.nasa.gov/citations/19690013192 | 0fffb8e96174a7a11860060338ce563b60462bcb8ccd88842d244ff4f2ef6c20 |
| NASA CR-817, https://ntrs.nasa.gov/citations/19670020804 | 3b2d2c03f111c2592f0389c0627b7e0e15902bfc7c94b2813c10f07c0bd4f0f7 |
| NACA TN 3513, https://ntrs.nasa.gov/citations/19930084208 | 484b9ea1689c90790f9504ce9ed77fdcf208dedfd4697164bc38cdc1044b1c10 |

TM-84580 eqs. (4a), (4b), (5), (6), (7), report pp. 4-5 (PDF pp. 5-6):

    (du_e/dx)_s = (1/R_x) sqrt(2 (p_s - p_inf)/rho_s),  (dw_e/dz)_s = (1/R_z) sqrt(2 (p_s - p_inf)/rho_s),  k = R_x/R_z
    q_axi = 0.76 Pr^-0.6 (rho_w mu_w)^0.1 (rho_e mu_e)^0.4 [1 + (Le^0.52 - 1) h_D/H_s] (H_s - h_w) sqrt((du_e/dx)_s)
    q = sqrt((1 + k)/2) q_axi(R_x)

p. 5: the effect "is to yield an effective velocity gradient which is the average of the two principal velocity
gradients". p. 9: "no other experimental or calculated heating rates are known to be available for general
three-dimensional stagnation points".

TN D-5121 p. 7 (PDF p. 9), on the scatter of its heat-transfer data: "This inconsistency is attributed to possible
errors of ±10 percent in the heat-transfer data due to inability to measure the skin thickness exactly." (The text
layer reads "40 percent"; the page image shows ±10.) Test conditions, p. 4: Mach 8.0, stagnation temperature 1460 R
(811 K), stagnation pressure 1000 psia (6895 kN/m2), all models R_B = 2.0 in (5.08 cm). Pressures were measured in
the pitch plane and across it; the gradients come from those pressures (p. 6). The wall temperature is not stated.

CR-817 table I, p. 28 (PDF p. 30), cold wall (g_w = 0), no mass transfer: g_w'/(1 - g_w) = 0.6058 at c = 1, 0.5257 at
c = 0.5, 0.4362 at c = 0, c the ratio of the two velocity gradients.

NACA TN 3513 (Reshotko and Cohen, 1955), the theory TN D-5121 used for its calculated column: eqs. (B2), Pr 0.7, the
product of density and viscosity constant through the layer and equal to the wall's; fig. 1(b), p. 15 (PDF p. 16),
Nu/sqrt(Re_w) about 0.61 at t_w/t_0 = 0, 0.62 at 0.2, 0.64 at 0.6, 0.66 at 1 (read by eye). Used only to look for the
cause of the failed comparison.

## Part 9: axisymmetric stagnation point, measured in air (ruling 47, 2026-12-23)

Files: `tn4354_table1a.csv` (table, page image), `tn_d4255_fig4.csv`, `tn_d777_fig5.csv` (digitised). Selection and
gates: docs/findings/C76_axisymmetric_stagnation_method.md, fixed before any figure was read.

| Source | PDF SHA-256 |
|---|---|
| NACA TN 4354, https://ntrs.nasa.gov/citations/19930085227 | a770bdecba03455dbd4126faaf806dca7e7978f063524c0fa5bb0db55b92b78b |
| NASA TN D-4255, https://ntrs.nasa.gov/citations/19680002343 | 800f6aeba971a2730f43cefa1063a54d150adbf74748e7ce84696f4f3ce6ed0d |
| NASA TN D-777, https://ntrs.nasa.gov/citations/20040047120 | a40966dd927433014bf4be1830e3c13b8fc858454e7d112b5b4d2e49d8051d81 |

Digitising: 600 dpi; the shape of the symbol (square or disc 50 px, ring 66 px) fitted to the page, twice with
different sizes and grey levels. TN D-777 is read between the four grid lines around each point, TN D-4255 from straight
lines through all axis ticks (largest residual 0.047 MJ/kg and 0.008). The two readings differ by at most 2 ft/s and
4 Btu/(ft2 s), and by 0.01 MJ/kg and 0.004. The means are stored. A first reading by bounding boxes was dropped before any
use: symbols that touch each other or a grid line made the boxes too wide.

While the unit on the axis of TN D-4255 was checked, the formula was estimated by hand at one point (about 0.66 of the
measured value). The list and the gates had been committed before that and were not changed.

### Check of the vertical axis of TN D-4255, figure 4 (ruling 48 sections 3 and 8)

Appendix A, printed p. 11, read from the page image: 100 atm, (A2): q sqrt(R/p) = (34 + 1.6 M0)(u/10^4)^(2.57 - 0.013 M0);
0.1 atm, (A3): (30.8 + 1.255 M0)(u/10^4)^(2.69 - 0.0134 M0). The units of u and q are not stated; ft/s and
Btu ft^0.5/(ft2 s atm^0.5) are derived (they fit figure 5, below). M0 = 28.97 for air, u = sqrt(2H).

Curves drawn in figure 4 over the equations, read with the same axis fit as the data:

| H, MJ/kg | 10 | 16 | 20 | 28 | 40 |
|---|---|---|---|---|---|
| (A2), 100 atm | 1.047 | 1.079 | 1.093 | 1.100 | 1.116 |
| (A3), 0.1 atm | 1.101 | 1.104 | 1.096 | 1.073 | 1.054 |

The drawn curves are 5 to 12 % above the equations and THE CAUSE IS NOT KNOWN. It is not one factor (one ratio rises, the
other falls), so it does not look like a wrong scale. Figure 5 (50 % CO2, 50 % N2) with the constants of the appendix table:
0.1 atm within 1.5 % from 12 to 28 MJ/kg (1 to 3 % low from 34 to 46), 100 atm 2 to 4.5 % high; so the units are right.

The text says the data are "about 15 percent higher" than predicted for 100 atm. The eight points are 19 % above the curve as
drawn (10 to 27 %) and 29 % above the equation, on average. The readings are kept: there is no basis for a correction. If the
points were 8 to 9 % high as well, the mean of this set would be about 0.71 and the low side of the error range 0.70 instead of
0.60; the turbulent barrel would then be below the limit in 2 of the 18 combinations of C50 instead of 1, and nothing else
would change. 0.60 is the more cautious choice.
