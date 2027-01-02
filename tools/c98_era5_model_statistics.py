"""C98: the files of tools/c98_era5_model_levels.py to the tables in data/reference/era5/
(ruling 151, section 3).

Usage: python -I tools/c98_era5_model_statistics.py flights FLIGHTS_JSON
       python -I tools/c98_era5_model_statistics.py months FOLDER RAW_DIR
FOLDER: the sixty files era5_ml_YYYY-MM.json. RAW_DIR: the monthly pressure-level files
(not in git), to compare every hour at 1 hPa. `flights` needs the standard library only,
`months` also netCDF4.
Output: flight_day_model_levels.csv and data/reports/c98_era5_model_levels_flights.json; or climatology_monthly_model_levels.csv and
data/reports/c98_era5_model_levels.json.
"""
import csv
import datetime as dt
import hashlib
import json
import math
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
FOLDER = ROOT / "data" / "reference" / "era5"
G0, R_DRY = 9.80665, 287.06
LEVELS = range(18)
SHARES = (5, 50, 95)
MONTHS = [f"{y}-{m:02d}" for y in range(2021, 2026) for m in range(1, 13)]
ONE_HPA = 100.0


def sha(data):
    return hashlib.sha256(data).hexdigest()


def middle(faces, k):
    return 0.5 * (faces[k] + faces[k + 1])


def at_pressure(row, field, faces, p):
    """Linear in ln p between the middles of the layers."""
    k = next(k for k in LEVELS[:-1] if middle(faces, k) <= p <= middle(faces, k + 1))
    share = math.log(p / middle(faces, k)) / math.log(middle(faces, k + 1) / middle(faces, k))
    return row[field][k] + share * (row[field][k + 1] - row[field][k])


def above_lower_face(faces, k):
    """Height of a level above the lower face of its layer over R T (IFS documentation, part III, eq. 2.23)."""
    return math.log(2.0) if k == 0 else 1.0 - faces[k] / (faces[k + 1] - faces[k]) * math.log(faces[k + 1] / faces[k])


def hydrostatic(row, faces):
    """The largest relative difference of a thickness between levels from the one of the temperatures."""
    worst = 0.0
    for k in LEVELS[:-1]:
        low = k + 1
        fits = R_DRY * (above_lower_face(faces, k) * row["t_K"][k] + (math.log(faces[low + 1] / faces[low]) - above_lower_face(faces, low)) * row["t_K"][low])
        worst = max(worst, abs((row["z_m2s2"][k] - row["z_m2s2"][low]) / fits - 1.0))
    return worst


def numbers(values):
    n, x = len(values), sorted(values)
    mean = math.fsum(x) / n
    at = [p / 100.0 * (n - 1) for p in SHARES]
    return [mean, math.sqrt(math.fsum((v - mean) ** 2 for v in x) / (n - 1)), *(x[int(a)] + (a - int(a)) * (x[min(int(a) + 1, n - 1)] - x[int(a)]) for a in at)]


def write(name, header, rows):
    with (FOLDER / name).open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(header)
        w.writerows(rows)


def flights(path):
    raw = pathlib.Path(path).read_bytes()
    data = json.loads(raw)
    faces, by_hour = data["face_pressure_pa"], {r["valid_time_utc"]: r for r in data["rows"]}
    with (FOLDER / "flight_day_profiles.csv").open() as f:
        wanted = list(dict.fromkeys((r["flight"], r["liftoff_utc"], r["valid_time_utc"]) for r in csv.DictReader(f)))
    rows = [[*key, k + 1, f"{middle(faces, k):.4f}", f"{r['z_m2s2'][k] / G0:.2f}", f"{r['t_K'][k]:.3f}", f"{r['u_ms'][k]:.3f}", f"{r['v_ms'][k]:.3f}"]
            for key in wanted for r in [by_hour[key[2]]] for k in reversed(LEVELS)]
    write("flight_day_model_levels.csv", ["flight", "liftoff_utc", "valid_time_utc", "model_level", "p_Pa", "zh_m", "t_K", "u_ms", "v_ms"], rows)
    report = {
        "what": "C98 (ruling 151): the top 18 ERA5 model levels at the launch site at the two hours around each lift-off of Flights 7 to 14",
        "provenance": {"kind": "generated", "generator": "tools/c98_era5_model_statistics.py"},
        "store": data["store"], "store_attributes": data["store_attributes"], "grid_point": data["grid_point"], "extraction_tool_sha256": data["tool_sha256"],
        "face_pressure_pa": faces, "hours": len(data["rows"]), "input_sha256": sha(raw),
        "files": data["files"], "files_sha256": data["files_sha256"], "files_note": data["files_note"],
        "table_sha256": sha((FOLDER / "flight_day_model_levels.csv").read_bytes()),
        "largest_hydrostatic_difference": round(max(hydrostatic(r, faces) for r in data["rows"]), 8),
    }
    (ROOT / "data/reports/c98_era5_model_levels_flights.json").write_text(json.dumps(report, ensure_ascii=False, indent=1) + "\n")
    print(len(rows), "rows", report["largest_hydrostatic_difference"])


