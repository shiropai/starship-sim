# ERA5 launch-site extract (C98, C105; for Duet D-85 and D-86)

Reduced extract of ERA5 at the 0.25° grid point nearest Starbase Pad 1 (26.00 N, −97.25; Pad 1 is
25.996097 N, −97.154706 per `data/vehicle.yaml` `launch_site`, so the point is 9.5 km west). The raw
monthly NetCDF files (2021–2025, 00/06/12/18 UTC, box N 26.25 / S 25.75 / W −97.5 / E −96.75,
about 53 MB) stay on the production Mac and are not in git. Their SHA-256 values are listed in
`manifest.yaml`.

- Product: ERA5 hourly data on pressure levels and single levels, Copernicus Climate Change Service
  (C3S) / ECMWF. Hersbach et al. (2020), doi:10.1002/qj.3803.
- Copy read: Google Research ARCO-ERA5,
  `gs://gcp-public-data-arco-era5/ar/full_37-1h-0p25deg-chunk-1.zarr-v3` (anonymous access, no CDS key).
  For January 2021 it matched the CDS download of the same box to within the CDS file packing (see
  `manifest.yaml`, `check_against_cds`).
- Licence: Copernicus licence, free use with attribution. "Contains modified Copernicus Climate Change
  Service information."
- Regenerate: `python -I tools/era5_extract.py <raw dir>` (needs xarray, zarr, gcsfs, netCDF4, pyyaml).

| File | Content |
|---|---|
| `climatology_monthly_levels.csv` | Per calendar month and pressure level (37 levels, 1000–1 hPa): sample count, geopotential height mean and std (zh = Φ / 9.80665), and the mean, std, 5th, 50th and 95th percentiles of T (K), u and v (m/s), and, in the last five columns, specific humidity q (kg/kg) |
| `climatology_monthly_surface.csv` | The same statistics per month for 2 m temperature, surface pressure, and 10 m u and v |
| `flight_day_profiles.csv` | For each flight in `data/reference/flights` with an actual liftoff clock time: the two hourly analyses that bracket liftoff, all 37 levels (zh, T, u, v, and specific humidity q in kg/kg, last column). Flight 15 is skipped because its file has no liftoff time. The 2026 profiles may be preliminary ERA5T |
| `flight_day_surface.csv` | For the same flights and hours: model surface height zsfc (geopotential_at_surface / 9.80665), 2 m temperature, surface pressure, 10 m u and v. `core/src/env/wind.rs` uses the 10 m wind as the lowest point of the flight-day profile |
| `flight_day_model_levels.csv` | For the same flights and hours: the top 18 ERA5 **model levels**, about 41 to 77 km (pressure, zh, T, u, v), from `gs://gcp-public-data-arco-era5/ar/model-level-1h-0p25deg.zarr-v1`, read by `tools/c98_era5_model_levels.py` (ruling 151). Hashes and layer pressures: `data/reports/c98_era5_model_levels_flights.json`. How accurate the wind is above 50 km has not been checked against measurements 【尚未查到】. Not connected to the wind model yet |
| `climatology_monthly_model_levels.csv` | The same 18 model levels for every calendar month of 2021-2025 (four hours a day, 7,304 hours): count, height mean and std, and the mean, std, 5th, 50th and 95th percentiles of T, u and v, by `tools/c98_era5_model_statistics.py`. Extracted on GitHub Actions, run 53167726236; the hourly values are not in git, their hashes and the comparison of every hour with the pressure level 1 hPa are in `data/reports/c98_era5_model_levels.json`. The accuracy above 50 km is unchecked here too. Not connected to the wind model yet |
| `manifest.yaml` | Product, version, extraction parameters, flights used and skipped, SHA-256 of the raw inputs and of the four CSV files from pressure levels |

Notes: the grid point is a 0.25° (about 28 km) cell value, not a point measurement. Statistics are over
5 years (620 samples in 31-day months, 4 per day), so the tails (5th and 95th percentiles) carry
sampling error. Users should state this when they use them as dispersion bounds.
