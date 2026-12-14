# Slosh reference data (C110, Duet D-45)

Digitized and transcribed from NASA SP-106, *The Dynamic Behavior of Liquids in
Moving Containers, with Applications to Space Vehicle Technology*, H. N.
Abramson (ed.), NASA, 1966, NTRS 19670006555,
https://ntrs.nasa.gov/api/citations/19670006555/downloads/19670006555.pdf
(40 830 259 bytes, SHA-256 `ac8a780f…9bd88`, read 2026-12-14). The PDF and the
page images are not committed.

| File | What | Page |
| --- | --- | --- |
| `sp106_fig2_22.yaml` | Fig. 2.22: first-mode frequency parameter $\lambda_1=\omega_1\sqrt{a/g}$ against liquid depth $h/a$, cylindrical tank with a (hemi)spherical bottom, experiment (12 points) | book p. 47 (PDF 54) |
| `sp106_fig4_2.yaml` | Fig. 4.2: damping ratio $\gamma$ of an annular ring baffle against wave amplitude $\bar z/R$, experiment (20 of the markers) and the three Miles curves | book p. 109 (PDF 115) |
| `sp106_table4_1.yaml` | Table 4.1: the Fig. 4.2 data as printed (all 87 pairs, three ring depths) | book p. 108 (PDF 114) |
| `sp106_cylinder_theory.yaml` | Eq. (2.58c) and the printed roots $\epsilon_n$ of $J_1'(\epsilon)=0$: flat-bottomed cylinder, linear theory | book pp. 49, 56 |

The original experiments (Mikishev & Dorozhkin 1961, SP-106 ref. 2.43; O'Neill
1960, STL/TR-59-0000-09960, ref. 4.6) are cited, not read
(`primary_cited_not_yet_read`): the numbers here are SP-106's reproduction.

## Regenerating

```
python -I tools/c110_digitize_fig222.py <sp106.pdf> > fig222.json
python -I tools/c110_digitize_fig42.py  <sp106.pdf> > fig42.json
python -I tools/c110_digitize_yaml.py fig222.json fig42.json data/reference/slosh
```

Needs `pdftoppm` (poppler), numpy and pyyaml (`tools/requirements.txt`). The
scripts refuse a PDF whose SHA-256 differs from the pinned one. Each YAML file
records the SHA-256 of the four scripts; `tests/lint/slosh_reference.test.ts`
checks them against `tools/`.

## Method

As D-12 (`data/reference/aero_analogs/blm1994_fig11.yaml`): an affine map
from grid-line or tick intersections (least squares, largest residual
reported), two centre estimates per point (fit A, fit B; the value is fit B),
and per axis the bound
$u = r_\text{cal} + \max(2\,\text{px}, |A-B|)/s$ with $s$ the pixels per
unit. For triangles, $u_\gamma$ also carries a quarter of the marker size, the
distance between its centroid and the middle of its bounding box. The test
refits the map from the stored points and recomputes every value and
uncertainty from the stored pixels.

## What the comparisons found

- Fig. 2.22 stays below the deep flat-cylinder limit $\sqrt{\epsilon_1}=1.3568$
  and rises with depth (hard checks).
- Fig. 4.2 markers against Table 4.1: 19 of 20 within the tolerance fixed
  beforehand; the lower half-circle at $\bar z/R=0.23$ reads 0.0409 against the
  printed 0.040 (the symbol's datum point is not stated).
- The Miles curves are not drawn at their printed coefficients: least squares
  gives 0.1006, 0.0807, 0.0315 for the labels 0.10, 0.080, 0.032. Eq. (4.16)
  with $C_1=0.235$ gives 0.1007 and 0.0316, so the 0.10 and 0.032 curves look
  drawn from the unrounded equation 【推導】. The 0.080 curve is not eq. (4.16)
  at any ring depth of Table 4.1.
- Report-only: a flat cylinder at the volume-equivalent depth $h-a/3$
  【推導】 is 0.016–0.028 above Fig. 2.22 for $1.0\le h/a\le1.36$ and meets it
  at $h/a=1.8$.

Not digitized: the overlapping markers of Fig. 4.2 at $\bar z/R<0.06$
(Table 4.1 prints them), Fig. 2.5 (flat cylinder, a plot of eq. 2.19 for which
the equation and roots are given instead), and Fig. 2.28 (spherical tank, not
a cylinder).
