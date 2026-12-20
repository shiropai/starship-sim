# C133 part 0 (D-52): how the separation data were captured

- Source of the rows: R. H. Schmucker, "Status of Flow Separation Prediction in
  Liquid Propellant Rocket Nozzles", NASA TM X-64890, NASA MSFC, November 1974,
  NTRS 19750003989 (https://ntrs.nasa.gov/citations/19750003989), PDF read
  2026-12-15. Printed page = PDF page − 10.
- Tables used: A-1 (p. 46, JPL), A-3 (p. 48, Bristol-Siddeley Gamma), A-4 and
  A-5 (p. 49, Atlas sustainer, J-2S), A-6 (p. 50, J-2). γ from Table I (p. 14).
- Method: the text layer of the PDF (pdftotext -layout) was read row by row
  and every row used was checked against the rendered page image. Values are
  copied as printed; no value is recomputed. A blank Δp_i cell is `null`.
- Rows of A-1 and A-3 are only those with 15 ≤ p_c/p_a ≤ 20 (Summerfield range).
- Known printed inconsistencies (kept as printed): J-2 rows with p_c 200 and 201
  N/cm² print p_i/p_a .379/.380 though 3.8/9.8 = .388; the Gamma row with p_c
  147 prints .392 though 3.9/9.7 = .402. The test lists them.
- Correlations: Schmucker, NASA TM-77396 (1984), NTRS 19840011402
  (https://ntrs.nasa.gov/citations/19840011402): eq. (7) Summerfield p. 37,
  eq. (8)/(9) Schilling p. 37, eq. (10) Kalt–Bendall p. 37, eq. (11) Schmucker
  p. 38, Mi ≤ 5 p. 39, accuracy 5–10 % p. 24 and p. 31, large engines as an
  upper separation limit p. 35–36.
