"""C105 / C98 (Duet D-86): flight-day radiosonde profiles from NOAA IGRA v2.2.

Usage:
  python3 -I tools/c105_flight_soundings.py --zip PATH           recompute and compare with the committed file
  python3 -I tools/c105_flight_soundings.py --zip PATH --write   recompute and overwrite it
  python3 -I tools/c105_flight_soundings.py --download DIR [--write]
                                                                fetch the zip from NCEI into DIR first

Standard library only. The raw soundings are not in git; this script and the
SHA-256 of each sounding's raw text (below and in the output) pin them.

Source: Durre, I. et al. (2016), Integrated Global Radiosonde Archive (IGRA),
Version 2 [station USM00072250 BROWNSVILLE/INT., TX, period-of-record file],
NOAA NCEI, doi:10.7289/V5X63K0Q; record format igra2-data-format.txt (IGRA
v2.2). Same file and URL as tools/c98_igra.py (D-09). NCEI rewrites the
period-of-record zip every day, so its SHA-256 is recorded only as read on
2026-12-18 (ZIP_SHA256_READ); what pins the data is the SHA-256 of each
selected sounding's raw text (header and level records, each line ending in
"\\n"), which does not change when later soundings are appended.

Which soundings (dispatch D-86):
  * Flights 7 - 14: the 00 or 12 UTC sounding nearest the liftoff time in UTC
    (where the station launched at another nominal hour that day and that
    sounding is nearer, that one, with the reason in `why`: Flight 14)
    (liftoff times as listed in data/reference/era5/manifest.yaml
    flights_used, from data/reference/flights/flight_NN.yaml). The truth
    atmosphere of these flights uses ERA5; the soundings are kept as an
    independent check of the ERA5 profile (different instrument, 9.5 km from
    the ERA5 grid point, release up to 1.5 h from liftoff).
  * Flight 15: no liftoff clock time (flight_15.yaml, 【無升空時刻】), so no
    nearest sounding can be chosen. Both soundings inside the launch day in
    Central Time (2026-11-13 CST = UTC-6, 06 UTC Nov 13 .. 06 UTC Nov 14) are
    kept: 12 UTC Nov 13 and 00 UTC Nov 14. The caller chooses; neither is a
    default.

Levels kept: every level record with pressure, geopotential height and
temperature all present and not removed by QA (not -9999 / -8888), in file
order, then sorted by height. Units: pressure Pa, geopotential height m
(IGRA "geopotential height", gpm), temperature K (tenths of degC + 273.15),
wind u, v m/s (meteorological direction, as in c98_igra.py) or null.
"""
import argparse
import hashlib
import io
import json
import math
import os
import sys
import urllib.request
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, 'data', 'reference', 'flight_day_soundings', 'soundings.json')
URL = 'https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/access/data-por/USM00072250-data.txt.zip'
ZIP_SHA256_READ = 'cc6f80a789bdb7f1789be4f5d6a8e2db8d6ca1c17efa8e57f9f08b8f927d7789'
READ_DATE = '2026-12-18'
KELVIN = 273.15
MISSING = {-9999, -8888}

# flight -> liftoff UTC (from data/reference/era5/manifest.yaml flights_used)
LIFTOFF = {
    7: (2025, 1, 16, 22, 37), 8: (2025, 3, 6, 23, 30), 9: (2025, 5, 27, 23, 36), 10: (2025, 8, 26, 23, 30),
    11: (2025, 10, 13, 23, 23), 12: (2026, 5, 22, 22, 30), 13: (2026, 7, 24, 22, 51), 14: (2026, 9, 28, 12, 48),
}
FLIGHT15 = [(2026, 11, 13, 12), (2026, 11, 14, 0)]

# Pins: SHA-256 of each selected sounding's raw text, filled from the run of 2026-12-18.
PINS = {
    '7 2025-01-17T00Z': '14c01cebd97ad984853c7787b841c3a74e27a542ad68b0638a25a792c5a1067c',
    '8 2025-03-07T00Z': '7f7ef6a3896f84d33f951d1625ef74e7ef93da43871bba013258f147ee94553a',
    '9 2025-05-28T00Z': 'c1d844f6805ba8330778f99b6f118141acb8976d1abc2f7567cbb70a0b317d1f',
    '10 2025-08-27T00Z': '2b70738e283f9892284e4efbccad3dd3d77a509ecf60522dcc69ef346df8d9c3',
    '11 2025-10-14T00Z': 'cea196beb28fd989364ff3b94e632a1f50237af3fc9b427760d26acb93023b25',
    '12 2026-05-23T00Z': '5b68f0f4ae428ac2daf31356d73ed972b363e82cca3f7dc14d59e5ec31ac85d2',
    '13 2026-07-25T00Z': '5bf3d625663e92c732203b504752dbf8dca351f44b04b36eef7dce9e9f8679e9',
    '14 2026-09-28T18Z': '3047bb28e127b0cb26fa82d27828aec547375023eaa3cd0b59e1252938d696db',
    '15 2026-11-13T12Z': 'f21bb82d806d46030ebf002f0ce6c184128837f224159861aea00af3c7a76911',
    '15 2026-11-14T00Z': 'aceaa8286c672bd68adc4398b3758f4b6723ee84e1e2cfdfff68f62b1702b05a',
}


def field(line, a, b):
    return line[a - 1:b]


def ival(s):
    s = s.strip()
    return int(s) if s else -9999


def soundings(text):
    lines = text.split('\n')
    i = 0
    while i < len(lines):
        h = lines[i]
        if not h.startswith('#'):
            i += 1
            continue
        n = ival(field(h, 33, 36))
        yield h, lines[i + 1:i + 1 + n]
        i += 1 + n


