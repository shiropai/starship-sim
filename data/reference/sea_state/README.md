# Sea state off Starbase (C126 data, Duet D-48)

**Use: appearance of the sea surface only** (SPEC C126 note (e)). Nothing here is a
physics input to the flight model.

| File | What it holds |
|---|---|
| `ndbc_42020_stats.json` | Multi-year significant wave height (WVHT), dominant period (DPD) and dominant-wave direction (MWD) at NOAA NDBC buoy 42020, each month and all months; exact histograms; per-year coverage; station choice |
| `sources.yaml` | Every source with URL, title, pages and read date; the JONSWAP spectrum form; parameters that have no number yet |
| `tools/c126_ndbc_sea_state.py` | Download (pinned URL, SHA-256 and size of every file) and reduction; standard library only |
| `tests/lint/sea_state.test.ts` | Checks, each with a broken copy that must fail |

Raw buoy files are not in git. To recompute:

```
python3 -I tools/c126_ndbc_sea_state.py --download /tmp/ndbc        # fetch the 54 pinned files, compare
python3 -I tools/c126_ndbc_sea_state.py --dir /tmp/ndbc --write     # overwrite the committed statistics
```

The tool stops (exit 2) if a downloaded file differs from its pin, for example after NDBC
reprocesses a year.

## Dataset

- Publisher: NOAA National Data Buoy Center (NDBC).
- Product: historical standard meteorological data ("stdmet"), one gzip file per station and year,
  `https://www.ndbc.noaa.gov/data/historical/stdmet/<id>h<year>.txt.gz`. These are the targets of
  the "Historical Data" links on the station pages.
- Version: NDBC gives these files no version number. The version used here is the one fixed by
  the SHA-256 of each file, downloaded **2026-12-14**. NDBC says that historical files "have gone
  through post-processing analysis and represent the data sent to the archive centers"
  (NDBC_MEASDES).
- Variables (NDBC_MEASDES):
  - WVHT is the significant wave height in m. NDBC computes WVHT = 4 sqrt(m0) from the spectrum
    (NDBC_WAVECALC).
  - DPD is the "period with the maximum wave energy", in s. DPD = 1/fp (NDBC_WAVECALC).
  - MWD is "the direction from which the waves at the dominant period (DPD) are coming", in degrees
    from true north, clockwise.
  - Missing values are runs of 9s (99.00 for WVHT and DPD, 999 for MWD).

### Terms of use

The NDBC pages link "Disclaimer" to the NOAA National Weather Service disclaimer
(NWS_DISCLAIMER, read 2026-12-14). It says the information "[is] in the public domain, unless
specifically noted otherwise, and may be used without charge for any lawful purpose" so long as
you do not:

- claim it as your own;
- imply endorsement by NOAA/NWS;
- modify it and present it as official government material.

The statistics here are our reduction of the data, not NOAA's. The NDBC data pages read here carry
no other restriction.

## Station choice

The rule was fixed on 2026-12-14, before any statistic was computed:

> The station is the NDBC station nearest to the Starbase pad that has at least 10 complete years
> in the NDBC historical stdmet archive.

- Pad position: 25.996097 N, 97.154706 W, from `data/vehicle.yaml` (FAA OE/AAA 2021-ASW-4185-OE).
- Distances: great circle on a 6371 km sphere 【推導】. This only ranks the stations.
- Candidates: NDBC `station_table.txt` (downloaded 2026-12-14, SHA-256 `5fd7d399…9cc9`). The
  stations within 250 km of the pad are:

