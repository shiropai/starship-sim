# Reading scripts of C107 part 2d

They turned the figures and printed tables of the reports in `docs/findings/C107_2d_ascent_method.md` into `data/reference/c107/ascent/points.json`.
`C107_WORK` is a folder with the report PDFs, `dig/` (page images and point files) and `repo/` (this repository). The page images are not kept here.

- `dk3.py`, `kout.py`: set K; `dl.py`: L; `mfit.py`, `mz.py`, `mout.py`: M; `dab.py`, `about.py`: AB; `do.py`: O.
- `v_table.py`, `w_table.py`: printed tables of V and W, typed by eye; running them checks each row against its printed centre of pressure.
- `assemble.py`: puts everything into the input of `tools/c107_ascent.py`.
- `ad_candidates.py`, `ad_read.py`: AD (NASA CR-413, PDF p. 68-85, figs. 7 and 8), filled symbols only, second-hand from its references 3 and 4. The axes are fitted to every labelled line (all residuals below 1 px rms). Reading 1 is the best place of a filled outline, reading 2 the middle of what is left after shrinking the black area. Every symbol was then looked at with both readings drawn on it; five picks were corrected by eye (`PICK`). Figure 8 shows no cone alone at Mach 0.8 and 0.9. The 33 deg symbol of fig. 8e at 2.5 diameters is drawn 33 px left of its place; its height was read.
- `ae_read.py`: AE (NASA TM X-53770, PDF p. 153-156, figs. 25a-c and 26). Reading 1 is the centre by eye on an enlarged picture, reading 2 the fit of the outline; the value kept is reading 2. Points above Mach 5.05 are outside the table of the ascent and were not read. The report names no accuracy for coefficients.
- `ad_ae.py`: turns both into readings and adds them to `points.json`. Error: the larger of (rms difference of the two readings / sqrt 2) and half the symbol's radius, with the residual of the axes; a triangle adds a sixth of its height, because the report does not say which point of it was meant.
- `n_read.py`: N (CR-74458, PDF p. 33 and 34, figs. 13 and 14), read last. Reading 1 is the centre by eye, reading 2 the dot printed in the middle of each symbol, or the outline where the dot is lost in lines (5 of 42). `ad_ae.py` adds it when its file is given. Squares (yaw) were not read. The report prints slopes and centres, not the angles they rest on: the balance error is carried over through the five angles of the error table, -4 to 4 deg.
