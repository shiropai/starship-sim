# Flight validation data for the radiative-heating model (C108, Duet D-46)

Flight measurements of stagnation-point heating, with the flight state and nose
radius they belong to, for two superorbital entries: FIRE II (11.4 km/s) and
Apollo 4 (spacecraft 017, about 10.7 km/s). The PDFs and the page images are
not committed; each file names the NTRS record, the PDF's SHA-256 and size,
and the printed and PDF page of what it holds.

| File | What | Source, page |
| --- | --- | --- |
| `fire2_flight_state.yaml` | Table I columns (1)-(4): time, altitude, velocity (29 rows); Fig. 1 nose radius of each beryllium layer; the start and end of the three data periods | Cauchon 1967, NASA TM X-1402, pp. 48, 52, 14, 21, 25 |
| `fire2_fig5.yaml` | Fig. 5: stagnation radiometer radiative heating rate, 0.2-4.0 um, log scale, the three data periods (64 points) | Cauchon 1967, p. 57 (PDF 60) |
| `fire2_fig15.yaml` | Fig. 15: Fire II calorimeter heating rate $\dot q_c+\alpha\dot q_r$ from calorimeter data (39 points) | Cauchon 1967, p. 67 (PDF 70) |
| `apollo4_flight_state.yaml` | Table I: time, altitude, velocity, measured stagnation pressure, free-stream density, convective heating (45 rows); effective nose radius 10 ft | Ried et al. 1972, NASA TM X-58091, pp. 13, 7, 17; Lee & Goodrich 1972, pp. 6-7 |
| `apollo4_lg_fig14a.yaml` | Fig. 14(a): heating rate from wafer calorimeter temperatures at S/R = 0.004 (15 circles) | Lee & Goodrich 1972, NASA TN D-6792, p. 39 (PDF 49) |
| `apollo4_lg_fig10.yaml` | Fig. 10: stagnation-point radiative heating rate, flight data band, upper and lower edge (40 + 41 points) | Lee & Goodrich 1972, p. 31 (PDF 41) |

Not read (`primary_cited_not_yet_read`): the FIRE II calorimeter report that
Cauchon (p. 32) cites as ref. 12 for the measured calorimeter rates in Fig. 15.
The numbers here are Cauchon's reproduction.

## Regenerating

```
python -I tools/c108_digitize_fire2.py   <19720063676.pdf> > fire2.json
python -I tools/c108_digitize_apollo4.py <19720016296.pdf> > apollo4.json
python -I tools/c108_digitize_yaml.py fire2.json apollo4.json data/reference/c108_validation
```

Needs `pdftoppm` (poppler) and numpy. The scripts refuse a PDF whose SHA-256
differs from the pinned one. The two `*_flight_state.yaml` files are hand
transcriptions, not generated. `tests/lint/c108_validation_data.test.ts`
checks the script checksums each file records.

## Method

As D-12 and D-45: an affine map from grid-line or tick intersections (least
squares, largest residual reported), two estimates per point (A and B; the
value is B), and the bound $u = r_\text{cal} + \max(2\,\text{px}, |A-B|)/s$ on
the measured axis ($s$ pixels per unit), $u = r_\text{cal}$ on the sampling
axis of a traced curve. It bounds the reading of the figure only, not the
measurement.

What differs from D-45:

- The Cauchon scan is warped, so one affine map does not fit a whole figure
  (residuals of several pixels). Each data period has its own map, fitted to
  the grid lines that bracket it (blocks P1, P2, P3 in the files).
- Curves are followed only through runs of the heavy line's width; longer runs
  are grid lines and are skipped. Fig. 5's steep rise is sampled at fixed
  $\log_{10}\dot q$ and the time read off.
- Fig. 14(a) circles sit on a dense grid: the ring fit masks the grid lines.
- Fig. 10's flight data are a hatched band: per column the outermost runs of
  the hatching are the edges.

## Choices made after seeing results (disclosed)

- Fig. 15 sample times were moved from whole seconds to $n+0.25$ and
  $n+0.75$ s after the first run put points on the whole-second grid lines
  ($|A-B|$ up to 6.5 W/cm²).
- Fig. 15: 1635.5-1636.6 s is left out, where the short heavy segment from
  radiometer data lies on the calorimeter line.
- Fig. 10: edges touching a heavy stroke (the theory curves) are dropped. This
  rule was added after the first run's overlay showed edges on the theory
  curve; it removes about 40 % of the columns.
- Fig. 14(a): the left frame line (29 960 s) leans against the grid lines and
  was dropped from the calibration after the first run gave a 0.55 s residual
  at its own points (0.14 s without it). Seven overlapping circles near
  30 006-30 018 s are not given a value (rule fixed before any value was read).
- The test's velocity tolerance (0.01 km/s), the constant $t-\Delta t$ check
  and the data-period windows for Fig. 5 were set after the data were seen.

## Findings

- Apollo 4 Table I's free-stream density is not reproducible from its printed
  pressure and velocity: $\rho/(144\,g_c\,p_\text{st}/V^2)$ runs 0.92-1.33
  over the 42 rows that print a pressure, where
  $1/(1-\rho_\infty/2\rho_\text{st})$ with $\rho_\infty/\rho_\text{st}\le 1/6$
  allows 1.00-1.09. The header says the density was calculated from the
  pressure measurements; presumably from unrounded or smoothed values. The
  check was planned as a pass condition and dropped after the outcome was
  seen; the test prints the ratios.
- FIRE II's data-period text tables (pp. 14, 21, 25) print feet and km that
  disagree by up to 0.025 km, and fps and km/s by up to 0.021 km/s (period 3
  ending, 26 185 fps against 7.96 km/s; checked again against the page).
  Table I itself agrees to 0.009 km and 0.005 km/s.
- Apollo 4 Fig. 14(a): the circles drawn on the zero line sit slightly below it
  (down to -0.2 Btu/ft²-sec); they are given as read. Lee & Goodrich (p. 8)
  put the wafer calorimeter losses and uncertainties at up to 70 % of the
  measurement at low rates and 40-50 % at high rates.
- Apollo 4 Fig. 10: the report (pp. 6-7) attributes the dip at peak heating and
  the drift after 30 050 s to the radiometer, not the flow.

## Not digitized

- Ried et al. 1972, Fig. 22 (radiant intensity band): the stipple that marks
  the flight data is too faint in this scan to find its edges, and the
  predicted curve runs along them. The report gives the flight data's noise
  level (3 W/cm²-sr) and agreement (within 11 %) in its text (p. 9).
- Fig. 5's offset radiometer and spectral-scan symbols; all theory curves.
