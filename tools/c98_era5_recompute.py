"""C98: the monthly ERA5 statistics of the launch site, computed again from the raw files.

Written apart from tools/era5_extract.py, which made the two tables: netCDF4 and the
standard library only, with its own mean, sample standard deviation and percentiles
(linear between the sorted values). It also checks that the raw files are those the
manifest names and that no analysis of 2021-2025 (00, 06, 12, 18 UTC) is missing or twice.

Usage: python -I tools/c98_era5_recompute.py RAW_DIR
RAW_DIR: the folder with the monthly files (not in git). Needs netCDF4 and pyyaml.
Output: data/reports/c98_era5_recompute.json.
"""
import csv
import datetime as dt
import hashlib
import json
import math
import pathlib
import sys

import netCDF4
import yaml

ROOT = pathlib.Path(__file__).resolve().parents[1]
FOLDER = ROOT / "data" / "reference" / "era5"
TABLES = {"levels": "climatology_monthly_levels.csv", "surface": "climatology_monthly_surface.csv"}
REPORT = ROOT / "data" / "reports" / "c98_era5_recompute.json"
SITE = (26.0, 262.75)
STANDARD_GRAVITY = 9.80665
YEARS, MONTHS, HOURS = range(2021, 2026), range(1, 13), (0, 6, 12, 18)
SHARES = (5, 50, 95)
EPOCH = dt.datetime(1900, 1, 1)
LEVELS = {"zh": ("pl", "geopotential", STANDARD_GRAVITY), "t_K": ("pl", "temperature", 1.0), "u_ms": ("pl", "u_component_of_wind", 1.0),
          "v_ms": ("pl", "v_component_of_wind", 1.0), "q_kgkg": ("q", "specific_humidity", 1.0)}
SURFACE = {"t2m_K": ("sl", "2m_temperature", 1.0), "sp_Pa": ("sl", "surface_pressure", 1.0),
           "u10_ms": ("sl", "10m_u_component_of_wind", 1.0), "v10_ms": ("sl", "10m_v_component_of_wind", 1.0)}


def place(values, wanted):
    found = [i for i, v in enumerate(values) if float(v) == wanted]
    if len(found) != 1:
        raise SystemExit(f"{wanted} is not one point of the grid")
    return found[0]


def read(raw, kind, fields):
    """{(year, month): {"level": [...] or None, field: rows by time}} of one kind of file."""
    out = {}
    for year in YEARS:
        for month in MONTHS:
            with netCDF4.Dataset(raw / f"{kind}_{year}{month:02d}.nc") as d:
                i, j = place(d["latitude"][:], SITE[0]), place(d["longitude"][:], SITE[1])
                first = dt.datetime(year, month, 1)
                days = ((first + dt.timedelta(days=32)).replace(day=1) - first).days
                wanted = [first + dt.timedelta(days=k, hours=h) for k in range(days) for h in HOURS]
                if [EPOCH + dt.timedelta(hours=int(t)) for t in d["time"][:]] != wanted:
                    raise SystemExit(f"{kind}_{year}{month:02d}: an analysis is missing, twice or out of order")
                rows = {name: d[name][..., i, j].tolist() for name in fields}
                out[year, month] = {"level": [int(p) for p in d["level"][:]] if "level" in d.variables else None, **rows}
    return out


def numbers(values):
    """Mean, sample standard deviation and the shares, in the order of the tables."""
    if not all(isinstance(v, float) and math.isfinite(v) for v in values):
        raise SystemExit("a value is missing")
    n, x = len(values), sorted(values)
    mean = math.fsum(x) / n
    spread = math.sqrt(math.fsum((v - mean) ** 2 for v in x) / (n - 1))

    def share(p):
        at = p / 100.0 * (n - 1)
        low = math.floor(at)
        return x[low] + (at - low) * (x[min(low + 1, n - 1)] - x[low])

    return [mean, spread, *map(share, SHARES)]


def columns(name):
    return [f"{name}_mean_m", f"{name}_std_m"] if name == "zh" else [f"{name}_mean", f"{name}_std", *(f"{name}_p{p:02d}" for p in SHARES)]


def compare(table, month_of, fields):
    """The largest difference of every column, and how many digits the table prints."""
    worst = {}
    for row in table:
        for name, (kind, field, divide) in fields.items():
            values = [v / divide for v in month_of(row, kind, field)]
            if len(values) != int(row["n"]):
                raise SystemExit(f"month {row['month']}: {len(values)} values, the table says {row['n']}")
            for column, again in zip(columns(name), numbers(values)):
                text = row[column]
                unit = 10.0 ** (math.floor(math.log10(abs(again))) - 5) if name == "q_kgkg" and again else 10.0 ** -(2 if name == "zh" else 4)
                off = abs(float(text) - again) / unit
                if column not in worst or off > worst[column]["in_last_places"]:
                    worst[column] = {"in_last_places": round(off, 3), "month": int(row["month"]), "level_hPa": int(row["level_hPa"]) if "level_hPa" in row else None,
                                     "table": float(text), "again": float(f"{again:.9g}")}
    return worst


def main(raw):
    manifest = yaml.safe_load((FOLDER / "manifest.yaml").read_text())
    listed = {f["file"]: f["sha256"] for f in manifest["raw_inputs_not_in_git"]}
    names = [f"{kind}_{y}{m:02d}.nc" for kind in ("pl", "sl", "q") for y in YEARS for m in MONTHS]
    digest = lambda path: hashlib.sha256(path.read_bytes()).hexdigest()
    other = [name for name in names if digest(raw / name) != listed.get(name)]
    if other:
        raise SystemExit(f"not the files of the manifest: {other}")
    fields = {kind: [f for k, f, _ in {**LEVELS, **SURFACE}.values() if k == kind] for kind in ("pl", "sl", "q")}
    months = {kind: read(raw, kind, fields[kind]) for kind in fields}

    def on_level(row, kind, field):
        parts = [months[kind][y, int(row["month"])] for y in YEARS]
        return [time[p["level"].index(int(row["level_hPa"]))] for p in parts for time in p[field]]

    at_ground = lambda row, kind, field: [v for y in YEARS for v in months[kind][y, int(row["month"])][field]]
    tables = {k: list(csv.DictReader((FOLDER / name).open())) for k, name in TABLES.items()}
    out = {
        "what": "C98: the monthly ERA5 statistics at the launch site computed again from the raw files, by a program written apart from the one that made the tables",
        "tool": "tools/c98_era5_recompute.py",
        "tool_sha256": digest(pathlib.Path(__file__)),
        "provenance": {"kind": "generated", "generator": "tools/c98_era5_recompute.py"},
        "raw_files": {"count": len(names), "match_the_manifest": True},
        "tables_sha256": {name: digest(FOLDER / name) for name in TABLES.values()},
        "rows": {k: len(t) for k, t in tables.items()},
        "analyses_per_month": {row["month"]: int(row["n"]) for row in tables["surface"]},
        "unit": "in_last_places: difference divided by one unit of the last digit that the table prints; 0.5 is rounding alone",
        "largest_difference": {"levels": compare(tables["levels"], on_level, LEVELS), "surface": compare(tables["surface"], at_ground, SURFACE)},
    }
    REPORT.write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n")
    print(max(v["in_last_places"] for t in out["largest_difference"].values() for v in t.values()))


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    main(pathlib.Path(sys.argv[1]))
