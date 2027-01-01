"""C98: wind, height and temperature of the top 18 ERA5 model levels (about 41 to 77 km)
at the launch-site grid point (ruling 151, section 3).

Source: ARCO-ERA5, gs://gcp-public-data-arco-era5/ar/model-level-1h-0p25deg.zarr-v1,
read without an account. One file of the store is one hour of one field: 18 levels of the
whole globe, about 50 MB, compressed in blocks that can each be opened alone. Only the
blocks that hold the grid point are read, so no global field is fetched or kept.

Usage (numpy and numcodecs; the month and flight steps read the network):
  python -I tools/c98_era5_model_levels.py --check              made-up files, no network
  python -I tools/c98_era5_model_levels.py whole YYYY-MM-DDTHH  one file whole against its blocks
  python -I tools/c98_era5_model_levels.py month YYYY-MM OUT    every 00, 06, 12, 18 UTC of a month
  python -I tools/c98_era5_model_levels.py flights OUT          the hours of flight_day_profiles.csv
OUT is a JSON file, one row per hour.
"""
import concurrent.futures
import csv
import datetime as dt
import hashlib
import json
import pathlib
import struct
import sys
import time
import urllib.error
import urllib.request

import numcodecs
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[1]
STORE = "https://storage.googleapis.com/gcp-public-data-arco-era5/ar/model-level-1h-0p25deg.zarr-v1/"
FIELDS = {"u_ms": "u_component_of_wind", "v_ms": "v_component_of_wind", "z_m2s2": "geopotential", "t_K": "temperature"}
LAYOUT = {"chunks": [1, 18, 721, 1440], "dtype": "<f4", "order": "C", "zarr_format": 2, "filters": None}
SHAPE = (18, 721, 1440)
SITE = (26.0, 262.75)
EPOCH = dt.datetime(1900, 1, 1)
HOURS = (0, 6, 12, 18)
HEADER = struct.Struct("<BBBBIII")
FIRST_READ = 4096
AT_ONCE = 16
TRIES = 6
MEMCPY = 0x2


def fetch(path, start=None, stop=None):
    """Bytes start to stop of a file of the store, and the generation that the store gives it."""
    headers = {} if start is None else {"Range": f"bytes={start}-{stop - 1}"}
    for attempt in range(TRIES):
        try:
            with urllib.request.urlopen(urllib.request.Request(STORE + path, headers=headers), timeout=60) as answer:
                data = answer.read()
                if start is not None and (answer.status != 206 or len(data) > stop - start):
                    raise SystemExit(f"{path}: the store did not give the part that was asked for")
                return data, answer.headers.get("x-goog-generation")
        except (urllib.error.URLError, TimeoutError, ConnectionError) as e:
            if isinstance(e, urllib.error.HTTPError) and e.code < 500 and e.code != 429 or attempt == TRIES - 1:
                raise
            time.sleep(2.0 ** attempt)
    raise AssertionError


def one_block(head, body, size):
    """A block of a Blosc buffer, opened as a buffer of its own."""
    version, lz, flags, width, *_ = HEADER.unpack(head)
    alone = HEADER.pack(version, lz, flags, width, size, size, HEADER.size + 4 + len(body)) + struct.pack("<i", HEADER.size + 4) + body
    return numcodecs.blosc.decompress(alone)