def minutes(y, mo, d, h, mi=0):
    # days since 2000-01-01 (proleptic Gregorian), then minutes
    def leap(y):
        return (y % 4 == 0 and y % 100 != 0) or y % 400 == 0
    cum = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334]
    days = sum(366 if leap(x) else 365 for x in range(2000, y)) + cum[mo - 1] + d - 1 + (1 if mo > 2 and leap(y) else 0)
    return days * 1440 + h * 60 + mi


def levels(lines):
    out = []
    for ln in lines:
        p, z, t = ival(field(ln, 10, 15)), ival(field(ln, 17, 21)), ival(field(ln, 23, 27))
        if p in MISSING or z in MISSING or t in MISSING:
            continue
        wd, ws = ival(field(ln, 41, 45)), ival(field(ln, 47, 51))
        u = v = None
        if wd not in MISSING and ws not in MISSING:
            s, d = ws / 10.0, math.radians(wd)
            u, v = round(-s * math.sin(d), 6), round(-s * math.cos(d), 6)
        out.append({'p_pa': p, 'zh_m': z, 't_k': round(t / 10.0 + KELVIN, 2), 'u_ms': u, 'v_ms': v})
    out.sort(key=lambda r: r['zh_m'])
    return out


def build(text):
    by_time = {}
    for h, lines in soundings(text):
        if field(h, 2, 12).strip() != 'USM00072250':
            continue
        key = (ival(field(h, 14, 17)), ival(field(h, 19, 20)), ival(field(h, 22, 23)), ival(field(h, 25, 26)))
        if key[0] < 2025:
            continue
        by_time[key] = (h, lines)
    chosen = []
    for f, lt in LIFTOFF.items():
        tl = minutes(*lt)
        best = min((k for k in by_time if k[3] in (0, 12)), key=lambda k: abs(minutes(*k) - tl))
        why = f'nearest nominal 00/12 UTC sounding to liftoff {lt[0]:04d}-{lt[1]:02d}-{lt[2]:02d}T{lt[3]:02d}:{lt[4]:02d}Z ({(minutes(*best) - tl):+d} min)'
        near = min(by_time, key=lambda k: abs(minutes(*k) - tl))
        if abs(minutes(*near) - tl) < abs(minutes(*best) - tl):
            # The station launched at another nominal hour that day (late
            # September 2026: 18 UTC instead of 12 UTC); take the nearest
            # sounding that exists and say so.
            best = near
            why = f'nearest sounding to liftoff {lt[0]:04d}-{lt[1]:02d}-{lt[2]:02d}T{lt[3]:02d}:{lt[4]:02d}Z ({(minutes(*best) - tl):+d} min); no 12 UTC sounding that day, the station launched at {near[3]:02d} UTC'
        chosen.append((f, best, why, None))
    for k in FLIGHT15:
        if k not in by_time:
            raise SystemExit(f'Flight 15 sounding {k} not in the file')
        chosen.append((15, k, 'Flight 15 has no liftoff clock time; one of the two soundings inside the CT launch day', '【無升空時刻】'))
    out = []
    for f, k, why, flag in chosen:
        h, lines = by_time[k]
        raw = ''.join(x + '\n' for x in [h] + lines)
        sha = hashlib.sha256(raw.encode()).hexdigest()
        lv = levels(lines)
        out.append({
            'flight': f,
            'nominal_utc': f'{k[0]:04d}-{k[1]:02d}-{k[2]:02d}T{k[3]:02d}Z',
            'release_hhmm_utc': field(h, 28, 31).strip(),
            'why': why,
            'flag': flag,
            'raw_sha256': sha,
            'n_levels_kept': len(lv),
            'levels': lv,
        })
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--zip')
    ap.add_argument('--download')
    ap.add_argument('--write', action='store_true')
    a = ap.parse_args()
    path = a.zip
    if a.download:
        os.makedirs(a.download, exist_ok=True)
        path = os.path.join(a.download, 'USM00072250-data.txt.zip')
        urllib.request.urlretrieve(URL, path)
    if not path:
        ap.error('--zip or --download')
    z = zipfile.ZipFile(path)
    text = z.read('USM00072250-data.txt').decode('ascii')
    snd = build(text)
    for s in snd:
        key = (s['flight'], s['nominal_utc'])
        pin = PINS.get(f'{key[0]} {key[1]}')
        if pin is not None and pin != s['raw_sha256']:
            print(f'sounding {key} changed at NCEI: {s["raw_sha256"]} vs pinned {pin}', file=sys.stderr)
            sys.exit(2)
    doc = {
        'source': {
            'title': 'Integrated Global Radiosonde Archive (IGRA), Version 2, station USM00072250 (BROWNSVILLE/INT., TX), period-of-record file',
            'citation': 'Durre, I. et al. (2016), NOAA NCEI, doi:10.7289/V5X63K0Q',
            'url': URL,
            'zip_sha256_as_read': ZIP_SHA256_READ,
            'read': READ_DATE,
            'format': 'igra2-data-format.txt (IGRA v2.2)',
            'station': {'lat': 25.9167, 'lon': -97.4192, 'elev_m': 7.1, 'source': 'NCEI igra2-station-list.txt, as in data/atmosphere/starbase/README.md'},
        },
        'script': 'tools/c105_flight_soundings.py',
        'level_rule': 'level records with pressure, geopotential height and temperature all present (not -9999/-8888), sorted by height',
        'soundings': snd,
    }
    new = json.dumps(doc, indent=1, ensure_ascii=False) + '\n'
    if a.write:
        open(OUT, 'w').write(new)
        print(f'wrote {OUT}')
        return
    old = open(OUT).read()
    if old != new:
        print('differs from the committed file', file=sys.stderr)
        sys.exit(1)
    print('ok: matches the committed file')


if __name__ == '__main__':
    main()
