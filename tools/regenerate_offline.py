"""C74: regenerate every offline result and compare it with the committed file.

Usage: tools/.venv/bin/python -I tools/regenerate_offline.py [--update-manifest]

Each generator in JOBS is rerun into a temporary directory; its outputs are
compared with the committed files:
  * JSON: same structure, strings equal, numbers equal within a relative
    1e-9 (floating-point noise across platforms), or 1e-300 absolute;
  * any other text (generated Rust tables): byte for byte.
A mismatch makes the script exit 1 and print the first differences, so CI
fails when a committed result no longer follows from its generator.
--update-manifest rewrites data/reports/offline_manifest.json (SHA-256 of
every committed output and input), which C74_offline_regeneration.test.ts
checks on every CI run, including runs without Python.

The NRLMSISE-00 Fortran source is not in the repository; it is downloaded
from NASA SPDF and checked against the pinned SHA-256 below.
"""
import hashlib
import json
import math
import os
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
PY = sys.executable
MSIS_URL = "https://spdf.gsfc.nasa.gov/pub/models/old_nonpublic/old_models_from_nssdc/atmospheric/msis/nrlmsise00/nrlmsise00_sub.for"
MSIS_SHA256 = "5fc43b10dbd88bdbfbb7c3cf49b9a10ce1016f6183fd3b7396205d43d4ae9f0e"

# (generator, [inputs], [outputs]); "{out}/" marks a temp output path.
JOBS = [
    ("tools/combustion_table.py", [], ["data/combustion/ch4_lox_chamber.json"]),
    ("tools/chamber_gamma_to_rust.py", ["data/combustion/ch4_lox_chamber.json"], ["core/src/raptor/chamber_gamma.rs"]),
    ("tools/raptor_l1_tables.py", [], ["data/combustion/raptor_l1_tables.json", "core/src/raptor/l1_tables.rs"]),
    ("tools/rvac_cf_table.py", [], ["data/combustion/rvac_cf_table.json", "core/src/raptor/rvac_tables.rs"]),
    ("tools/fay_riddell_compare.py", [], ["data/reports/stagnation_heating.json"]),
    ("tools/sensitivity_inlet_temperature.py", [], ["data/reports/sensitivity_inlet_temperature.json"]),
    ("tools/subcooling_cstar.py", [], ["data/reports/subcooling_cstar.json"]),
    ("tools/msis_blockdata_to_rust.py", ["@MSIS@"], ["core/src/env/nrlmsise00/data.rs"]),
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
        if a == b or abs(a - b) <= max(1e-9 * max(abs(a), abs(b)), 1e-300) or (math.isnan(a) and math.isnan(b)):
            return []
        return [f"{path}: {a!r} vs {b!r}"]
    return [] if a == b else [f"{path}: {a!r} vs {b!r}"]


def fetch_msis(tmp):
    dest = os.path.join(tmp, "nrlmsise00_sub.for")
    subprocess.run(["curl", "-sSfL", "--retry", "4", "-o", dest, MSIS_URL], check=True)
    got = sha256(dest)
    if got != MSIS_SHA256:
        sys.exit(f"NRLMSISE-00 source changed upstream: sha256 {got}")
    return dest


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
                    diffs = [] if open(committed, "rb").read() == open(n, "rb").read() else ["text differs"]
                status = "ok" if not diffs else f"{len(diffs)} differences, first: {diffs[:3]}"
                print(f"{gen} -> {o}: {status}")
                if diffs:
                    failures.append(f"{o}: {diffs[:3]}")
    if "--update-manifest" in sys.argv:
        files = sorted({o for _, _, outs in JOBS for o in outs} | {i for _, ins, _ in JOBS for i in ins if not i.startswith("@")} | {"cfd/results/c13_surface_flow.csv.gz"} | {g for g, _, _ in JOBS})
        manifest = {"note": "C74: SHA-256 of every offline result, input and generator; tools/regenerate_offline.py reproduces the results in CI.",
                    "msis_source": {"url": MSIS_URL, "sha256": MSIS_SHA256},
                    "files": {f: sha256(os.path.join(ROOT, f)) for f in files if os.path.isfile(os.path.join(ROOT, f))}}
        json.dump(manifest, open(os.path.join(ROOT, "data/reports/offline_manifest.json"), "w"), indent=1)
        open(os.path.join(ROOT, "data/reports/offline_manifest.json"), "a").write("\n")
    if failures:
        print("\n".join(failures))
        sys.exit(1)


if __name__ == "__main__":
    main()
