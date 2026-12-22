"""Reduce the Mac's ERA5 (ARCO-ERA5) download to the launch-site extract in data/reference/era5/.

Inputs (not in git): the monthly NetCDF files written by the production-side
downloader (ARCO-ERA5 Zarr mirror, box N 26.25 / S 25.75 / W -97.5 / E -96.75,
2021-2025, 00/06/12/18 UTC) and its manifest_arco.jsonl. Flight-day profiles are
read straight from the same ARCO store (anonymous access).

Outputs (committed):
  climatology_monthly_levels.csv   per month x pressure level, 2021-2025
  climatology_monthly_surface.csv  per month, surface fields
  flight_day_profiles.csv          the two analysis hours that bracket each liftoff
  flight_day_surface.csv           2 m, 10 m and surface fields for the same hours
  manifest.yaml                    product, version, parameters, SHA-256 of inputs and outputs

Requires xarray, zarr, gcsfs, netCDF4, pyyaml (python -I tools/era5_extract.py RAW_DIR).
With --flight-surface instead of RAW_DIR, only flight_day_surface.csv and its
manifest entry are rewritten. No CDS key is used or read.
"""

import csv
import datetime as dt
import hashlib
import json
import os
import re
import sys
from zoneinfo import ZoneInfo

import numpy as np
import xarray as xr
import yaml

STORE = "gs://gcp-public-data-arco-era5/ar/full_37-1h-0p25deg-chunk-1.zarr-v3"
REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(REPO, "data", "reference", "era5")
FLIGHTS = os.path.join(REPO, "data", "reference", "flights")

# Grid point nearest Pad 1 (data/vehicle.yaml launch_site: 25.996097 N, -97.154706; FAA OE/AAA).
SITE_LAT = 26.0
SITE_LON = 360.0 - 97.25
G0 = 9.80665  # standard gravity, m s^-2 (geopotential -> geopotential height)
PERCENTILES = (5, 50, 95)
PL_FIELDS = {"temperature": "t_K", "u_component_of_wind": "u_ms", "v_component_of_wind": "v_ms"}
Q_VAR = "specific_humidity"  # own files, q_YYYYMM.nc; last columns, 6 significant digits
SL_FIELDS = {
    "2m_temperature": "t2m_K",
    "surface_pressure": "sp_Pa",
    "10m_u_component_of_wind": "u10_ms",
    "10m_v_component_of_wind": "v10_ms",
}
FLIGHT_SURFACE_NOTE = "same hours and grid point as the flight-day profiles; zsfc_m = geopotential_at_surface / 9.80665, so the 10 m wind is at geopotential height zsfc_m + 10 m"


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def load(raw_dir, prefix):
    files = sorted(f for f in os.listdir(raw_dir) if re.fullmatch(prefix + r"_\d{6}\.nc", f))
    parts = []
    for name in files:
        with xr.open_dataset(os.path.join(raw_dir, name)) as ds:
            parts.append(ds.sel(latitude=SITE_LAT, longitude=SITE_LON).load())
    return xr.concat(parts, dim="time"), files


def four_decimals(x):
    return round(x, 4)


def six_digits(x):
    return float(f"{x:.6g}")


def stats(values, fmt=four_decimals):
    v = np.asarray(values, dtype=float)
    if not np.isfinite(v).all():
        raise ValueError("non-finite ERA5 values")
    return [fmt(float(v.mean())), fmt(float(v.std(ddof=1)))] + [fmt(float(np.percentile(v, p))) for p in PERCENTILES]


def stat_header(name):
    return [f"{name}_mean", f"{name}_std"] + [f"{name}_p{p:02d}" for p in PERCENTILES]


def with_humidity(pl, q):
    """pl plus specific humidity; both downloads must cover the same times and levels."""
    if not (np.array_equal(pl.time.values, q.time.values) and np.array_equal(pl.level.values, q.level.values)):
        raise ValueError("humidity files do not cover the same times and levels as the pl files")
    return pl.assign({Q_VAR: q[Q_VAR]})