| Distance | Station | Type | Wave history in the NDBC archive |
|---|---|---|---|
| 7.9-9.4 km | bzst2, pcgt2, ptit2 | water level (Brazos Santiago, South Padre Island CGS, Port Isabel) | none (no wave sensor) |
| 24.0 km | 42044 TGLO TABS Buoy J | Texas A&M TABS buoy | station page lists no historical stdmet files |
| 32.3-94.9 km | rlit2, pmnt2, rsjt2 | water level | none |
| 69.8 km | 42045 TGLO TABS Buoy K | TABS buoy | files 2004-2021, but **no valid WVHT, DPD or MWD in any of them** (checked by the tool; the files are pinned) |
| 95.5 km | kopm | oil platform | station page lists no historical stdmet files |
| **118.2 km** | **42020** | NDBC 3-m discus buoy, 60 NM SSE of Corpus Christi, 86 m water depth | files 1990-2025, **18 complete years** → **selected** |
| 128.1 km | 42006 | 6-m NOMAD | 1979-1980 only |
| 146.8-250.6 km | 37 more | water level, NERRS, shore towers, platforms, Spotters, 42048 TABS D | all farther than 42020 |

- 42020 is 118 km NNE of the pad, offshore of Padre Island, so it is not at the pad. Using it as
  the sea off Starbase is an approximation 【推導】. Waves near the shore at Starbase are limited by
  the depth there; that is not modelled.
- The buoy has been redeployed over the years. The stdmet files carry no position, and NDBC's
  per-deployment positions were not read.

## Method

1. **Hourly record.** Within each UTC clock hour, the first line in file order where WVHT, DPD and
   MWD are all valid. Files with several lines per hour (10-minute lines in 2018 and 2019, for
   example) carry wave values on one line per hour in the lines looked at (minute 40); the rule
   keeps one record per hour either way.
2. **Complete year.** A year is complete if hourly values exist for at least 75 % of the hours of
   the calendar year, counted for WVHT, DPD and MWD separately. The complete years are 1998, 2001,
   2002, 2003, 2006, 2008-2016, 2019, 2020, 2022 and 2023. That is 18 years and 149 068 hourly
   records. The coverage of every year is in the JSON. The years before 1998 have WVHT and DPD but
   no MWD, or almost none (1997: 14 %).
3. **Statistics.** These use the complete years only, each calendar month and all months together:
   - percentiles: type 7, h = (n - 1) p, as in `tools/c98_igra.py`;
   - standard deviation: sample;
   - direction: frequency in 16 sectors of 22.5 deg, plus a vector mean.
4. **Histograms.** Exact histograms are kept in the file's own resolution (WVHT in cm, DPD in
   0.01 s, MWD in degrees). This lets the test recompute every statistic without the raw files.

### Results (all months, 2026-12-14 download)

| | n | mean | p05 | p50 | p95 | p99 | max |
|---|---|---|---|---|---|---|---|
| WVHT [m] | 149 068 | 1.29 | 0.46 | 1.16 | 2.54 | 3.36 | 7.48 |
| DPD [s] | 149 068 | 6.35 | 4.00 | 6.25 | 8.33 | 10.00 | 25.00 |

Waves come mostly from the east to south-southeast. The most frequent sector is SE (24 %), and
the vector mean is 114 deg. The sea is calmest and most southerly in summer and roughest in
winter. The largest values (6-7.5 m) fall in June to September; their cause was not checked.

| month | Hs mean | Hs p50 | Hs p95 | DPD p50 | MWD vector mean | most frequent sector |
|---|---|---|---|---|---|---|
| 1 | 1.48 | 1.35 | 2.87 | 6.67 | 95 | E (16 %) |
| 2 | 1.50 | 1.34 | 2.89 | 6.67 | 97 | SE (18 %) |
| 3 | 1.42 | 1.29 | 2.73 | 6.67 | 107 | SE (23 %) |
| 4 | 1.43 | 1.34 | 2.48 | 6.67 | 111 | ESE (30 %) |
| 5 | 1.33 | 1.29 | 2.20 | 6.67 | 122 | SE (33 %) |
| 6 | 1.11 | 1.05 | 1.92 | 6.25 | 132 | SE (41 %) |
| 7 | 1.01 | 0.92 | 1.80 | 5.56 | 144 | SSE (38 %) |
| 8 | 0.83 | 0.78 | 1.49 | 5.26 | 135 | SE (32 %) |
| 9 | 1.09 | 0.92 | 2.33 | 5.88 | 105 | E (25 %) |
| 10 | 1.30 | 1.17 | 2.53 | 6.25 | 102 | E (24 %) |
| 11 | 1.52 | 1.42 | 2.87 | 6.67 | 98 | E (21 %) |
| 12 | 1.55 | 1.38 | 3.04 | 6.67 | 97 | SE (16 %) |

