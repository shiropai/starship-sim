# Starbase atmosphere and wind data (C98, Duet D-09)

Status (2026-12-12): **part 1 done (NOAA IGRA v2.2 radiosondes), with the
NCEI cross-check flagged 未解釋的系統差 (below); the other three data sets are
not in yet.** No program module reads these files yet
(D-09 adds data, tools and tests only).

| Data set (as named in D-09) | Needed for | State |
| --- | --- | --- |
| NOAA IGRA v2, station USM00072250 (Brownsville) | radiosonde wind speed and direction, temperature and density by height | **in**: `igra_usm00072250_stats.json`, from `tools/c98_igra.py` |
| MERRA-2 or ERA5 grid point at the launch site | reanalysis winds and temperature | 【找不到】 ERA5 was chosen (Duet.md D-09, 12/11); the download needs the project owner's CDS key and runs on the production side. A `tools/c98_era5.*` script is not written yet: the CDS dataset and API pages (cds.climate.copernicus.eu) refuse connections from the Duet environment (2026-12-12), so the request fields cannot be checked against the official page from here |
| HWM14 | upper-atmosphere horizontal winds | 【找不到】 the official code is the supplement of Drob et al. (2015), Earth and Space Science, doi:10.1002/2014EA000089; agupubs.onlinelibrary.wiley.com refuses connections from the Duet environment (2026-12-11). PyPI (read 2026-12-12, https://pypi.org/pypi/pyhwm2014/json): `pyhwm2014` 1.1 (uploaded 2017-05-01) by Ronald Ilma, classifier "MIT License", project page github.com/rilma/pyHWM14; Ilma is not an author of Drob et al. (2015), so this is a third-party wrapper, not an official or author release, and is not used. No package named `hwm14` exists on PyPI |
| MIL-HDBK-1797 turbulence spectrum parameters | gust and turbulence spectra | 【找不到】 the official copy is on DLA ASSIST (quicksearch.dla.mil), which refuses connections from the Duet environment (2026-12-11) |

## NOAA IGRA v2.2, USM00072250

- **Data set**: Integrated Global Radiosonde Archive (IGRA) version 2.2,
  period-of-record sounding file of station USM00072250, BROWNSVILLE/INT., TX
  (25.9167 N, 97.4192 W, 7.1 m; NCEI station list `igra2-station-list.txt`,
  read 2026-12-11).
- **Cite as** (NCEI landing page gov.noaa.ncdc:C00975, "Use Constraints"):
  Durre, Imke; Yin, Xungang; Vose, Russell S.; Applequist, Scott; Arnfield,
  Jeff; Korzeniewski, Bryant; Hundermark, Bruce. (2016) Integrated Global
  Radiosonde Archive (IGRA), Version 2. [station USM00072250]. NOAA National
  Centers for Environmental Information. DOI:10.7289/V5X63K0Q [accessed
  2026-12-11].
- **Licence / use**: the landing page states only the citation above and
  NOAA/NCEI's use and distribution liability disclaimers (no warranty). A
  formal licence statement is 【找不到】 on that page; NOAA data are works of
  the U.S. Government 【推導】 (17 U.S.C. §105), not a statement by NCEI.
- **Download**: https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/access/data-por/USM00072250-data.txt.zip
  downloaded 2026-12-11 (listing date 2026-11-17 22:47), 102 854 556 bytes,
  SHA-256 `df40846968bd54953c833e8ee9ecd0e5f72b19fb63978153589665a6aa36cf2c`.
  NCEI appends new soundings to this file every day, so the tool also pins
  the SHA-256 of the soundings inside the window (see the tool's header).
  The raw file is not committed.
- **Format**: `igra2-data-format.txt` (IGRA v2.2, last updated 19 January
  2023), https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/doc/igra2-data-format.txt
- **Window**: nominal dates 2006-01-01 to 2025-12-31 (14 774 soundings;
  7 228 at 00 UTC, 7 226 at 12 UTC, the rest special launches, pooled).
- **Reduced statistics** (`igra_usm00072250_stats.json`): for the surface and
  each standard pressure level, all months and each month: geopotential
  height, temperature, dry-air density 【推導】 (p / (R T), water vapour
  neglected), wind speed (mean, sd, 5/25/50/75/95/99th percentiles, maximum),
  wind components u and v, and wind-direction frequency in 16 sectors.
- **Cross-check files**: `igra_monthly_ncei_usm00072250.txt` holds NCEI's own
  monthly means for this station and window, unchanged, from the eight
  monthly-por zips (ghgt, temp, uwnd, vwnd at 00 and 12 UTC; SHA-256 of each
  in `tools/c98_igra.py`); `data/reports/c98_igra_monthly.json` holds the
  same means recomputed from the soundings by the tool.

### NCEI cross-check result: 未解釋的系統差 (unexplained systematic difference)

The recomputed monthly means have the same observation counts as NCEI's for
99.98 % of the station-month-level means, but the values differ: 30-54 % of
them agree within 1 NCEI unit (threshold 95 %) and the median absolute
difference is 0.9-1.9 units (threshold 0.5). The difference is systematic:
recomputed geopotential heights are lower by a median 1.5-1.65 m at 300-200
hPa, surface and 1000 hPa temperatures by about 0.23-0.27 °C, and 1000 hPa v
by about 0.28 m/s. The IGRA derived product (derived-por, SHA-256 pinned in
`tools/c98_ncei_compare.py`, not committed) and every QC-flag restriction
agree worse. Following supervisor review D-09-review-1 (option b), the C98
test requires the coverage condition and reports the other two, unchanged;
`data/reports/c98_ncei_comparison.json` (from `tools/c98_ncei_compare.py`)
holds the four rows, the signed difference by level, the largest
differences and the investigation log. C98 carries this flag when ticked.

Recompute: `python3 -I tools/c98_igra.py --download DIR` (or `--zip PATH`),
add `--monthly DIR_WITH_THE_8_ZIPS` for the cross-check files. Without
`--write` the tool compares with the committed files and exits 1 on any
difference (relative 1e-9).

`python3 -I tools/c98_ncei_compare.py` rechecks (`--write` rewrites)
`data/reports/c98_ncei_comparison.json` from the two committed cross-check
files.

Nothing here was taken from memory or from a secondary copy.
