# C133 (D-103): capture record for the bell-nozzle separation data

Source: J. H. Ruf, D. M. McDaniels, A. M. Brown, *Details of Side Load Test
Data and Analysis for a Truncated Ideal Contour Nozzle and a Parabolic Contour
Nozzle*, NASA Marshall Space Flight Center, AIAA Joint Propulsion Conference,
Nashville TN, 26–28 July 2010 (NTRS report number M10-0862), 53 PDF pages.
NTRS 20100033270, https://ntrs.nasa.gov/citations/20100033270 (record:
GOV_PUBLIC_USE_PERMITTED). PDF
https://ntrs.nasa.gov/api/citations/20100033270/downloads/20100033270.pdf,
downloaded 2026-12-20, SHA-256
`cc1dfe5252b68b05632d4c4452cce918c86fbbc17aca4aac84b5571a11764f8c` (not
committed). Printed page numbers equal PDF page numbers in this file.

## Why this source

The dispatch asks for bell-nozzle separation data that is neither TP-1207
nor by the authors of the criteria already in `separation.rs` (Schmucker,
Summerfield; TP-1207 itself is Morrisette and Goldberg). This is a 2007 MSFC
test series on two subscale contoured (bell) nozzles, published in 2010. The
NTRS search used: "side load test data truncated ideal contour nozzle
parabolic contour nozzle", "nozzle side load testing and analysis Marshall",
"flow separation overexpanded bell nozzle wall pressure" (2026-12-20). The
2009 JPC paper on the same tests (NTRS 20100017649) has the side loads but not
the tables; it was not used.

## Test conditions (from the paper)

| Item | Value | Page |
| --- | --- | --- |
| Facility, gas | MSFC Nozzle Test Facility, cold flow, heated dry air | p. 4 |
| Nozzles | TIC and PAR contours, area ratio 30.5, throat diameter 38.1 mm | p. 7 |
| Pressure ports | two static rows at 0° and 180°, axial pitch 8.6 mm | p. 7 |
| Pc | about 150 psia (table column "Nozzle P_total") | pp. 43–47 |
| Regime | TIC: free shock separation (FSS). PAR: FSS for the first 8 (0°) and 7 (180°) NPRs, then restricted shock separation (RSS) | p. 19 |
| Psep definition | "the ratio of Pw/Pamb at which, for a given location, the flow will just remain attached" | p. 15 |

γ = 1.4 for dry air (NACA Report 1135) is 【推導】: the paper does not give the
gas temperature.

## What was read

| Table | PDF page | Content | Points |
| --- | --- | --- | --- |
| A1b | 43 | TIC 0°, Pw/Pamb, diffuser inlet 76 mm | 28 red cells |
| A2b | 45 | TIC 180°, Pw/Pamb, diffuser inlet 76 mm | 27 red cells |
| A3b | 46 | PAR 0°, Pw/Pamb, diffuser inlet 127 mm | first 8 rows (FSS) of 23 red cells |
| A4b | 47 | PAR 180°, Pw/Pamb, diffuser inlet 127 mm | first 7 rows (FSS) of 20 red cells |

The tables are images (no text layer). `tools/c133_digitize_bell_tables.py`
renders the four pages at 300 dpi, finds every red cell and crops it 3x; the
red-cell counts it prints (28, 27, 23, 20) are the `tool_red_cells` of each
table. Duet read every red value, the x/r* header of its column and the
P_total and P_amb of its row and of the row above by eye from the crops
(4-decimal printed values). An Excel comment box printed over Table A3b
(PDF p. 46) covers part of rows 18.77 to 30.18 (columns x/r* 1.04 to about 5.1); none of
the eight FSS red cells is under it.

Spot checks against the "a" tables (Pw/Pc), where the same cell is printed in
red: Psep / NPR must equal the Pw/Pc value. A1a (p. 42) row NPR 12.8, x/r* 2.40:
0.3812 / 12.788 = 0.02981, printed 2.981E-02; row 8.7, x/r* 1.4933:
0.4186 / 8.722 = 0.04799, printed 4.799E-02; row 38.8, x/r* 6.9333:
0.2768 / 38.75 = 0.007143, printed 7.142E-03. A3a (p. 46) row 11.1, x/r* 1.04:
0.3278 / 11.134 = 0.02944, printed 2.944E-02; row 13.1, x/r* 1.4933:
0.3377 / 13.116 = 0.02575, printed 2.575E-02.

## How the test uses it (C133_separation_bell.rs)

- M_s at a station: the isentropic Mach number (γ = 1.4) of Pw/Pc =
  Psep / NPR of the red row (NACA Report 1135 eq. (44)).
- The NPR set points are discrete: at the red row the station is attached,
  at the row above (lower NPR) it was separated. The separation ratio of that
  station therefore lies between p_lo = Psep · NPR_prev / NPR and Psep. That
  interval is the reading's uncertainty from the test procedure. The paper
  gives no pressure-transducer accuracy (【找不到】); the two azimuths, read
  by separate modules, differ by up to about 1 % of Pamb (p. 15).
- A first row (no row above) has no lower bound; its interval is the point.

## Not used

- PAR rows after the FSS rows (RSS and the RSS-to-FSS hysteresis, Tables A3b
  to A6b): eq. (10) is a free-separation fit.
- Tables A7 to A10 (PAR with the diffuser inlet 51 mm downstream): the paper
  shows the diffuser inlet changes Psep there (pp. 30–31).
- Figures 16, 24, 25 (the same Psep, plotted).