def point(read, places):
    """Values at `places` (positions in the whole field) of a compressed file; `read(a, b)` gives its bytes."""
    first = read(0, FIRST_READ)
    _, _, flags, width, size, block, packed = HEADER.unpack(first[:HEADER.size])
    count = -(-size // block)
    table = HEADER.size + 4 * count
    if width != 4 or size != 4 * int(np.prod(SHAPE)) or flags & MEMCPY or table > FIRST_READ or len(first) != FIRST_READ:
        raise SystemExit("the file is not packed as expected")
    starts = np.frombuffer(first[HEADER.size:table], "<i4")
    stops = dict(zip(sorted(starts.tolist()), [*sorted(starts.tolist())[1:], packed]))
    out, opened = [], {}
    for place in places:
        k, inside = divmod(4 * place, block)
        if k == count - 1 and size % block:
            raise SystemExit("the last block is packed in another way")
        if k not in opened:
            start = int(starts[k])
            opened[k] = one_block(first[:HEADER.size], read(start, stops[start]), block)
        out.append(float(np.frombuffer(opened[k], "<f4", 1, inside)[0]))
    return out


def grid():
    """Row and column of the site, and the pressures of the faces of the layers, after checking that the store is laid out as this tool expects."""
    meta = json.loads(fetch(".zmetadata")[0])["metadata"]
    for name in FIELDS.values():
        a = meta[f"{name}/.zarray"]
        if any(a[k] != v for k, v in LAYOUT.items()) or a["compressor"]["id"] != "blosc" or meta[f"{name}/.zattrs"]["_ARRAY_DIMENSIONS"] != ["time", "hybrid", "latitude", "longitude"]:
            raise SystemExit(f"{name} is laid out in another way")
    if meta["time/.zattrs"]["units"] != "hours since 1900-01-01 00:00:00":
        raise SystemExit("time has another unit")
    axis = lambda name, kind: np.frombuffer(numcodecs.blosc.decompress(fetch(f"{name}/0")[0]), kind)
    if not np.array_equal(axis("time", "<i8")[:1000], np.arange(1000)) or not np.array_equal(axis("hybrid", "<f4"), np.arange(1, 138)):
        raise SystemExit("time or levels are numbered in another way")
    half = meta["temperature/.zattrs"]["GRIB_pv"]
    a, b = half[:len(half) // 2], half[len(half) // 2:]
    if len(a) != 138 or any(b[:SHAPE[0] + 1]):
        raise SystemExit("the top levels are not at fixed pressures")
    row, column = (np.flatnonzero(axis(name, "<f4") == wanted) for name, wanted in zip(("latitude", "longitude"), SITE))
    if len(row) != 1 or len(column) != 1:
        raise SystemExit("the site is not one point of the grid")
    return int(row[0]), int(column[0]), {**json.loads(fetch(".zattrs")[0]), "faces": a[:SHAPE[0] + 1]}


def places_of(row, column):
    return [(level * SHAPE[1] + row) * SHAPE[2] + column for level in range(SHAPE[0])]


def hour(when, places):
    out, files = {"valid_time_utc": when.strftime("%Y-%m-%dT%H:%MZ")}, []
    for name, field in FIELDS.items():
        path = f"{field}/{int((when - EPOCH).total_seconds()) // 3600}.0.0.0"
        generations = set()

        def read(a, b, path=path, generations=generations):
            data, generation = fetch(path, a, b)
            generations.add(generation)
            return data

        values = point(read, places)
        if len(generations) != 1 or not np.isfinite(values).all():
            raise SystemExit(f"{path}: a value is missing or the file changed while it was read")
        out[name] = [float(f"{v:.9g}") for v in values]
        files.append(f"{path} {generations.pop()}")
    return out, files


def extract(hours, out_path):
    begun = time.monotonic()
    row, column, store = grid()
    if max(hours).strftime("%Y-%m-%d") > store["valid_time_stop"]:
        raise SystemExit(f"the final analysis ends on {store['valid_time_stop']}")
    with concurrent.futures.ThreadPoolExecutor(AT_ONCE) as pool:
        done = list(pool.map(lambda h: hour(h, places_of(row, column)), hours))
    files = "".join(f"{f}\n" for _, part in done for f in part)
    out = {"store": STORE, "store_attributes": {k: v for k, v in store.items() if k != "faces"}, "grid_point": {"lat": SITE[0], "lon": SITE[1] - 360.0}, "levels": [1, SHAPE[0]], "face_pressure_pa": store["faces"],
           "tool_sha256": hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(),
           "files": files.count("\n"), "files_sha256": hashlib.sha256(files.encode()).hexdigest(), "files_note": "SHA-256 of one line per file: name and generation in the store",
           "rows": [r for r, _ in done]}
    with pathlib.Path(out_path).open("x") as f:
        json.dump(out, f)
    print(f"{len(hours)} hours, {files.count(chr(10))} files, {time.monotonic() - begun:.0f} s")


def month_hours(text):
    first = dt.datetime.strptime(text, "%Y-%m")
    after = (first + dt.timedelta(days=32)).replace(day=1)
    return [first + dt.timedelta(days=d, hours=h) for d in range((after - first).days) for h in HOURS]


def flight_hours():
    with (ROOT / "data/reference/era5/flight_day_profiles.csv").open() as f:
        return sorted({dt.datetime.strptime(r["valid_time_utc"], "%Y-%m-%dT%H:%MZ") for r in csv.DictReader(f)})


def whole(text):
    """Every field of one hour: the values from the blocks are those of the whole file."""
    when = dt.datetime.strptime(text, "%Y-%m-%dT%H")
    row, column, _ = grid()
    found, _ = hour(when, places_of(row, column))
    for name, field in FIELDS.items():
        data = np.frombuffer(numcodecs.blosc.decompress(fetch(f"{field}/{int((when - EPOCH).total_seconds()) // 3600}.0.0.0")[0]), "<f4").reshape(SHAPE)
        if not np.array_equal(data[:, row, column], np.array(found[name], "<f4")):
            raise SystemExit(f"{field}: the blocks give other values than the whole file")
    print("ok: the blocks give the values of the whole files")


def check():
    """A made-up file packed like those of the store: the points come out, and damage is refused."""
    values = np.cumsum(np.random.default_rng(98).normal(size=int(np.prod(SHAPE)))).astype("<f4")
    packed = numcodecs.Blosc(cname="lz4", clevel=5, shuffle=1).encode(values)
    places = places_of(256, 1051)
    asked = []

    def read(a, b):
        asked.append(b - a)
        return packed[a:b]

    assert point(read, places) == [float(values[p]) for p in places]
    assert sum(asked) < len(packed) / 4, "nearly the whole file was read"
    assert point(read, [p + 1 for p in places]) != [float(values[p]) for p in places]
    for broken in (packed[:3] + b"\x08" + packed[4:], packed[:4] + b"\x00" * 4 + packed[8:], packed[:100]):
        try:
            point(lambda a, b, broken=broken: broken[a:b], places)
        except SystemExit:
            continue
        raise AssertionError("a damaged file was taken")
    hours = month_hours("2024-02")
    assert (len(hours), hours[0].hour, hours[-1]) == (29 * 4, 0, dt.datetime(2024, 2, 29, 18))
    assert len(flight_hours()) == 16 and max(flight_hours()) == dt.datetime(2026, 9, 28, 13)
    print("ok")


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["--check"]:
            check()
        case ["whole", when]:
            whole(when)
        case ["month", text, out]:
            extract(month_hours(text), out)
        case ["flights", out]:
            extract(flight_hours(), out)
        case _:
            raise SystemExit(__doc__)
