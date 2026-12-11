# Starbase atmosphere and wind data (C98, Duet D-09)

Status (2026-12-11): **part 1 done (NOAA IGRA v2.2 radiosondes); the other
three data sets are not in yet.** No program module reads these files yet
(D-09 adds data, tools and tests only).

| Data set (as named in D-09) | Needed for | State |
| --- | --- | --- |
| NOAA IGRA v2, station USM00072250 (Brownsville) | radiosonde wind speed and direction, temperature and density by height | **in**: `igra_usm00072250_stats.json`, from `tools/c98_igra.py` |
| MERRA-2 or ERA5 grid point at the launch site | reanalysis winds and temperature | 【找不到】 both archives need a registered user account (NASA Earthdata, ECMWF CDS) to download; the account is the project owner's to open |
| HWM14 | upper-atmosphere horizontal winds | 【找不到】 the official code is the supplement of Drob et al. (2015), Earth and Space Science, doi:10.1002/2014EA000089; agupubs.onlinelibrary.wiley.com refuses connections from the Duet environment (2026-12-11) |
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

Recompute: `python3 -I tools/c98_igra.py --download DIR` (or `--zip PATH`),
add `--monthly DIR_WITH_THE_8_ZIPS` for the cross-check files. Without
`--write` the tool compares with the committed files and exits 1 on any
difference (relative 1e-9).

Nothing here was taken from memory or from a secondary copy.
