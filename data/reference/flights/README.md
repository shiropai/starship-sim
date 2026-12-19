# Flight event timelines, Flights 7–15 (C119 data, Duet D-43)

One file per flight: `flight_07.yaml` … `flight_15.yaml`. Checked by
`tests/lint/flight_timeline.test.ts`. `data/vehicle.yaml` is not changed;
integration is the production side's work.

## What each file holds

- `configuration`: `block2` (second-generation Ship, Flights 7–11) or `v3`
  (Flights 12–15), with `configuration_evidence`: a quote from the official
  page, or a derivation marked 【推導】 where the page itself does not name the
  version (the Flight 11 page says it was the final second-generation flight;
  the Flight 12 page says it was the first V3 flight).
- `sources`: every page used, with publisher, URL, title, page date, read date
  and how it was read. The SpaceX pages are rendered by script, so they were
  read in a cloud browser; a plain HTTP fetch returns no text.
- `planned`: SpaceX's pre-flight timeline table, headed "All Times
  Approximate", transcribed row by row. `label` is the row text as printed,
  `t_plus` the time as printed and `t_plus_s` the same time in seconds.
  Flights 7, 8 and 9 have no published table (`status: not_published`, with a
  dated `search_log`).
- `actual`: only what the official recap states, each entry with a verbatim
  `quote`, its `source` and a paragraph `locator`. A time is given only where
  the text states one (`quoted_time` is the phrase in the quote, `t_plus_s` the
  same time in seconds, `approximate: true` because the text says
  "approximately" or rounds). Otherwise `t_plus_s: null` with
  `time_note` 【找不到】. Engine counts (`engines.lit` / `engines.planned`) and
  payload counts appear only where the quote states them.
- `deviations`: planned rows that the recap says did not happen as planned
  (for example the Flight 15 booster catch: the booster diverted offshore).

Planned and actual are never mixed: a planned row is never copied into
`actual`, and nothing from a recap is written into `planned`.

The FAA General Statements page was read for every flight (see each file's
`actual.search_log`); it gives mishap findings and hazard areas but no event
times, so no time here comes from the FAA.

## Event names

Planned rows: `liftoff, max_q, meco, hot_staging, boostback_start,
boostback_end, hot_stage_jettison, booster_landing_burn_start,
booster_landing_burn_end, booster_catch, seco, payload_deploy_start,
payload_deploy_end, raptor_relight, orbit_insertion_start,
orbit_insertion_end, return_check, deorbit_burn_start, deorbit_burn_end,
entry, transonic, subsonic, ship_landing_burn_start, ship_flip,
ship_burn_3_to_2, ship_burn_2_to_1, ship_splashdown, ship_catch`.

Actual entries describe whole events as the recap does: `liftoff,
booster_engine_out, meco, hot_staging, boostback, booster_landing_burn,
booster_catch, booster_splashdown, booster_loss_of_signal, booster_fts,
ship_engine_out, seco, payload_deploy, raptor_relight, orbit_insertion,
deorbit_burn, ship_splashdown, ship_catch, ship_loss_of_signal`.
