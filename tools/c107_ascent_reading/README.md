# Reading scripts of C107 part 2d

They turned the figures and printed tables of the reports in `docs/findings/C107_2d_ascent_method.md` into `data/reference/c107/ascent/points.json`.
`C107_WORK` is a folder with the report PDFs, `dig/` (page images and point files) and `repo/` (this repository). The page images are not kept here.

- `dk3.py`, `kout.py`: set K; `dl.py`: L; `mfit.py`, `mz.py`, `mout.py`: M; `dab.py`, `about.py`: AB; `do.py`: O.
- `v_table.py`, `w_table.py`: printed tables of V and W, typed by eye; running them checks each row against its printed centre of pressure.
- `assemble.py`: puts everything into the input of `tools/c107_ascent.py`.
