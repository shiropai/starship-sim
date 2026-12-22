# C108 reference data: capture record (Duet D-13)

## Berry & Horvath Fig. 9, flight transition onsets (`berry_horvath_fig9_flight.csv`)

- **Source**: S. A. Berry and T. J. Horvath, "Discrete Roughness Transition
  for Hypersonic Flight Vehicles", AIAA-2007-0307, NASA Langley Research
  Center. NTRS 20070005149, https://ntrs.nasa.gov/citations/20070005149,
  PDF downloaded 2026-12-11, SHA-256
  `42293f7b873746b471b8edb1a0b2085a8e36fe868f843cd02e27c3625638ba0d`.
  Printed page numbers equal PDF page numbers.
- **Figure**: Fig. 9, p. 9, "Transition Onset Results Used To Form BLT
  Protuberance Correlation": Reθ/Me against k/δ, log-log, with the
  "M6-Incipient" (red squares) and "Flight-Incipient" (purple circles) onsets,
  and the lines C = 33 ("Original Baseline"), C = 27 ("2-Sigma Baseline") and
  C = 50 ("Experimental Spread"). The figure's table lists the 7 flight
  calibration cases (STS-28, 55, 73, 81, 94, 99, 103 with time and Mach); it
  does not say which marker is which flight, so the flights are not named
  per row.
- **Raster**: the figure is an embedded image, extracted unchanged with
  `pdfimages -f 9 -l 9 -png` (poppler 24.02.0): 884 × 600 px RGB, SHA-256
  `4f838f01cee6616e9d7bb5059d0be2369c9612d6ab7bae2c59641da122fbfea8`.
  The raster is not committed (AIAA copyright on the figure).
- **Axis calibration** (raw pixel coordinates, x right, y down): plot-frame
  edges x = 116.6 px ↔ k/δ = 0.1 and x = 832.8 px ↔ 10; y = 51.0 px ↔
  Reθ/Me = 1000 and y = 513.3 px ↔ 10, both logarithmic. Check against the
  interior grid lines: the k/δ = 1 line is at 475.3 px (calibration gives
  474.7, 0.6 px off); the Reθ/Me = 100 line is at 282.5 px (calibration
  282.15, 0.35 px off).
- **Markers**: purple pixels (b > 180, 90 < r < 190, g < 140, b − g > 80)
  labelled by 8-connected flood fill (`fig9_markers.py`); the centroid of each
  marker-sized region is the marker centre. Six regions have about 70 px (one
  marker each); one has 129 px (two overlapping markers), split by the best
  two-disc fit (`fig9_two_disc.py`: radius 4.8 px, 3 px mismatch), giving the
  two "two-disc fit" rows. The legend marker (584, 100) and a legend line are
  left out. Run as `python3 -I fig9_markers.py fig9raw-000.png`.
- **Conversion**: k/δ = 10^(−1 + 2 (x − 116.6) / 716.2),
  Reθ/Me = 10^(3 − 2 (y − 51.0) / 462.3). The C108 test recomputes both
  columns from the pixels and requires the file to agree.
- **Uncertainty budget**: 2 px on each axis per marker (calibration residual
  ≤ 0.6 px; centroid of a 9 px disc well under 1 px; the two overlapping
  markers about 2 px). On the log axes 1 px is 0.00279 decade in k/δ and
  0.00433 decade in Reθ/Me, so 2 px on both changes C = (Reθ/Me)(k/δ) by a
  factor 10^0.01424 = 1.033 at most.
- **What the paper says about these points**: C = 27 was chosen to capture
  "with over 95 % confidence all the transition onset data from the 20-In
  Mach 6 Tunnel and 7 historical flight cases" (p. 15); "an actual best fit
  to the flight data provides a curve coefficient of approximately 33, a 20 %
  shift" (p. 15); the ±20 % repeatability spread is the paper's (p. 8).
