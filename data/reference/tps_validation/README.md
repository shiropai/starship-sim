# Shuttle TPS temperature validation data (C132, Duet D-47)

Measured Shuttle orbiter thermal protection system (TPS) temperatures in
flight, with the heating condition and the measurement location of each, for
checking the TPS thermal model. Validation data only: material properties
belong to D-25 and are not repeated here. All flight data are from STS-5
(the orbiter Columbia, OV-102), digitized from

Leslie Gong, William L. Ko, Robert D. Quinn, W. Lance Richards, "Comparison of
Flight-Measured and Calculated Temperatures on the Space Shuttle Orbiter",
NASA TM-88278, NASA Ames Research Center, Dryden Flight Research Facility,
Edwards, California, November 1987. NTRS 19880002647,
https://ntrs.nasa.gov/api/citations/19880002647/downloads/19880002647.pdf
(74 pages, SHA-256 `87f194bc…a4a9a50`, read 2026-12-14). Printed page $n$ is
PDF page $n+2$.

The PDF and the page images are not committed; each file names the NTRS
record, the PDF's SHA-256 and size, and the printed and PDF page of what it
holds.

| File | What | Report page (PDF) |
| --- | --- | --- |
| `sts5_trajectory_fig2.yaml` | Fig. 2, STS-5 reentry trajectory, flight data markers: altitude (17), relative velocity (15), angle of attack (10) against time from entry interface (400 000 ft) | 17 (19) |
| `sts5_ws328_v07t9705_fig17b.yaml` | Fig. 17(b), TPS lower surface temperature, WS328 bay 1, V07T9705 (45 markers) | 37 (39) |
| `sts5_ws328_v07t9704_fig17f.yaml` | Fig. 17(f), TPS lower surface temperature, WS328 bay 3, V07T9704 (23 markers) | 39 (41) |
| `sts5_fs877_v09t9201_fig20a.yaml` | Fig. 20(a), TPS surface temperature, FS877 lower glove, V09T9201 (29 markers) | 43 (45) |
| `sts5_ws134_v09t9205_fig22a.yaml` | Fig. 22(a), aluminium structure temperature under the TPS, WS134 lower glove, V09T9205 (15 markers) | 47 (49) |
| `arcjet_li900_search_log.yaml` | Search record for arc-jet temperature histories of LI-900 and other tiles: 【找不到】, no values | — |

Each temperature file carries `heating_condition`: what the report says about
the heating it computed for that location (THEOSKN on the measured
trajectory; laminar to 1160 s then turbulent on the wing lower surfaces;
transition at 1100 s, Fay–Riddell and Lees, +20 % at the FS877 lower glove;
surface emissivities), each statement with its page. The flight itself is the
trajectory in `sts5_trajectory_fig2.yaml`. The text does not say which of the
two methods it used for the WS134 lower glove; the file says so. The report's
calculated (SPAR) curves are not digitized.

## Regenerating

```
python -I tools/c132_digitize_gong1987.py <19880002647.pdf> > gong1987.json
python -I tools/c132_digitize_yaml.py gong1987.json data/reference/tps_validation
```

Needs `pdftoppm` (poppler) and numpy; about a minute. The scripts refuse a PDF
whose SHA-256 differs from the pinned one. `arcjet_li900_search_log.yaml` and
this README are written by hand. `tests/lint/tps_validation_data.held-back.test.ts`
checks the script checksums each file records.

## Method

As D-12, D-45 and D-46: each axis is fitted as a straight line, the
calibration points are the axes' crossing and the labelled ticks where they
leave their axis, and an affine map is fitted by least squares (largest
residual reported). Markers are found by template correlation, and each is
fitted twice: A (outline only) and B (outline minus half of the rings just
inside and outside); the value is B. The bound on each axis is
$u = r_\text{cal} + \max(2\,\text{px}, |A-B|)/s$, with $s$ pixels per unit.
It bounds the reading of the figure only, not the thermocouple or trajectory
error, which the report does not give.

Fig. 2 has three value axes side by side with ticks at the same heights. The
map is fitted on the angle-of-attack axis; altitude and velocity are
$k_0 + k_1\,\alpha_\text{equiv}$, a straight line fitted to their own tick
centres, and their bound is $|k_1|\,u_\alpha$ plus that line's largest
residual (about 450 ft and 69 ft/s).

A marker is excluded, with no value, when its outline overlaps a neighbour,
when the ring 3 to 6 px outside its outline is more than 25 % dark (it touches
another marker or a curve crossing), or (fig. 2 only) when its shape cannot be
told apart. Each file lists its excluded markers with the reason. Where the
markers pile up most are excluded, so a figure's highest kept marker can be
below the report's stated peak (17(f): 1356.5 F kept, 1400 F stated; 20(a):
1672.7 F kept, 1720 F stated). On fig. 22(a) the last marker (3031.8 s) sits
just past the 3000 s tick, where the time axis ends; its time is the map
extended by about 18 px.

### Chosen after looking at the figures (disclosed)

Fixed before any value was read: the overlap rule and the uncertainty rule.
Chosen after viewing overlays of the detections: the detection threshold
0.6; the fig. 2 shape reading (edge ratio, merged peaks, vertex test for
circles, ambiguous band of 0.05); the touch rule and its 25 % bound; the
widened legend mask of fig. 20(a) (its legend circle had been read as data);
leaving out the fig. 2 1600 s tick, hidden under a square. In the test: the
peak checks against the report's text, the 5 F printed-rounding allowance,
the rule that altitude and velocity do not rise, and the one-marker axis
allowance.

## Checked against the report

- Fig. 17(b): highest kept marker 1845.0 F at 703 s; the text gives a measured
  peak of 1840 F (p. 8).
- No kept marker in 17(b), 17(f) or 20(a) is above the stated peak beyond its
  uncertainty plus 5 F.
- Fig. 2: altitude falls from 373 497 ft at 54 s to 29 280 ft at
  1645 s, velocity from 19 803 ft/s at 742 s to 2 709 ft/s at 1446 s, angle of
  attack about 41 deg early in entry and 7.5 deg late. The report says the
  measured altitude and velocity were somewhat lower than nominal (p. 3).

## Not digitized

- Arc-jet temperature histories of LI-900 and other tiles: 【找不到】. The
  closest report, NASA TM-104766 (Milhoan, Pham, Sherborne, JSC, April 1993),
  publishes only surface pyrometer traces held at a controlled set point
  (2300 F, 100 psf stagnation, 900 s cycles), which are the test's boundary
  condition, not the tile's response; its bondline thermocouple readings are
  not published. See `arcjet_li900_search_log.yaml` for every candidate read.
- In-depth HRSI flight temperatures in Dotts, Smith and Tillian (NTRS
  19840002090, figs. 13-15): the scanned tick labels cannot be read.
- The report's calculated (SPAR) curves, and the other measurements of figs.
  11-22.