def write_levels(pl):
    path = os.path.join(OUT, "climatology_monthly_levels.csv")
    header = ["month", "level_hPa", "n", "zh_mean_m", "zh_std_m"]
    for name in PL_FIELDS.values():
        header += stat_header(name)
    header += stat_header("q_kgkg")
    with open(path, "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(header)
        for month in range(1, 13):
            sub = pl.sel(time=pl.time.dt.month == month)
            for level in sorted(pl.level.values.tolist(), reverse=True):
                lv = sub.sel(level=level)
                zh = lv["geopotential"].values / G0
                row = [month, int(level), len(zh), round(float(zh.mean()), 2), round(float(zh.std(ddof=1)), 2)]
                for var in PL_FIELDS:
                    row += stats(lv[var].values)
                row += stats(lv[Q_VAR].values, six_digits)
                w.writerow(row)
    return path


def write_surface(sl):
    path = os.path.join(OUT, "climatology_monthly_surface.csv")
    header = ["month", "n"]
    for name in SL_FIELDS.values():
        header += stat_header(name)
    with open(path, "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(header)
        for month in range(1, 13):
            sub = sl.sel(time=sl.time.dt.month == month)
            row = [month, sub.sizes["time"]]
            for var in SL_FIELDS:
                row += stats(sub[var].values)
            w.writerow(row)
    return path


def liftoffs():
    """Actual liftoff (date, local clock) from data/reference/flights; CT is America/Chicago."""
    out, skipped = [], []
    for name in sorted(os.listdir(FLIGHTS)):
        if not name.endswith(".yaml"):
            continue
        text = open(os.path.join(FLIGHTS, name)).read()
        actual = text[text.find("\nactual:"):]
        block = actual[actual.find("event: liftoff"):][:600]
        flight = int(re.search(r"^flight: (\d+)", text, re.M).group(1))
        date = re.search(r"date: '?(\d{4}-\d{2}-\d{2})", block)
        clock = re.search(r"clock_local: '?(\d{2}:\d{2})", block)
        zone = re.search(r"time_zone: CT", block)
        if not (date and clock and zone):
            skipped.append({"flight": flight, "reason": "no actual liftoff clock time in " + name})
            continue
        local = dt.datetime.fromisoformat(f"{date.group(1)}T{clock.group(1)}").replace(tzinfo=ZoneInfo("America/Chicago"))
        out.append((flight, name, local, local.astimezone(dt.timezone.utc)))
    return out, skipped


def profile_rows(ds, flight, utc, hour):
    sel = {"time": np.datetime64(hour), "latitude": SITE_LAT, "longitude": SITE_LON}
    prof = ds[["geopotential", "temperature", "u_component_of_wind", "v_component_of_wind", "specific_humidity"]].sel(sel).load()
    if not all(np.isfinite(prof[v].values).all() for v in prof.data_vars):
        return None
    rows = []
    for level in sorted(prof.level.values.tolist(), reverse=True):
        p = prof.sel(level=level)
        rows.append([
            flight, utc.strftime("%Y-%m-%dT%H:%MZ"), hour.strftime("%Y-%m-%dT%H:00Z"), int(level),
            round(float(p["geopotential"]) / G0, 2), round(float(p["temperature"]), 3),
            round(float(p["u_component_of_wind"]), 3), round(float(p["v_component_of_wind"]), 3),
            six_digits(float(p[Q_VAR])),
        ])
    return rows


def open_store():
    return xr.open_zarr(STORE, chunks=None, storage_options={"token": "anon"})


def analysis_hours(utc):
    """The two hourly analyses that bracket a liftoff."""
    floor = utc.replace(minute=0, second=0, microsecond=0, tzinfo=None)
    return floor, floor + dt.timedelta(hours=1)


def write_flight_surface(ds, flights):
    """Surface fields at the bracketing hours. The 10 m wind is 10 m above the model surface, zsfc_m."""
    path = os.path.join(OUT, "flight_day_surface.csv")
    point = {"latitude": SITE_LAT, "longitude": SITE_LON}
    with open(path, "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["flight", "liftoff_utc", "valid_time_utc", "zsfc_m"] + list(SL_FIELDS.values()))
        for flight, _, _, utc in flights:
            for hour in analysis_hours(utc):
                p = ds[["geopotential_at_surface", *SL_FIELDS]].sel(time=np.datetime64(hour), **point).load()
                values = [float(p["geopotential_at_surface"]) / G0] + [float(p[v]) for v in SL_FIELDS]
                if not np.isfinite(values).all():
                    raise ValueError(f"Flight {flight}: non-finite surface field at {hour}")
                w.writerow([flight, utc.strftime("%Y-%m-%dT%H:%MZ"), hour.strftime("%Y-%m-%dT%H:00Z")]
                           + [round(v, 3) for v in values])
    return path


def update_flight_surface():
    manifest_path = os.path.join(OUT, "manifest.yaml")
    with open(manifest_path) as f:
        manifest = yaml.safe_load(f)
    used = {u["flight"] for u in manifest["extraction"]["flights_used"]}
    path = write_flight_surface(open_store(), [x for x in liftoffs()[0] if x[0] in used])
    write_manifest({
        **manifest,
        "extraction": {**manifest["extraction"], "flight_day_surface": FLIGHT_SURFACE_NOTE},
        "outputs": {**manifest["outputs"], os.path.basename(path): sha256(path)},
    })


def write_manifest(manifest):
    with open(os.path.join(OUT, "manifest.yaml"), "w") as f:
        yaml.safe_dump(manifest, f, allow_unicode=True, sort_keys=False, width=200)


def write_flight_days(ds):
    path = os.path.join(OUT, "flight_day_profiles.csv")
    flights, skipped = liftoffs()
    used = []
    with open(path, "w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["flight", "liftoff_utc", "valid_time_utc", "level_hPa", "zh_m", "t_K", "u_ms", "v_ms", "q_kgkg"])
        for flight, name, local, utc in flights:
            parts = [profile_rows(ds, flight, utc, h) for h in analysis_hours(utc)]
            if any(p is None for p in parts):
                skipped.append({"flight": flight, "reason": "ARCO store has no finite data for that hour"})
                continue
            for p in parts:
                w.writerows(p)
            used.append({"flight": flight, "file": f"data/reference/flights/{name}",
                         "liftoff_local": local.isoformat(), "liftoff_utc": utc.strftime("%Y-%m-%dT%H:%MZ")})
    return path, used, skipped


def main(raw_dir):
    os.makedirs(OUT, exist_ok=True)
    pl, pl_files = load(raw_dir, "pl")
    sl, sl_files = load(raw_dir, "sl")
    q, q_files = load(raw_dir, "q")
    pl = with_humidity(pl, q)
    outputs = [write_levels(pl), write_surface(sl)]
    ds = open_store()
    fpath, used, skipped = write_flight_days(ds)
    used_flights = {u["flight"] for u in used}
    outputs += [fpath, write_flight_surface(ds, [x for x in liftoffs()[0] if x[0] in used_flights])]
    manifest_path = os.path.join(os.path.dirname(os.path.abspath(raw_dir)), "manifest_arco.jsonl")
    raw = [json.loads(line) for line in open(manifest_path)]
    manifest = {
        "product": "ERA5 hourly data on pressure levels and single levels (Copernicus C3S / ECMWF)",
        "citation": "Hersbach, H. et al. (2020), The ERA5 global reanalysis, QJRMS 146, 1999-2049, doi:10.1002/qj.3803",
        "mirror": STORE,
        "mirror_citation": "Carver, R. W. and Merose, A. (2023), ARCO-ERA5: An Analysis-Ready Cloud-Optimized Reanalysis Dataset, 22nd Conf. on AI for Environmental Science, AMS",
        "version": "ARCO-ERA5 full_37-1h-0p25deg-chunk-1.zarr-v3 (0.25 deg, 37 pressure levels, hourly)",
        "licence": "Copernicus licence; attribution: 'Contains modified Copernicus Climate Change Service information'",
        "extraction": {
            "years": "2021-2025",
            "hours_utc": [0, 6, 12, 18],
            "download_box": {"north": 26.25, "south": 25.75, "west": -97.5, "east": -96.75},
            "grid_point": {"lat": SITE_LAT, "lon": SITE_LON - 360.0,
                           "reason": "nearest 0.25 deg grid point to Pad 1, 25.996097 N, -97.154706 (data/vehicle.yaml launch_site, FAA OE/AAA); 26.0 N is 0.4 km away, -97.25 is 9.5 km west (the -97.0 column is 15.5 km east, over the Gulf)"},
            "geopotential_height": f"zh = geopotential / {G0} (standard gravity)",
            "statistics": "per calendar month over 2021-2025; std with ddof=1; numpy linear percentiles",
            "flight_days": "the two hourly analyses that bracket each actual liftoff in data/reference/flights (CT = America/Chicago)",
            "specific_humidity": "q_kgkg, specific humidity (kg water vapour per kg moist air), last column of the flight-day profiles and last five columns of the monthly levels; ERA5 can hold tiny negative values in dry air, kept as they are",
            "flights_used": used,
            "flights_skipped": skipped,
            "script": "tools/era5_extract.py",
            "flight_day_surface": FLIGHT_SURFACE_NOTE,
        },
        "era5t_note": "ECMWF first releases recent months as preliminary ERA5T and replaces them in final ERA5 a few months later; the 2026 flight-day profiles (Flights 12-14) were read on the extraction date and may be ERA5T. Rerun the script to pick up the final values.",
        "extracted": dt.date.today().isoformat(),
        "check_against_cds": "Jan 2021, same box, ARCO vs CDS NetCDF: max |diff| wind 0.0025 m/s, T 0.001 K, geopotential 0.5 m2/s2, sp 0.44 Pa",
        "raw_files_used": {"pl": pl_files, "sl": sl_files, "q": q_files},
        "raw_inputs_not_in_git": [{k: r[k] for k in ("file", "sha256", "bytes")} for r in raw],
        "outputs": {os.path.basename(p): sha256(p) for p in outputs},
    }
    write_manifest(manifest)


if __name__ == "__main__":
    sys.exit(update_flight_surface() if sys.argv[1] == "--flight-surface" else main(sys.argv[1]))
