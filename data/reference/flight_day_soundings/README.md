# Flight-day profiles for the truth atmosphere (C105 / C98, Duet D-86)

`core/src/env/sounding.rs` builds the truth atmosphere of a flight from a
flight-day profile of pressure levels and fairs it into NRLMSISE-00 above.

| Flights | Profile | Flag |
|---|---|---|
| 7 – 11 | ERA5, `data/reference/era5/flight_day_profiles.csv`, the two hourly analyses around liftoff blended linearly in time【推導】 | `ERA5_FLAG` |
| 12 – 14 | same, may still be preliminary ERA5T (manifest `era5t_note`) | `ERA5T_FLAG` 【ERA5T 初步】 |
| 15 | IGRA radiosonde, one of the two of the launch day (`soundings.json`); no public liftoff clock time, so no ERA5 extract | `NO_LIFTOFF_FLAG` 【無升空時刻】 |

Above the profile top the truth atmosphere is NRLMSISE-00 with the day
inputs (F10.7, F10.7 81-day mean, Ap) of the flight in `data/entry.yaml`.
Flights 7, 8, 9, 12 and 14 have none there yet, so the tests use Flight 13's
and flag each case `OTHER_DAY_SPACE_WEATHER_FLAG` 【他日太空天氣輸入】; the
test `other_day_space_weather_is_flagged_and_listed` prints the list. The
flights' own values are a later dispatch (CelesTrak SW, D-97).

The ERA5-against-radiosonde RMS is reported only: ERA5 assimilates this
station's soundings, so it is a consistency check, not an independent one
(D-86 review 1 R1).

ERA5 attribution: "Contains modified Copernicus Climate Change Service
information" (data/reference/era5/manifest.yaml); it is part of each ERA5 flag.

## Files

- `soundings.json`: the IGRA soundings of Flights 7 – 15 from station
  USM00072250 (Brownsville), as extracted by `tools/c105_flight_soundings.py`
  from the NCEI period-of-record zip. The raw text is not in git; the tool pins
  the SHA-256 of each sounding's raw text, so a rerun shows whether NCEI
  changed it. For Flights 7 – 14 these soundings are the independent check of
  the ERA5 truth (tests/checkpoints/C105_true_atmosphere.rs); Flight 15 uses
  them as its profile.
- `fairing.yaml`: the width of the fairing band below the profile top and how
  far the profile may be continued below its lowest level, both【推導】with
  their reasons.

Recompute: `python3 -I tools/c105_flight_soundings.py --download DIR` fetches
the zip into DIR and compares (prints `ok: matches the committed file`);
`--zip PATH` uses a zip already downloaded; `--write` rewrites the file.
