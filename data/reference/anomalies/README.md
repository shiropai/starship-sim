# Starship anomaly catalog, Flights 1–15 (C117/C139 data, Duet D-44)

`catalog.yaml` lists the actual anomalies and failures of Starship Flights 1–15
(engine out, failed relight, early shutdown, leak, fire, energetic event, loss
of signal, loss of control, flight termination, breakup, catch abort, hard
splashdown, pad damage) as SpaceX and the FAA state them. It is meant as the
source that fault-injection scenarios (C117 propulsion, C139 other) cite. It is
checked by `tests/lint/anomaly_catalog.test.ts`. No `data/*.yaml` file is
changed; integration is the production side's work.

Nothing here infers a cause. Where no official text gives a root cause, the
record says `原因未公開`.

## Sources

All texts were read on 2026-12-13.

- SpaceX investigation reports on the Updates page (https://www.spacex.com/updates),
  one source per report section: Flight 1 (2023-09-08), Flight 2 (2024-02-26),
  Flight 3 (2024-05-24), Flight 7 (2025-02-24), Flight 8 (2025-05-22) and
  Flight 9 (2025-08-15). The page is rendered by script and was read in a cloud
  browser. Locators give the section title, its date and the paragraph number,
  counted from the first paragraph of the section.
- SpaceX flight pages (`https://www.spacex.com/launches/...`) for Flights 1, 3–6
  and 10–15, read the same way.
- FAA: the General Statements page (closure findings for Flights 7, 8, 9 and 12,
  with statement dates as locators) and the 2023-09-08 release closing the
  Flight 1 investigation. Only characters 0–100000 of the General Statements
  page were read; that part reaches back to March 2025, so FAA statements about
  Flights 2–6 were not covered (each such record says so).

The Updates page was searched for "root cause", "most likely" and "probable".
Reports were found only for Flights 2, 3, 7, 8 and 9 (plus the Flight 1 upgrades
report and the Ship 36 ground-test report).

Quotes are verbatim, except that curly apostrophes are written as ASCII `'` and
`...` marks text left out between two quoted parts.

## Record layout

Each flight has `configuration` (`block1` for Flights 1–6, `block2` for 7–11,
`v3` for 12–15) with `configuration_evidence`: a quote with its locator, or a
derivation marked 【推導】 where the page does not name the version.

A flight with no stated anomaly (Flights 4, 5 and 10) has `anomalies: []` and a
`none_stated` block: a note, the sources checked and a dated `search_log`.

Each anomaly has:

- `id`: `Fnn-kk`, numbered in flight order.
- `vehicle` (`booster`, `ship`, `integrated`, `ground`, or `unstated` where the
  text does not name the stage), `phase`, `types` and `subsystem`.
- `checkpoint`: fixed by the subsystem. `propulsion`, `propellant_feed` and
  `pressurization` map to C117; `avionics`, `gnc`, `rcs`, `structure`, `fts`
  and `thermal_protection` to C139; `ground_systems` and `launch_pad` to `none`.
- `time`: either `seconds` with the `quoted_time` phrase it comes from (the
  phrase is part of `quote`), its `reference` (`liftoff`, `engine_ignition`,
  `ship_ascent_burn_start`, or `after:<id>` for a time stated relative to an
  earlier anomaly), `approximate` and, for "more than" / "just over" /
  "just under", `bound: lower|upper`; or `seconds: null` with a note marked
  【找不到】 that says what the text gives instead.
- `quote`, `source`, `locator`, and optional `extra_quotes` from a second page.
- `official_cause`:
  - `status: published` when at least one `findings` entry with
    `level: root` quotes an official investigation finding (SpaceX report or
    FAA closure);
  - `status: 原因未公開` otherwise, with a `note` on what is public. A
    `level: proximate` finding may still be listed: an immediate trigger the
    text states (for example "automated health checks of critical hardware on
    the launch and catch tower triggered an abort") without a root cause.

The only numbers in the file are flight numbers and times converted from their
quoted phrase. Altitudes, speeds and engine counts stay in the quotes.

## Not included

- The Ship 36 test-stand anomaly (2025-06-18) is a ground test, not a flight.
- Planned events, such as the intentionally disabled engine on Flight 10 and
  the flight termination "in a demonstration of the safety hardware" on Flight
  14, are not anomalies. The Flight 15 booster flight termination is listed
  because its page does not say it was planned; the record says so.
