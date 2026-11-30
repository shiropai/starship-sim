# NRLMSISE-00 official test output

`nrlmsise00_output.txt` is the unmodified output of the official test driver
`nrlmsise00_driver.for` (NRL, MSISE-00 01-FEB-02), downloaded 2026-11-30 from
https://spdf.gsfc.nasa.gov/pub/models/old_nonpublic/old_models_from_nssdc/atmospheric/msis/nrlmsise00/

Checkpoint C10 (`tests/checkpoints/C10_nrlmsise00.rs`) runs the same 17 cases
through the Rust port and compares against this file.

Driver inputs (from `nrlmsise00_driver.for`), cases 1–15:

| case | IYD | UT s | alt km | lat | long | LST h | F107A | F107 | Ap |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 172 | 29000 | 400 | 60 | −70 | 16 | 150 | 150 | 4 |
| 2 | 81 | 29000 | 400 | 60 | −70 | 16 | 150 | 150 | 4 |
| 3 | 172 | 75000 | 1000 | 60 | −70 | 16 | 150 | 150 | 4 |
| 4 | 172 | 29000 | 100 | 60 | −70 | 16 | 150 | 150 | 4 |
| 5 | 172 | 29000 | 400 | 0 | −70 | 16 | 150 | 150 | 4 |
| 6 | 172 | 29000 | 400 | 60 | 0 | 16 | 150 | 150 | 4 |
| 7 | 172 | 29000 | 400 | 60 | −70 | 4 | 150 | 150 | 4 |
| 8 | 172 | 29000 | 400 | 60 | −70 | 16 | 70 | 150 | 4 |
| 9 | 172 | 29000 | 400 | 60 | −70 | 16 | 150 | 180 | 4 |
| 10 | 172 | 29000 | 400 | 60 | −70 | 16 | 150 | 150 | 40 |
| 11–15 | 172 | 29000 | 0, 10, 30, 50, 70 | 60 | −70 | 16 | 150 | 150 | 4 |

Cases 16–17: switch 9 = −1 (3-hour Ap history, all seven values 100), case 1
inputs at 400 km and 100 km.
