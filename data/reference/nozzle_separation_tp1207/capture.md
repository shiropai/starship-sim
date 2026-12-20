# C133 (D-91): capture record for NASA TP-1207 separation data

Source: E. L. Morrisette, T. J. Goldberg, *Turbulent-Flow Separation Criteria for
Overexpanded Supersonic Nozzles*, NASA TP-1207, NASA Langley Research Center,
August 1978, 42 PDF pages. NTRS 19780022611,
https://ntrs.nasa.gov/api/citations/19780022611/downloads/19780022611.pdf
(downloaded 2026-12-18, SHA-256
`1c640e790279031a817a39633c79c2df3813c2888f3d9fb15f5a97a3c228677e`; the PDF is
not committed). Distribution: public (NTRS record: "GOV_PUBLIC_USE_PERMITTED").

The PDF is a 1-bit 300 dpi scan (pdfimages: CCITT, 2544 x 3300 per page), so
the figures are read from page images, not from vector data.

## What was read

| Item | PDF page | Printed page | Use |
| --- | --- | --- | --- |
| Table I, symbol key (nozzle type, alpha, gamma, Reynolds number available, test medium) | 24 | 20 | which references are conical, contoured, 2-D; not used to sort points |
| Fig. 8(b), conical, alpha = 9 to 12 1/2 deg | 34 | 30 | digitized |
| Fig. 8(d), conical, alpha = 16 to 35 deg | 36 | 32 | digitized |
| Fig. 10, axisymmetric contoured | 38 | 34 | digitized |
| Eq. (10) and the text on Fig. 10 | 13 | 9 | transcribed |

Eq. (10), checked on the page image (printed p. 9):
p_s/p_a = 1.082 - 0.363 M_s + 0.0386 M_s^2, "a second-order curve fit to the
data (other than ref. 33) between M_s = 2.4 and M_s = 4.5". The same page: the
ref. 33 data (Roschke and Massier) "deviate rapidly upward above M_s = 3.4 and
are never in close agreement with the rest of the data".

Abstract (NTRS record): conical-nozzle separation correlates independently of
the divergence half-angle above about 9 deg; contoured nozzles follow a
different correlation curve. Figs. 8(a) (alpha 3 1/2 to 7 1/2 deg) and 8(c)
(alpha 15 deg, symbols too dense to separate) and Figs. 9 and 11 were not
digitized.

## Method

`tools/c133_digitize_tp1207.py` (docstring has the details) renders each page
with pdftoppm at 300 dpi, finds both frame lines with a search over small
slopes (the scan is skewed by up to 0.8 %), fits an affine map from the frame
lines and tick marks, and takes every closed symbol outline (an enclosed white
region of at least 80 px) as one point at the region's centroid. Solid symbols
(laminar data, TP-1207 caption) have no enclosed region and are not read.
Output: `tp1207_figs.yaml` (generated; the tool and PDF checksums are in it).

Result: 47 (Fig. 8(b)), 63 (Fig. 8(d)) and 129 (Fig. 10) points. Calibration
residuals at most 0.0034 in M_s and 0.0017 in p_s/p_a. Uncertainty per point
(half a symbol plus the residual): about 0.035 in M_s and 0.009 in p_s/p_a.

## Checks made while digitizing (not in the test, the page images are not committed)

- Overlay of every read point on the page images: each point sits inside a
  symbol; in the dense clusters along the curves some overlapping symbols are
  merged or not read.
- Calibration against a curve with a known formula: the plotted normal-shock
  curve (gamma = 1.4) was sampled at M_s = 1.45 to 1.95; the nearest black pixel
  of the curve differs from the formula by a median of 0.0 % (Fig. 8(b)),
  -0.6 % (Fig. 8(d)) and -0.3 % (Fig. 10), at most 1.8 % (line width).
- The Eq. (10) curve drawn in Fig. 10 passes within 0 to 5 px (at most 0.003 in
  p_s/p_a) of the printed coefficients at its ends (M_s 2.4 to 2.5 and 4.4 to
  4.55).

## Limits

- The symbol key is not read, so points are not sorted by reference; in Fig. 10
  the ref. 33 points (the upward branch above M_s = 3.4) are included.
- Counts in dense clusters are not exact (merged or split outlines).
- These two limits bias Fig. 10 toward the scattered points: the read points
  lie a median 4.95 % above Eq. (10) (test D1, threshold 3 %, fails).
