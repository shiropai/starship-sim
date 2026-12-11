# Starbase atmosphere and wind data (C98, Duet D-09)

Status: **not started: sources not reachable from the Duet environment (2026-12-11)**.
No value in this folder is used by any code or test yet.

D-09 (Duet.md) asks for four data sets, each pinned by URL, version and
SHA-256 through a download tool, with only reduced statistics committed:

| Data set (as named in D-09) | Needed for | State on 2026-12-11 |
| --- | --- | --- |
| NOAA IGRA v2, station USM00072250 (Brownsville) | radiosonde wind speed and direction, temperature and density by height | 【找不到】 the NOAA NCEI host refuses connections from this environment |
| MERRA-2 or ERA5 grid point at the launch site | reanalysis winds and temperature | 【找不到】 not tried: both archives need a registered user account (NASA Earthdata, ECMWF CDS) to download |
| HWM14 | upper-atmosphere horizontal winds | 【找不到】 not tried, waits on the same answer |
| MIL-HDBK-1797 turbulence spectrum parameters | gust and turbulence spectra | 【找不到】 not tried, waits on the same answer |

Nothing here was taken from memory or from a secondary copy. The questions
are in the D-09 pull request.
