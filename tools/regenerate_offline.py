"""C74: regenerate every offline result and compare it with the committed file.

Usage: tools/.venv/bin/python -I tools/regenerate_offline.py [--update-manifest]

Each generator in JOBS is rerun into a temporary directory; its outputs are
compared with the committed files:
  * JSON: same structure, strings equal, numbers equal within a relative
    1e-9 (floating-point noise across platforms) with an absolute floor of
    1e-12, needed for quantities that are differences of nearly equal
    numbers (relative changes of order 1e-4 carry ~1e-13 of platform noise
    from inputs that agree to 1e-9; every value in these files is a
    physical quantity or ratio far above 1e-12);
  * generated Rust tables: the text around the numbers byte for byte, every
    number with the same tolerance (the libraries print full precision, so
    Linux and macOS builds of CEA/Cantera differ in the last digits).
Tolerance rationale (review 8 R8-1): measured cross-platform noise with the
pinned library versions is ~1e-14 relative on table entries and up to ~3e-13
absolute on relative changes (differences of nearly equal numbers, whose
scale is 1, so the matching bound is 1e-9 x 1); a real change of a generator,
input or library would move results by 1e-6 or more, and the physics gates
are +-3 %. Relative 1e-9 with a 1e-12 absolute floor sits between the two.
A mismatch makes the script exit 1 and print the first differences, so CI
fails when a committed result no longer follows from its generator.
--update-manifest rewrites data/reports/offline_manifest.json (SHA-256 of
every committed output and input), which C74_offline_regeneration.test.ts
checks on every CI run, including runs without Python.

The NRLMSISE-00 Fortran source is not in the repository; it is downloaded
from NASA SPDF or, when SPDF does not answer, from a byte-identical copy at a
pinned commit. Both must match the same pinned SHA-256 below, so the mirror
cannot change the input. (NRL's own server, map.nrl.navy.mil/map/pub/nrl, did
not serve the file on 2026-12-18.) The Rust port is compared with the 17
official Fortran test cases in tests/checkpoints/C10_nrlmsise00.rs.
"""
import hashlib
import json
import math
import re
import os
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PY = sys.executable
MSIS_URL = "https://spdf.gsfc.nasa.gov/pub/models/old_nonpublic/old_models_from_nssdc/atmospheric/msis/nrlmsise00/nrlmsise00_sub.for"
MSIS_MIRROR_URL = "https://raw.githubusercontent.com/timduly4/pyglow/1988757f3b6a4bd5ed98266a3fb1dc64f2513fc5/static/nrlmsise00_sub.for"
MSIS_SHA256 = "5fc43b10dbd88bdbfbb7c3cf49b9a10ce1016f6183fd3b7396205d43d4ae9f0e"

# (generator, [inputs], [outputs]); "{out}/" marks a temp output path.
JOBS = [
    ("tools/combustion_table.py", [], ["data/combustion/ch4_lox_chamber.json"]),
    ("tools/chamber_gamma_to_rust.py", ["data/combustion/ch4_lox_chamber.json"], ["core/src/raptor/chamber_gamma.rs"]),
    ("tools/raptor_l1_tables.py", [], ["data/combustion/raptor_l1_tables.json", "core/src/raptor/l1_tables.rs"]),
    ("tools/rvac_cf_table.py", [], ["data/combustion/rvac_cf_table.json", "core/src/raptor/rvac_tables.rs"]),
    ("tools/c109_gas_table.py", ["data/combustion/raptor_l1_tables.json"], ["data/combustion/low_pressure_gas.json"]),
    ("tools/c45_water_tables.py", [], ["data/combustion/c45_water_tables.json"]),
    ("tools/fay_riddell_compare.py", [], ["data/reports/stagnation_heating.json"]),
    ("tools/equilibrium_air_table.py", [], ["data/reference/c76/equilibrium_air.csv"]),
    ("tools/sensitivity_inlet_temperature.py", [], ["data/reports/sensitivity_inlet_temperature.json"]),
    ("tools/subcooling_cstar.py", [], ["data/reports/subcooling_cstar.json"]),
    ("tools/fluid_properties.py", [], ["data/fluid_properties.yaml"]),
    ("tools/fuel_rich_partial.py", [], ["data/reports/fuel_rich_partial_tables.json"]),
    ("tools/msis_blockdata_to_rust.py", ["@MSIS@"], ["core/src/env/nrlmsise00/data.rs"]),
    ("tools/cf_interp_check.py", ["data/combustion/rvac_cf_table.json"], ["data/reports/cf_interpolation_check.json"]),
    ("tools/f7_max_q.py", ["data/reference/webcast/f7_ascent_overlay.json"], ["data/reports/f7_max_q.json"]),
    ("cfd/c13/compare.py", ["@C13_SURFACE@", "cfd/c13/exp"], ["cfd/results/c13_onera_m6.json"]),
]


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def same(a, b, path="$"):
    if isinstance(a, dict) and isinstance(b, dict):
        if set(a) != set(b):
            return [f"{path}: keys differ {sorted(set(a) ^ set(b))}"]
        return [d for k in a for d in same(a[k], b[k], f"{path}.{k}")]
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return [f"{path}: length {len(a)} vs {len(b)}"]
        return [d for i, (x, y) in enumerate(zip(a, b)) for d in same(x, y, f"{path}[{i}]")]
    if isinstance(a, (int, float)) and isinstance(b, (int, float)) and not isinstance(a, bool):
        if a == b or abs(a - b) <= max(1e-9 * max(abs(a), abs(b)), 1e-12) or (math.isnan(a) and math.isnan(b)):
            return []
        return [f"{path}: {a!r} vs {b!r}"]
    return [] if a == b else [f"{path}: {a!r} vs {b!r}"]