DPD takes only the reciprocals of NDBC's band centres (for example 6.67 s = 1/0.15 Hz). Its
percentiles are therefore steps, not a smooth distribution.

## Spectrum form

- The JONSWAP form comes from WMO-No. 702 (1998), p. 14, Eq. (1.32) and Fig. 1.17: E(f) = α g²
  (2π)⁻⁴ f⁻⁵ exp(−1.25 (f/fp)⁻⁴) γ(f).
- The guide calls γ "the peak enhancement factor", but **gives no number** for it, for its widths
  σ, or for the JONSWAP α.
- The primary source is Hasselmann et al. 1973. It is recorded as `primary_cited_not_yet_read`
  with no number 【找不到】. The TU Delft Repository lists the PDF, but both its links answer
  "File not found", also in a browser (search log in `sources.yaml`).
- The values often quoted for these parameters are deliberately **not** written here, because
  they were not read in a source.
- For appearance, the scale can instead come from the measured Hs through Hs = 4 sqrt(m0)
  (NDBC_WAVECALC).

## Checks (`tests/lint/sea_state.test.ts`)

1. **Provenance.**
   - The generator SHA-256 equals that of the committed tool.
   - Each file's URL, SHA-256 and size equal the tool's pin.
   - The tool pins exactly the listed files.
2. **Station choice.**
   - Distances are recomputed from `data/vehicle.yaml`.
   - 42020 is the nearest qualifying candidate.
   - Every nearer candidate with a history was checked, and 42045 has no wave value.
3. **Complete years.** The flag and the list follow the 75 % rule.
4. **Statistics.** Every statistic of every month and of all months is recomputed from the
   histograms (tolerance 1e-9 relative). The counts agree with the joint hours of the complete
   years.
5. **Physics, independent of the tool.**
   - Every DPD is 1/f of an NDBC band centre (WPM or (D)WA table, NDBC_WAVESPECTRA) within
     0.05 s. This holds for every DPD; a column mix-up (APD or MWD read as DPD) fails.
   - The largest Hs at each DPD is below the limiting steepness 1/7 (WMO-No. 702 p. 5). The
     wavelength comes from ω² = g k tanh(k h) at the buoy's 86 m depth (p. 4, Eq. 1.3a). The
     steepest record is 0.074.
6. **Sources.**
   - Every source has a URL, title, pages read and read date. An unread source has a search log
     instead.
   - The spectrum form cites a page.
   - No parameter carries a number from an unread source.

## Chosen after seeing data (disclosed)

- **Fill lines.** In the first run, 14 lines of the complete years had WVHT = DPD = APD = 0.00
  and MWD = 0 under winds of 6-10 m/s (for example 2006-12-30 00-02 UTC). DPD = 1/fp cannot be 0.
  So a line with DPD = 0 now has no valid wave values. This took 14 records out (149 082 →
  149 068) and changed no complete year.
- **Physics checks.** These were written after the statistics were computed, so I saw the
  steepest record (0.074) and the DPD set before fixing them.
  - The thresholds are the physical limit (1/7) and the rounding of the oldest files (0.05 s,
    e.g. 7.70 s for 1/0.13 Hz = 7.69 s), not tuned values.
  - One counterexample value was changed (5.60 s → 5.72 s) because 5.60 s lies within 0.05 s of
    1/0.18 Hz.
- **2000-2003 files.** Their header names a TIDE column that their lines do not carry. The parser
  allows exactly that case.

## Not done

- No wave spectra (NDBC "swden" files), no swell/wind-sea split, no directional spreading.
- No nearshore transformation to the Starbase beach.
- No JONSWAP parameter values (see above).
