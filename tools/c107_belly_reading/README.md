# Reading scripts of C107 part 2b

They turned the figures of five reports into `data/reference/c107/belly/readings.json` (one line per symbol). `tools/c107_belly_points.py` makes the increments from it.
The scripts expect the page images (400 dpi, `pdftoppm -r 400 -gray`) in their working folder and `tools/` on the path; the images are not kept here.

| set | report | PDF pages | scripts, in order |
|---|---|---|---|
| N1 | DMS-DR-1191, NTRS 19720012246 | C_N 293, 295, 299, 301-305; C_m 306, 308, 312, 314-318 | `n1.py`, `seeds1.py`, `read1.py` |
| N2 | DMS-DR-1208, NTRS 19720007225 | C_N 58-60, 88, 102, 128, 129, 164-167, 232, 246, 247, 271; C_m 61-63, 89, 103, 130, 131, 168-171, 233, 248, 249, 272 | `n2.py`, `t2.py`, `t3.py`, `n2fix.py`, `n2wide.py` |
| N3 | DMS-DR-1160, NTRS 19720026221 | C_N 55, 85, 95 | `n3.py`, `n3read.py`, `n3b.py`, `n3fix.py` |
| N4 | DMS-DR-1245, NTRS 19720015249 (300 dpi) | C_m 29-34; C_N 35-40 | `n4.py` |
| O | NASA TM X-3309, NTRS 19760007992 | C_N 19, 23, 31, 35, 59, 63, 71, 75 | `o1.py`, `o2.py`, `o3.py` |

`assemble.py` puts them together. `auto.py`, `plain.py`, `det.py` and `grid.py` find the frames and the symbols of N1 and N2.

- The axes are fitted to all grid lines. Every symbol was drawn back on the page and looked at; the ones moved by eye are listed in `n2fix.py`, `n3fix.py`, `o3.py` and `n4.py` (`EYE`, 36 of 732).
- Symbols that lie under others were not guessed: 63 of N1 (outline score below 0.6, kept in the file as not used), 1 pair of N2 (F2 at 45 deg, C_N at 41.8 and 49.9 deg), 6 of N3, 6 of O.
- N1 is not read at Mach 1.1 for the tail at -20 deg (not drawn there).
- O has no wing data above 28 deg at Mach 1.2, and none above 43 deg at Mach 0.9.

## Third fin report (`n5/`)
N5 = DMS-DR-1228, NTRS 19720019153, 300 dpi: C_N PDF pages 40-44 and 100-104, forebody C_m pages 60-64 and 120-124. `n5_first.py` finds the symbols with drawn outlines, `n5_read.py` with the mean picture of the clear ones, `n5_twin.py` looks for a symbol missing on one chart at the angle where the other chart has it, `n5_overlap.py` holds the 13 that were placed by eye first, `n5_check.py` compares, `n5_write.py` writes `readings_n5.json`. Two false circles (Mach 1.1 at 69.1 deg, Mach 1.05 at 69.4 deg) are left out.

## Bodies alone (`body/`)
Copies of the scripts that read V, V2, W, K, X and B1 into `data/reference/c107/belly/body/`. They expect 300 dpi page images in `k/` and `b/` of the working folder.

| set | report | PDF pages | scripts |
|---|---|---|---|
| V | NASA CR-141549, NTRS 19750021090 | 661-681 | typed from print; `v_check.py` |
| V2 | DMS-DR-2277, NTRS 19760020253 | 153-195, table I 19-27 | typed from print; `v2_check.py` |
| W | NASA CR-134435, NTRS 19750003950 | 226-229 | typed from print |
| K | NASA TM X-3128, NTRS 19750004825 | figs. 3a-7a, 10a-14a | `k_read.py`, `k_dup.py` |
| X | NASA TM X-311, NTRS 19650014315 | 18, 19, 31, 32, 33 | `xfit.py`, `xrun.py`, `xread.py` |
| B | DMS-DR-1228, NTRS 19720019153 | 40-48, 100-108 | `b_read.py`, `b_match.py` |