NUM = re.compile(r"-?\d+\.\d*(?:[eE][-+]?\d+)?|-?\d+[eE][-+]?\d+")


def same_text(a, b):
    """Generated source: identical apart from float literals, which follow same()."""
    if NUM.sub("#", a) != NUM.sub("#", b):
        return ["text around the numbers differs"]
    return same([float(x) for x in NUM.findall(a)], [float(x) for x in NUM.findall(b)], "numbers")


def fetch_msis(tmp):
    dest = os.path.join(tmp, "nrlmsise00_sub.for")
    for url in (MSIS_URL, MSIS_MIRROR_URL):
        cmd = ["curl", "-sSfL", "--connect-timeout", "20", "--max-time", "120", "--retry", "2", "-o", dest, url]
        r = subprocess.run(cmd, capture_output=True, text=True)
        if r.returncode != 0:
            print(f"NRLMSISE-00 source: {url} failed (curl {r.returncode}): {r.stderr.strip()}")
            continue
        got = sha256(dest)
        if got != MSIS_SHA256:
            sys.exit(f"NRLMSISE-00 source differs from the pinned copy: {url} sha256 {got}")
        print(f"NRLMSISE-00 source: {url} (sha256 ok)")
        return dest
    sys.exit("NRLMSISE-00 source: neither SPDF nor the mirror could be downloaded")


def c13_surface(tmp):
    import gzip
    dest = os.path.join(tmp, "surface_flow.csv")
    with gzip.open(os.path.join(ROOT, "cfd/results/c13_surface_flow.csv.gz"), "rb") as fi, open(dest, "wb") as fo:
        fo.write(fi.read())
    return dest


def main():
    failures = []
    with tempfile.TemporaryDirectory() as tmp:
        for gen, ins, outs in JOBS:
            args = []
            for i in ins:
                args.append(fetch_msis(tmp) if i == "@MSIS@" else c13_surface(tmp) if i == "@C13_SURFACE@" else os.path.join(ROOT, i))
            new = [os.path.join(tmp, os.path.basename(o)) for o in outs]
            r = subprocess.run([PY, "-I", os.path.join(ROOT, gen), *args, *new], cwd=ROOT, capture_output=True, text=True)
            if r.returncode != 0:
                failures.append(f"{gen}: exit {r.returncode}\n{r.stderr[-2000:]}")
                continue
            for o, n in zip(outs, new):
                committed = os.path.join(ROOT, o)
                if o.endswith(".json"):
                    diffs = same(json.load(open(committed)), json.load(open(n)))
                else:
                    diffs = same_text(open(committed).read(), open(n).read())
                status = "ok" if not diffs else f"{len(diffs)} differences, first: {diffs[:3]}"
                print(f"{gen} -> {o}: {status}")
                if diffs:
                    failures.append(f"{o}: {diffs[:3]}")
    if "--update-manifest" in sys.argv:
        files = sorted({o for _, _, outs in JOBS for o in outs} | {i for _, ins, _ in JOBS for i in ins if not i.startswith("@")} | {"cfd/results/c13_surface_flow.csv.gz"} | {g for g, _, _ in JOBS})
        manifest = {"note": "C74: SHA-256 of every offline result, input and generator; tools/regenerate_offline.py reproduces the results in CI.",
                    "msis_source": {"url": MSIS_URL, "mirror_url": MSIS_MIRROR_URL,
                                    "mirror_note": "byte-identical transport copy, not the source (位元相同的傳輸副本，非來源)", "sha256": MSIS_SHA256},
                    "files": {f: sha256(os.path.join(ROOT, f)) for f in files if os.path.isfile(os.path.join(ROOT, f))}}
        json.dump(manifest, open(os.path.join(ROOT, "data/reports/offline_manifest.json"), "w"), indent=1, ensure_ascii=False)
        open(os.path.join(ROOT, "data/reports/offline_manifest.json"), "a").write("\n")
    if failures:
        print("\n".join(failures))
        sys.exit(1)


if __name__ == "__main__":
    main()
