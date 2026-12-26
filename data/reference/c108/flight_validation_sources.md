# C108 part 2 (D-28): flight data looked at for validation

Each entry gives what the report provides and whether D-28 uses it. PDFs were fetched from NTRS on 2026-12-12.

## FIRE II: used (C108_radiation test 6)

- Dona L. Cauchon, "Radiative Heating Results from the Fire II Flight Experiment at a Reentry Velocity of 11.4 Kilometers per Second", NASA TM X-1402 (L-4894), NASA Langley Research Center, July 1967. NTRS 19720063676 (author and numbers from the NTRS record).
- PDF: 71 pages, 5 129 264 bytes, SHA-256 `96eddf79832c703902ed53b006ab87700c180c994cd658f50e53d0d2fd96991b`. A scan with no text layer; all values were read from the page images. Report page n is PDF page n + 3.
- Values used:
  - p. 31: at t = 1642.65 s the measured radiative heating for λ > 0.2 µm was about 330 W/cm², and the inferred vacuum-ultraviolet part 210 W/cm², so "the radiative heating rate for λ < 4.0 µ was indicated therefore from the Fire II experiment (at t = 1642.65 seconds) to be about 540 W/cm²". p. 30 gives the VUV inference (mean absorptance and coupling corrections).
  - Table I, p. 48: t 1642.0 s, h 55.48 km, V 10.71 km/s, ρ∞/ρ0 0.5074E-3; t 1643.0 s, h 53.04 km, V 10.48 km/s, ρ∞/ρ0 0.6624E-3. ρ0 = 1.178 kg/m³ (list of symbols, p. 5).
  - Table I, p. 49: at 1643 s the nonequilibrium radiative heating estimate (ref. 18) is 11 W/cm², so the flow at this time is close to equilibrium, which is what TM-102652 assumes. The same row gives a shock standoff δ_ne of 3.92 cm.
  - Fig. 1, p. 52: beryllium heat-shield layer 2 has nose radius 0.805 m (diameter 0.630 m). The second data period, 1642.47–1648.18 s, is on layer 2.
  - Appendix B, pp. 38–40: for the stagnation total radiometer in the second data period the maximum deviation is +53 % / −38 %; the root-sum-square uncertainty is ±23 % (calibration ±10 %, spectral distribution ±10 %, telemetry ±15 %, readability ±10 %).
- 【推導】: V and ln ρ at 1642.65 s are interpolated linearly in time between the two Table I rows. The +53/−38 % band is the radiometer's (λ > 0.2 µm); the 540 W/cm² total also contains an inferred VUV part, so applying that band to the total is an assumption.
- Result (C108_radiation, run 2026-12-12): Q_TM 5.141 MW/m² against 5.40 MW/m², ratio 0.952, inside [0.62, 1.53] and also inside the ±23 % RSS band. TM-102652 δ 3.91 cm against Cauchon's δ_ne 3.92 cm.

## Apollo 4: not used

- R. C. Ried Jr., W. C. Rochelle and J. D. Milhoan, "Radiative Heating to the Apollo Command Module: Engineering Prediction and Flight Measurement", NASA TM X-58091 (MSC-06834), NASA Manned Spacecraft Center, April 1972. NTRS 19720017314. PDF SHA-256 `fd15b1a55ad659527137e3b36dfc6423fa127e5ef36fec01d1137807fa07748a`.
- The radiometer looked through a quartz window and measured only the visible and infrared part (about half of the radiation), reported as intensity (W/cm²-sr) within 11 % with 3 W/cm²-sr noise. There is no measured total flux to compare with TM-102652's Qr without a spectral model, so it is not used.

## STS-2 to STS-5 catalytic data: 【找不到】 (flow data not sufficient)

- D. A. Stewart, J. V. Rakich (NASA Ames Research Center) and M. J. Lanfranco (Informatics, Inc.), "Catalytic Surface Effects on Space Shuttle Thermal Protection System During Earth Entry of Flights STS-2 Through STS-5", NTRS 19840002085 (the NTRS title says "space thermal protection system"; the title page says "Space Shuttle"). PDF: 19 pages, 781 859 bytes, SHA-256 `f03319adcfbcb81f6868ce967b63d10890d1b9a74b0ee9f4c2b37df442d6b3f1` (scan with OCR layer).
- What it provides: the RCG reaction-rate constant from Ames arc-jet tests, "roughly k = 25 cm/sec to k = 100 cm/sec" over the midfuselage, taken as constant k_w = 100 cm/s in the reacting boundary-layer computation, and k_w = 200 cm/s to match STS-5; emittance before and after flight; flight surface temperatures shown as normalized curves (Figs. 14–15) against the authors' own reacting and equilibrium boundary-layer results.
- What it does not provide: boundary-layer edge conditions (edge density, viscosity, velocity gradient, Schmidt number) or wall conditions in tabular form. The Goulard-factor routine of D-13 (`try_goulard_factor(sc, beta, rho_e, mu_e, rho_w, k_w)`) needs those, so a flight comparison would have to invent them. No `C108_catalytic_flight*.rs` test is written.
- Also, D-13 (PR #19, `core/src/thermo/catalytic.rs`) is not merged into main, so a test on main cannot call it yet.
