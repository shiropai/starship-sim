# C127 reference data (D-36)

## Sources used

| Source | Where | SHA-256 | Used for |
|---|---|---|---|
| Love, Grigsby, Lee & Woodling, *Experimental and Theoretical Studies of Axisymmetric Free Jets*, NASA TR R-6, 1959 | https://ntrs.nasa.gov/api/citations/19980228067/downloads/19980228067.pdf ; Fig. 8(a) report p. 82 (PDF p. 88); definition of l/d_j on p. 6; gamma_j = 1.400 on p. 7 | 90ff299747ab1d6bc88367961fc08790b02861127002b2a299bf51683db1da7e | Mach disk measurements, sonic nozzle (tr_r6_fig8a.yaml) |
| Ames Research Staff, *Equations, Tables, and Charts for Compressible Flow*, NACA Report 1135, 1953 | https://ntrs.nasa.gov/api/citations/19930091059/downloads/19930091059.pdf ; Table II, pp. 634–637 (PDF pp. 23–26); eqs. (44), (171c) | 1971643025181d1216b0b0a359d2a5a3adf5d254d3e158e19ba880b368b86e53 | Prandtl–Meyer angle and isentropic p/p_t (naca1135_table2.yaml) |
| J. Fluid Mech. vol. 1000, A60 (2024), open access, arXiv 2404.07329 | eq. (5.2) and the text after it | — | Mach disk correlation L_MD/D_e = sqrt(eta0/2.4), eta0 = p0/p_a; less valid for eta0 < 5 |

## TR R-6 Fig. 8(a) digitization 【推導】

- Page rendered at 200 dpi (pdftoppm). Axis grid lines located on the image and used to map pixels to the log abscissa (p_j/p_inf) and linear ordinate (l/d_j); circular symbols found with a circle finder, centres mapped through the grid.
- Only the M_j = 1.00 (sonic) symbols are taken. Points below p_j/p_inf ≈ 2.6 are focal points of intersecting shocks, not Mach disks (TR R-6 p. 6); they fall below p0/p_a = 5 and are used only to check the out-of-range error.
- Close clusters of symbols may have merged into one point; this is a limit of the reading, not of the data.
- Conversion: sonic exit, gamma 1.4, p0/p_j = 1.2^3.5 = 1.8929.

## Result (C127_plume_mach_disk.rs)

Model/measurement for the 29 points with p0/p_a in [5, 201]: 0.950 to 1.144. The worst points are at the high end (1.098 at 171, 1.144 at 200.6); 1.088 at 5.28.

The ±15 % band is 【推導】: neither TR R-6 nor JFM 1000 A60 gives a tolerance (TR R-6 p. 5 says only that accuracy falls slightly as p_j/p_inf rises). The band was fixed after the ratios above had been looked at. This is disclosed in the PR and asked about there.

With the constant often quoted for Crist, Sherman & Glass (0.67·sqrt(p0/p_a)) the ratio at p0/p_a 200.6 is about 1.19 and would leave the band. The primary paper (AIAA J. 4(1), 68–71, 1966) is paywalled and was not read: 【找不到】 primary.

Accepted range: p0/p_a in [5, 201], sonic exit, gamma 1.400. Everything else returns OutsideCorrelation, including supersonic bells (no public supersonic-nozzle Mach disk data were found in a form usable here; TR R-6 Figs. 8(b)–(e) cover M_j 1.5–3 for air and were not digitized).

## Initial jet-boundary angle

delta = nu(M_b) − nu(M_e) + theta_N, M_b from p_a/p0 by eq. (44) of NACA 1135; theta_N added as TR R-6 p. 7 says. Checked against Table II within its printing precision (nu to 0.0005°, p/p_t to half a unit in the 4th significant digit, propagated). Overexpanded exits (lip shock) return OutsideCorrelation.

## Plasma brightness and frost height: 【找不到】

Search log (2026-12-13):

1. Web search "rocket plume afterburning luminosity correlation methane oxygen exhaust radiance model NASA". Read: Tejwani, *Transmittance and radiance computations for rocket engine plume environments*, HT2003-47406 (NTRS 20040013438): a layered radiative-transfer computation that needs species and temperature fields along the line of sight; it is not a brightness correlation driven by chamber and ambient pressure. NTRS 19800015868 (plume flow field and radiation analyses, microfiche scan) is largely illegible. No correlation for visible afterburning brightness of a methane–oxygen plume was found.
2. Web search "cryogenic tank exterior frost layer thickness growth correlation liquid oxygen ambient humidity NASA". Read: Kandula, *Frost growth and densification on a flat surface in laminar flow with variable humidity* (NTRS 20120013683): flat aluminium plate at 255 K in forced flow; frost thickness vs time, not the frost line height on a cryogenic tank. NASA TN D-7334 (NTRS 19740002747) is about carbon dioxide cryodeposits in vacuum. No correlation that gives frost height on the vehicle from simulator outputs was found.

Neither quantity is implemented.