def one_hpa(raw, month):
    """{time: (u, v, geopotential)} of the pressure level 1 hPa."""
    import netCDF4
    with netCDF4.Dataset(raw / f"pl_{month.replace('-', '')}.nc") as d:
        i, j, k = [float(x) for x in d["latitude"][:]].index(26.0), [float(x) for x in d["longitude"][:]].index(262.75), [int(x) for x in d["level"][:]].index(1)
        times = [(dt.datetime(1900, 1, 1) + dt.timedelta(hours=int(t))).strftime("%Y-%m-%dT%H:%MZ") for t in d["time"][:]]
        fields = [d[n][:, k, i, j].tolist() for n in ("u_component_of_wind", "v_component_of_wind", "geopotential")]
    return dict(zip(times, zip(*fields)))


def months(folder, raw):
    files = {m: (pathlib.Path(folder) / f"era5_ml_{m}.json").read_bytes() for m in MONTHS}
    data = {m: json.loads(b) for m, b in files.items()}
    same = lambda key: {json.dumps(d[key]) for d in data.values()}
    if any(len(same(k)) != 1 for k in ("tool_sha256", "store_attributes", "face_pressure_pa", "grid_point")):
        raise SystemExit("the months were not read with the same tool from the same store")
    first = data[MONTHS[0]]
    faces = first["face_pressure_pa"]
    worst, falling, off = {"u_ms": [0.0, None], "v_ms": [0.0, None], "zh_m": [0.0, None]}, 0, 0.0
    for m, d in data.items():
        there = one_hpa(pathlib.Path(raw), m)
        if [r["valid_time_utc"] for r in d["rows"]] != list(there):
            raise SystemExit(f"{m}: not the hours of the pressure levels")
        for r in d["rows"]:
            u, v, z = there[r["valid_time_utc"]]
            for name, gap in (("u_ms", at_pressure(r, "u_ms", faces, ONE_HPA) - u), ("v_ms", at_pressure(r, "v_ms", faces, ONE_HPA) - v), ("zh_m", (at_pressure(r, "z_m2s2", faces, ONE_HPA) - z) / G0)):
                worst[name] = max(worst[name], [abs(gap), r["valid_time_utc"]], key=lambda x: x[0])
            falling += any(a <= b for a, b in zip(r["z_m2s2"], r["z_m2s2"][1:]))
            off = max(off, hydrostatic(r, faces))
    rows = []
    for month in range(1, 13):
        some = [r for m, d in data.items() if int(m[5:]) == month for r in d["rows"]]
        for k in reversed(LEVELS):
            zh = numbers([r["z_m2s2"][k] / G0 for r in some])
            rows.append([month, k + 1, f"{middle(faces, k):.4f}", len(some), *(f"{x:.2f}" for x in zh[:2]), *(f"{x:.4f}" for name in ("t_K", "u_ms", "v_ms") for x in numbers([r[name][k] for r in some]))])
    names = [f"{n}_{s}" for n in ("t_K", "u_ms", "v_ms") for s in ("mean", "std", *(f"p{p:02d}" for p in SHARES))]
    write("climatology_monthly_model_levels.csv", ["month", "model_level", "p_Pa", "n", "zh_mean_m", "zh_std_m", *names], rows)
    report = {
        "what": "C98 (ruling 151): the top 18 ERA5 model levels at the launch site, 2021-2025, every hour compared with the pressure level 1 hPa",
        "provenance": {"kind": "generated", "generator": "tools/c98_era5_model_statistics.py"},
        "store": first["store"], "store_attributes": first["store_attributes"], "extraction_tool_sha256": first["tool_sha256"],
        "face_pressure_pa": faces, "hours": sum(len(d["rows"]) for d in data.values()),
        "months": {m: {"sha256": sha(b), "files": data[m]["files"], "files_sha256": data[m]["files_sha256"]} for m, b in files.items()},
        "table_sha256": sha((FOLDER / "climatology_monthly_model_levels.csv").read_bytes()),
        "largest_difference_at_1_hpa": {k: {"value": round(v, 4), "hour": t} for k, (v, t) in worst.items()},
        "hours_with_heights_out_of_order": falling, "largest_hydrostatic_difference": round(off, 6),
    }
    (ROOT / "data/reports/c98_era5_model_levels.json").write_text(json.dumps(report, ensure_ascii=False, indent=1) + "\n")
    print({k: report[k] for k in ("hours", "largest_difference_at_1_hpa", "hours_with_heights_out_of_order", "largest_hydrostatic_difference")})


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["flights", path]:
            flights(path)
        case ["months", folder, raw]:
            months(folder, raw)
        case _:
            raise SystemExit(__doc__)
