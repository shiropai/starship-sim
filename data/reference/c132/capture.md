# C132 part 1 (Duet D-25): source capture for the TPS conduction module

Read and transcribed on 2026-12-13. The PDFs and page images are not
committed (size, and they are NASA's to host); the SHA-256 of each PDF is
given so the exact file can be fetched again from NTRS and checked.

## Material properties (used)

`rp1289_materials.yaml` holds the tables used by `tests/checkpoints/C132_tps.rs`.

- S. D. Williams and D. M. Curry, *Thermal Protection Materials:
  Thermophysical Property Data*, NASA RP-1289, JSC, December 1992.
  NTRS 19930009576, https://ntrs.nasa.gov/citations/19930009576,
  SHA-256 `bcee26c32401134db4bb4e520d5bf9cbf5d506a5f61822847d6c4ca273a3de04`.
  Reprints Rockwell SD73-SH-0226 Vol. 3E Book 1 (January 1981).
  - LI-900 k (through the thickness, 1e-4 to 1 atm, 210-3460 R): p. 15-3
    (PDF p. 183). c_p: p. 15-4 (PDF p. 184). Density 9 lbm/ft3.
  - RCG coating, emittance ε = 0.8436 − 2.4833333e-5 T[R], k and c_p:
    p. 18-1 (PDF p. 217).
  - Nomex felt (SIP analog), k(T, p) 1e-5 to 1 atm, 210-1260 R, c_p:
    p. 16-1 (PDF p. 209).
  - RTV-560 adhesive: p. 17-1 (PDF p. 213).
  - Type 321 stainless steel: p. 19-7 (PDF p. 227).
- NIST Cryogenics Technologies Group, 304 stainless steel curve fits
  (k 1-300 K, 2 % fit error; c_p 4-300 K, 5 % fit error),
  https://trc.nist.gov/cryogenics/materials/304Stainless/304Stainless_rev.htm,
  read 2026-12-13. Used for the cryogenic tank-wall case, where the 321
  table's c_p (from 256 K) does not reach.

How the transcription was checked: every number was read from page images
rendered with `pdftoppm` at 110-150 dpi and compared digit by digit with the
PDF's text layer. Where the two disagreed the image was taken.

Misprints found and how each was handled (also in the YAML notes):

1. LI-900 k, "0 atm" column, 2960 R: prints 0.1660 against 0.1160 in the
   1e-4 atm column, which it equals everywhere else; 0.1660 breaks the
   monotonic rise of every column. The 0 atm column is left out; below
   1e-4 atm the module holds the 1e-4 atm column.
2. Nomex felt k, last row "2460" R: above the felt's 1290 R limit and out of
   order after 1260 R; probably 1460 R, but that cannot be confirmed, so the
   row is left out and the table ends at 1260 R.
3. Type 321 page: the composition line reads "Aluminum alloy" (copied from the
   aluminium entries). Title, density 501.1 lbm/ft3 and k values are those of
   an austenitic stainless steel, so only that line is taken as a misprint.

Unit conversions (exact or to the digits shown): T[K] = T[R] × 5/9;
1 Btu_IT/(ft h R) = 1.730734666 W/(m K); 1 Btu_IT/(lbm R) = 4186.8 J/(kg K);
1 lbm/ft3 = 16.01846337 kg/m3; 1 atm = 101325 Pa.

Status for Starship: analog (同級材料). Starship's tile, felt and coating are
not public; the Shuttle materials are the nearest documented class. The
structure analog is a 300-series austenitic stainless steel, the family
SpaceX names for Starship; the exact Starship alloy is not public.

## Public test temperature histories (searched; two used after review 2)

The dispatch asks for at least one comparison with a public arc-jet or flight
temperature history. What was found:

| Document | What it has | Why not used (yet) |
|---|---|---|
| Ried et al., *Space Shuttle Orbiter Entry Heating and TPS Response: STS-1 Predictions and Flight Data*, NASA CP-2283 pp. 331-, NTRS 19820015618, SHA-256 `5b723841e36cdbf9a1ddc7340daffbe2adfd7ffeeb30cba0fda059e67516491d` | Fig. 13 (PDF p. 19): flight and predicted temperatures in the coating, inside the tile and at the bondline at BP 1801 and two other body points | Flight data start at about 1100 s (recorder malfunction, p. 9 text). In the scanned figure the dashed flight curves at 0.635 cm and 1.27 cm overlap the predictions between about 1250 and 1700 s and cannot be told apart without guessing. Clean flight markers exist only near 1100 s and a few later points. The tile thickness and the local static pressure at BP 1801 are not given in the paper. |
| Daryabeigi, Knutson & Cunnington, *Heat Transfer Measurement and Modeling in Rigid High-Temperature Reusable Surface Insulation Tiles*, NTRS 20110002877, SHA-256 `7efb4868...0b06` | Steady-state LI-900 effective conductivity measurements | Steady, not a temperature history. Could serve as an independent k check later. |
| Daryabeigi & Kurz, *Transient Radiant Thermal Testing of Reusable Thermal Protection Systems and Insulation Materials*, NASA TM-20250004276 (May 2025), SHA-256 `542ec699...7e35` | Transient radiant tests with measured temperature histories and model comparisons | The data presented are for a flexible alumina felt, not a Shuttle tile; using it needs that felt's properties, which RP-1289 does not give. |
| NASA TP-2005-213150, *Arc Jet Screening Tests of Phase 1 Orbiter Tile Repair Materials and Uncoated RSI High Temperature Emittance Measurements*, NTRS 20050185595, SHA-256 `71502fd7...0b54` | Arc-jet tests of repair materials | Bare tiles were not instrumented in depth. |
| Blosser, NASA TP-2012-217595, SHA-256 `6b1b54e4...7862` | Sizing analyses using the LI-900 tables | Analyses, not test data. |
| Williams & Curry, NASA TP-3276, NTRS 19930008736, SHA-256 `5bf6e51a...ddbb3` | Prediction of rigid silica insulation conductivity | A conductivity model, not a temperature history. |
| Tran, NASA TM-108798, NTRS 19940028611, SHA-256 `6da913cc...02bc12d1` | Arc-jet results for lightweight ceramic ablators | Ablators, not a non-ablating tile. |
| NTRS 19840030720, 19780052071 | (download links) | Returned 404 on 2026-12-13. |

The draft PR asked the supervisor which of these is acceptable. Review 2
(docs/duet-review/D-25-review-2.md, 2026-12-28) ruled: STS-1 BP 1801 as a
report-only comparison, 1100-1250 s only, plus a check of the LI-900
conductivity against Daryabeigi et al. 2011. Both are done:

- LI-900 conductivity: plan `li900_keff_plan.yaml` (committed before reading),
  data `li900_keff_daryabeigi2011.yaml` (from `digitize_daryabeigi2011_fig11.py`),
  test `tests/checkpoints/C132_li900_keff.rs`. RP-1289 over measured runs
  from 0.867 to 0.993; 8 of 19 points fall outside their own uncertainty.
  The table is not changed (review 2, 3.3); both are carried as the two ends
  of a range for C138.
- STS-1 BP 1801: data `sts1_fig13c_bp1801.yaml` (from `digitize_sts1_fig13c.py`,
  1100-1250 s), plan `sts1_fig13c_plan.yaml` (committed before any model run),
  test `tests/checkpoints/C132_sts1_bp1801.rs`, report only. At 0.1 atm the
  model at 0.635 cm is 2 K below the flight reading on average; at 0.0001 atm
  it is 21 K above; k x2 and x0.5 move it by about 10 K either way, which is
  about the reading uncertainty, so this cannot tell a factor of two in k
  (as review 2 found).

The STS-1 axis calibration recorded here earlier (frame lines, x 530.5 px ↔
0 s, 1268.5 px ↔ 2500 s; y 1308.5 px ↔ 200 K, 710.5 px ↔ 1400 K) is replaced
by the tick marks in the data file, which are not evenly spaced in the scan
(97.5 to 101.5 px per 200 K; up to 4.4 K from one straight line).

## A numerical finding recorded with the tests

In the first run of the Kirchhoff test the planned order check (error ratio
> 3 per halving of Δx) failed for the piecewise-linear LI-900 table (ratios
2.2 and 4.4; every error below 4e-5). The planned fallback on a smooth,
single-segment k(T) then showed errors of 1e-13 on every grid: for a linear
k(T) the steady discrete flux equals the Kirchhoff flux exactly. That was
confirmed outside the code by solving the same discrete equations directly
(fixed-point iteration in numpy) on 2, 3 and 10 cells. The test therefore
requires the linear-k case to be exact to 1e-9 and the table case to stay
below 1e-3 and fall with each halving; the remaining table error comes only
from cells that straddle a kink of the table. For the table, the ratio check
was dropped after its first run, because it does not hold where k has kinks;
the PR states this for the supervisor's review rather than hiding it.
