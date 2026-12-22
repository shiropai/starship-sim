# C108 part 2 (D-28): capture record for NASA TM-102652 Tables 1–10

## Source

- K. Sutton and L. C. Hartung, "Equilibrium Radiative Heating Tables for Earth Entry", NASA TM-102652, NASA Langley Research Center, May 1990.
- NTRS 19900014359, https://ntrs.nasa.gov/citations/19900014359 (PDF fetched 2026-12-12 from the NTRS API download link).
- PDF: 27 pages, 836 512 bytes, SHA-256 `ccd49d4befc2fc7312bb60c183293bdd5b9a4d82f42777fc63fbf2a5488ea38c`. It is a scan with an OCR text layer.
- Units, as printed in the table headers: V km/s, Rn m, Qr MW/m², δ (shock standoff distance) cm.
- Report text used by the module:
  - p. 1: the RIFSP code is a radiation-coupled inviscid equilibrium stagnation-point solution.
  - p. 2: interpolate with free-stream density, not altitude.
  - p. 3: the grid is 20 points (11 in older work). Going beyond 20 changes Qr by 1–2 %, and by under 5 % at lower velocities and radii. Equilibrium only; boundary-layer absorption neglected.

## Tables

| Table | PDF page | Altitude (km) | ρ (kg/m³), as printed | V (km/s) | Rows |
| --- | --- | --- | --- | --- | --- |
| 1 | 6 | 30 | 1.8410E-2 | 8.0, 8.5, 9.0, 9.5, 10, 11, 12 | 56 |
| 2 | 7 | 36 | 7.2579E-3 | 8.0 … 12, 14 | 64 |
| 3 | 8 | 42 | 2.9948E-3 | 8.0 … 12, 14 | 64 |
| 4 | 9 | 48 | 1.3167E-3 | 9, 9.5, 10, 11, 12, 14, 16 | 56 |
| 5–10 | 10–15 | 54, 60, 66, 72, 78, 84 | 6.3137E-4, 3.0592E-4, 1.4713E-4, 6.6593E-5, 2.5239E-5, 9.6940E-6 | 9, 9.5, 10, 11, 12, 14, 16, 18 | 64 each |

Every table has the same 8 nose radii: 0.05, 0.10, 0.23, 0.50, 1.00, 2.30, 5.00, 10.00 m. That gives 624 rows in total. The densities were read from the page images, not from the OCR layer.

## Method (Duet)

1. Pages 6–11: the OCR text layer was parsed into rows, then every cell was compared with the page image at 80–100 dpi. Cells that differed were corrected (list below).
2. Pages 12–15: transcribed directly from the page images. The OCR layer was used only afterwards, as a diff.
3. All 10 pages were then read again cell by cell from 200 dpi crops (each page cut into four column blocks so the δ exponents are not clipped).
4. A script diffed the final transcription against the OCR layer. Every remaining difference was looked at; each is an OCR glyph error (`13` for `E`, `,` for `.`, `t`/`!` for `1`) or a line-merge artifact, and the 200 dpi image agrees with the transcription.
5. Strings are stored exactly as printed (`tm102652_tables.csv`, SHA-256 of the file at commit time `ef9ac0fb55f4bfe5559b8e6e915d681af6d7b7f43eb6d8236613352eef0622c6`). The module parses them with Rust `f64::from_str`.

The dispatch also asks for an independent transcription by Gemini (G-15) and a cell-by-cell comparison before the data are relied on. G-15 was not delivered when this file was written, so that comparison is still open.

## Cells where the OCR layer is wrong (pages 6–11)

| PDF page | V | Rn | Field | OCR layer | Printed (image) |
| --- | --- | --- | --- | --- | --- |
| 6 | 8.5 | 5.00 | δ | 2.560E+0t | 2.560E+01 |
| 7 | 8.5 | 0.10 | Qr | 7.658E_01 | 7.658E-01 |
| 7 | 11.0 | 0.10 | δ | (row lost) | 5.320E-01 |
| 7 | 11.0 | 0.50 | Qr | (row lost) | 1.188E+02 |
| 7 | 11.0 | 1.00 | δ | (row lost) | 5.030 |
| 8 | 8.0 | 10.00 | Rn | (row lost) | 10.00 |
| 8 | 8.5 | 0.10 | δ | 4.860E-0! | 4.860E-01 |
| 9 | 10.0 | 5.00 | δ | 2,425E+01 | 2.425E+01 |
| 9 | 14.0 | 2.30 | Qr | t.617E+02 | 1.617E+02 |
| 11 | 9.0 | 0.23 | δ | 1.006 | 1.046 |
| 11 | 12.0 | 2.30 | Qr | 1.13013+01 | 1.130E+01 |
| 11 | 12.0 | 10.00 | Qr | 1.70113+01 | 1.701E+01 |
| 11 | 14.0 | 0.50 | δ | 2.000 | 2.040 |
| 11 | 14.0 | 1.00 | δ | 3,960 | 3.960 |
| 11 | 14.0 | 2.30 | Qr | 2,969E+01 | 2.969E+01 |
| 11 | 16.0 | 10.00 | Qr | 7.83013+01 | 7.830E+01 |
| 11 | 18.0 | 0.05 | Qr | 2,92413+01 | 2.924E+01 |
| 11 | 18.0 | 0.10 | Qr | 4.35513+01 | 4.355E+01 |
| 11 | 18.0 | 5.00 | Qr | 1.005E+02 | 1.045E+02 |

Three of these (page 11: 1.046, 2.040, 1.045E+02) are silent: the OCR turned a 4 into a 0 and still produced a valid number. Page 6 also needed parse fixes (a V label read as `1.0` for 12.0, `.00` for 1.00, and a split last row).

## As printed, kept as is

- Short formats in Tables 9–10 (pages 14–15), for example `.5798`, `.2055`, `.404`, `.1915`, `0.5035`, `1.65e1`, `.1245`, `.201`, `15.55`, `28.4`. They are stored as printed.
- Table 1, V 12 km/s: Qr at Rn 10 m (1.171E+03) is below Qr at Rn 5 m (1.215E+03). This is the only place where Qr does not rise with Rn. It is as printed (checked at 200 dpi) and C108_radiation test 4 keeps it as a known exception.
- A smoothness screen on δ/Rn (threshold 2.5 %, chosen after looking at the data, used only to pick cells to re-read) flagged three δ cells. All three were re-read at 200 dpi and are as printed: Table 4 V 10 Rn 2.3 δ 1.207E+01; Table 6 V 16 Rn 2.3 δ 7.774; Table 10 V 12 Rn 5 δ 2.075E+01.

## Independent transcription check

Gemini G-15 (commit 3cd4a03, 2026-12-13) transcribed the same tables independently. The supervisor compared its appendix B with `tm102652_tables.csv` cell by cell on 2026-12-17 (D-28 review 2): 624 rows, 1,248 cells (Qr and δ), every string identical.
