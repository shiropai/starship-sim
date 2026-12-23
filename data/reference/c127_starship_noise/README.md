# Starship far-field noise against SP-8072 (C127, Duet D-109)

Pre-registration. This file, `measurements.yaml` and `inputs.yaml` were
committed before any SP-8072 level was computed for these stations; the
test and the report come in later commits. Nothing below is changed after
the results are known.

## What is checked

The SP-8072 method-1 module of D-49 (`core/src/acoustics/eldred.rs`,
NASA SP-8072, Eldred 1971) predicts the maximum overall sound pressure level
at the ground stations of Gee et al. (2025) (`measurements.yaml`). SP-8072
was published in 1971 and did not see these data.

## Stations and criteria (fixed)

| id | horizontal range | flight | measured OASPL_max |
|---|---|---|---|
| r1km_flight6 | 1 km | 6 | 145.7 dB |
| r5km_flight6 | 5 km | 6 | 131.5 dB |
| r10km_flight5 | 10 km | 5 | 125.2 dB |

- **Tolerance:** a station passes when |predicted − measured| ≤ 4 dB, the
  accuracy SP-8072 states for standard configurations (§2.3.1, printed p. 22;
  as cited in eldred.rs). No other tolerance is used.
- **Efficiency, primary and secondary:** primary is the printed eq. (1),
  W_OA = 0.005 n F U_e, which is 1.0 % of the mechanical power ½ n F U_e
  (D-49 review 2). Secondary is SP-8072's most probable value 0.5 %
  (§2.1.1, printed pp. 6–7), 10 log 0.5 = −3.01 dB on every band. Pass or
  fail is decided by the primary; both are reported in full.
- **Spectrum:** at 10.5 km, the one-third-octave band with the highest
  predicted level, at the altitude of the predicted OASPL_max, must have its
  centre between 4 and 16 Hz (bands 3.98 Hz to 15.85 Hz).
- **Outcome:** the result is reported as it comes out. If a station or the
  spectrum misses, the report says so; no input, tolerance or band set is
  changed afterwards, and nothing is fitted.

## How the prediction is made (fixed)

- **Vehicle:** 33 Raptor 2 (Flights 5 and 6 flew Raptor 2, p. 1), values in
  `inputs.yaml`: thrust per engine 2.256 MN (data/vehicle.yaml
  raptor.raptor2.thrust_sl, SpaceX 230 tf; 33 × 2.256 = 74.4 MN, Gee's
  "~74 MN"), exit diameter 1.3011 m of the 2019 Raptor booster engine
  (raptor.family.exit_diameter_2019, FAA) 【類比】 (Raptor 2's own value is not
  public), fully expanded exit velocity 3.2 km/s (the U Gee et al. assume,
  p. 5) 【推導】.
- **Geometry:** the vehicle rises vertically above the pad with the exhaust
  pointing down; the observer is on the ground at the horizontal range. For
  nozzle-exit height h, eldred.rs `spectrum_at` gets axial = h and
  radial = range. Each band radiates from its own point on the axis
  (fig. 14).
- **Maximum:** OASPL_max is the largest eq. (6) level over h, scanned in 1 m
  steps from the lowest h at which every band's source is above the ground
  (the plume is free, as method 1 assumes) up to the highest h at which every
  band's angle from the flow axis is still inside fig. 10's printed 20°–180°.
  Thrust is held constant over the scan 【推導】.
- **Ground:** +6 dB on every band for the microphones above a ground plate
  (pressure doubling; the paper's "+6 dB re free field", p. 4) 【推導】.
  SP-8072 method 1 is a free-field method.
- **Bands:** one-third octaves with centres 10^(k/10) Hz, k = 0 … 33
  (1 Hz to 1995 Hz), all inside fig. 5's Strouhal range for these inputs.
- **Not modelled (as in eldred.rs):** atmospheric absorption, wind and
  temperature gradients, the flame deflector and pad structures, the
  vehicle's horizontal motion.

## Counterexample (fixed)

A wrong distance decay must fail: the predicted 1 km level carried to 5 and
10 km with a 1/r (−10 log r) law instead of the model must miss the measured
levels by more than 4 dB at 10 km.

## Known limitation, stated before computing

The averaging time of the paper's OASPL_max is not stated; SP-8072 gives a
mean-square level. The 1-s running OASPL at 10.5 km peaks at about 121 dB
(Fig. 3), lower than OASPL_max at 10 km (125.2 dB). The criteria use
OASPL_max as printed.

## Corrections after the results (2026-12-22, D-109 review 1)

The pre-registered sections above are left as they were written. These
corrections came after the results and do not change the stations, the
tolerance, the efficiencies or the verdict.

- **Averaging time.** The section "Known limitation" said the averaging time of
  OASPL_max is not stated. That was wrong: page 2 defines OASPL_max as the
  maximum of the 1-s running OASPL ("the maximum 1-s OASPL, OASPLmax"). The
  page 5 values carry no separate averaging time. The paper has an unexplained
  difference: Flight 5 is 125.2 dB at 10 km (p. 5) but about 121 dB at 10.5 km
  (p. 2). Distance explains 0.4 dB of it, which leaves about 3.8 dB, as large
  as the 4 dB tolerance.
- **10.5 km, report only.** Station 13 at 10.5 km (p. 2: about 121 dB for
  Flights 5 and 6, about 123 dB for Flight 9) is compared in the report as
  `report_only_10_5_km`. It is not part of the decision.
- **Elevation of the maximum.** Gee et al. (p. 5) put the peak emission at a
  vehicle elevation of 20°; this model's maximum falls at 36°–42° (the vehicle
  rises vertically and the altitude is scanned). Listed as a limitation; levels
  at 20° were not used to change the verdict.
