# C127 — NASA TR R-6 Figs. 8(b)–(e): Riemann-wave (Mach disk) location, supersonic nozzles (D-89)

Source: E. S. Love, C. E. Grigsby, L. P. Lee, M. J. Woodling, *Experimental and
Theoretical Studies of Axisymmetric Free Jets*, NASA Technical Report R-6,
Langley Research Center, 1959. NTRS 19980228067,
https://ntrs.nasa.gov/api/citations/19980228067/downloads/19980228067.pdf,
SHA-256 `90ff299747ab1d6bc88367961fc08790b02861127002b2a299bf51683db1da7e`,
13 233 862 bytes, read 2026-12-18. Printed page n is PDF page n + 6.

Purpose: the D-36 review 1, item (a), asks for these figures as the reference for
the D-36 Mach-disk correlation beyond the sonic nozzle (D-36 has Fig. 8(a),
M_j = 1.00).

| File | Figure | M_j | Report page (PDF) | Markers kept / excluded | Curve samples |
|---|---|---|---|---|---|
| `fig8b_mj150.yaml` | 8(b) | 1.50 | 83 (89) | 29 / 1 | 654 |
| `fig8c_mj200.yaml` | 8(c) | 2.00 | 84 (90), printed sideways | 25 / 0 | 261 |
| `fig8d_mj250.yaml` | 8(d) | 2.50 | 85 (91) | 12 / 2 | 289 |
| `fig8e_mj300.yaml` | 8(e) | 3.00 | 85 (91) | 8 / 2 | 63 |

Each file holds: the source and page offset; the figure caption and pages; the
report's own statements on Fig. 8 (p. 6); the test conditions (nozzles designed
for gamma_j = 1.400, dry-air supply, nozzle accuracy, pp. 3–4); the report's
only words on data scatter, quoted as printed (p. 5); the search for data with
gamma_j other than 1.4; the grid crossings used for calibration; every kept
marker with its theta_N, value, uncertainty and fit pixels; the excluded markers
and why; the stacked-symbol boxes; and samples of the faired theta_N = 0 deg curve.

## Regenerate

```
python3 -I tools/c127_digitize_tr_r6.py 19980228067.pdf > trr6_fig8.json
python3 -I tools/c127_digitize_yaml.py trr6_fig8.json data/reference/c127_tr_r6
```

Only numpy and poppler's `pdfimages` are needed. The script refuses a PDF with
another checksum. The page images are not committed.

## Method and labels

- 【推導】 Values are read from the printed figure. The page's own 300 dpi bilevel
  scan is taken out with `pdfimages` (no resampling). Every grid line is fitted on
  its own; the crossings of the fitted lines calibrate an affine pixel → data map
  (largest residual stored per file).
- 【推導】 Marker kinds, hence theta_N, are read by eye from enlarged crops and
  seeded by hand in `CONFIG`; template scores do not separate the five kinds on
  this scan. The centre is refined with the legend's own symbol (fit A, the value)
  and a second score that penalizes dark pixels inside the outline (fit B).
- 【推導】 All kept markers were judged open symbols (distance to the Riemann wave).
  No half-filled (semiopen, focal-point) symbol was seen outside the stacks.
- 【推導】 The low-pressure stacks are boxes drawn by eye; only the markers noted
  "in stack" inside them could be read.
- Uncertainty, per axis: calibration largest residual + max(2 px, |A − B|) / (px
  per unit) for markers, + 2 px / (px per unit) for curve samples. It bounds the
  reading of the figure only. The report gives no numerical scatter.
- 【找不到】 TR R-6 has no measured Riemann-wave location for gamma_j other than 1.4:
  the experiments are air jets, and the effect of gamma_j appears only in
  calculations (figs. 13, 15, 18, 48–51, 64). Pages read are listed in each file.

Checks: `tests/lint/c127_tr_r6.test.ts`.
