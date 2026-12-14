"""C126 (Duet D-48): sea-state statistics off Starbase from NOAA NDBC buoy 42020.

For the appearance of the sea surface only (SPEC C126 note (e)): nothing
here is a physics input to the flight model.

Usage:
  python3 -I tools/c126_ndbc_sea_state.py --dir DIR          recompute and compare with the committed file
  python3 -I tools/c126_ndbc_sea_state.py --dir DIR --write  recompute and overwrite the committed file
  python3 -I tools/c126_ndbc_sea_state.py --download DIR [--write]
                                                             fetch the pinned files into DIR first

Standard library only, so it runs without tools/.venv. The raw files are not
committed; every one is pinned below by URL, SHA-256 and size, and the tool
stops (exit 2) if a file differs from its pin.

Source: NOAA National Data Buoy Center (NDBC), historical standard
meteorological data ("stdmet"), station 42020 (3-m discus buoy, "CORPUS
CHRISTI, TX - 60NM SSE of Corpus Christi, TX"), annual files 1990-2025, and
station 42045 (TABS buoy K), annual files 2004-2021, all downloaded
2026-12-14 from https://www.ndbc.noaa.gov/data/historical/stdmet/ (the
target of the "Historical Data" links on the station pages). NDBC gives no
version number for these files; the version used is the one fixed by the
SHA-256 pins. "Historical files have gone through post-processing analysis
and represent the data sent to the archive centers" (NDBC, Measurement
Descriptions and Units, https://www.ndbc.noaa.gov/faq/measdes.shtml, read
2026-12-14). Terms of use: see data/reference/sea_state/README.md.

Variables (NDBC, Measurement Descriptions and Units, same page):
  WVHT  significant wave height [m];
  DPD   dominant wave period [s], "the period with the maximum wave energy";
  MWD   "the direction from which the waves at the dominant period (DPD)
        are coming", degrees from true north, clockwise.
  Missing values in the historical files are runs of 9s (99.00 for WVHT
  and DPD, 999 for MWD; same page). NDBC computes WVHT = 4 sqrt(m0) and
  DPD = 1 / f_p from the nondirectional spectrum (NDBC FAQ "How are
  significant wave height, dominant period, ... calculated?",
  https://www.ndbc.noaa.gov/faq/wavecalc.shtml, and NDBC Technical Document
  03-01, Earle 2003, https://www.ndbc.noaa.gov/wavemeas.pdf).

Rules (fixed 2026-12-14 before any statistic was computed; README):
  * station: the nearest NDBC station to the Starbase pad with at least
    MIN_COMPLETE_YEARS complete years in the NDBC historical stdmet archive;
  * hourly record: within each clock hour (UTC), the first line in file order
    whose WVHT, DPD and MWD are all valid; one record per hour, also in the
    files with 10-minute lines;
  * complete year: hourly records in at least COMPLETE_FRACTION of the hours
    of the calendar year, counted for WVHT, DPD and MWD separately;
  * statistics: all hourly records (joint WVHT, DPD, MWD) of the complete
    years only, all months together and each calendar month;
  * added after the first run: a line with DPD = 0 has no valid wave values
    (see parse()).

Definitions:
  * percentiles: linear interpolation between order statistics,
    h = (n - 1) p (Hyndman & Fan 1996, type 7), as tools/c98_igra.py;
  * standard deviation: sample (n - 1);
  * direction sectors: sector k (0..15) is centred on 22.5 k degrees from
    north, the direction the waves come from; MWD 360 counts as 0;
  * histograms are kept exactly, in the file's own resolution (WVHT in cm,
    DPD in 0.01 s, MWD in whole degrees), so that every statistic can be
    recomputed from the committed file without the raw data.
"""
import argparse
import calendar
import gzip
import hashlib
import json
import math
import os
import sys
import urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, 'data', 'reference', 'sea_state', 'ndbc_42020_stats.json')

STATION = '42020'
BASE_URL = 'https://www.ndbc.noaa.gov/data/historical/stdmet/'
DOWNLOADED = '2026-12-14'
COMPLETE_FRACTION = 0.75
MIN_COMPLETE_YEARS = 10
MISSING = {'WVHT': 99.0, 'DPD': 99.0, 'MWD': 999.0}
PERCENTILES = [0.05, 0.25, 0.5, 0.75, 0.95, 0.99]
TOLERANCE = 1e-9

# (station, year): (SHA-256, bytes) of the gzip file as downloaded 2026-12-14.
PINS = {
    ('42020', 1990): ('5a151df58dce2d0cc90b3c5b78a98e3ce00a50e1834bcd101f69cc06bed1299a', 67808),
    ('42020', 1991): ('cfb7e64d95ea416264785b249a987d75ec961aec6bd2cd8843567974648b1bb6', 91277),
    ('42020', 1992): ('4ad9e8668416fe5e8133ed8b7d8d82987e98a906aeefe2042a06507433313eda', 129513),
    ('42020', 1993): ('0987eea9a9bda9ac957aeab89c26ba383c47048b06fa20c00d77e88440a38414', 78956),
    ('42020', 1994): ('14d18cec37dbb1d8b7cc24b200ef1fe1dbbd77f7867f75453b82d225cdc9b9c9', 127798),
    ('42020', 1995): ('885a0d0cd851ce763a5d20e53430621bd7ee51d0045db299cf53866e9d11b911', 124606),
    ('42020', 1996): ('b19491edbc08093071fdc9d3e282b02ef4f8672e9e29c6b5a194291500b768d0', 139288),
    ('42020', 1997): ('744fd92f1e9e4aaba739b56bacb6c754ca16a19cd37c473d372d86c6b64d6376', 33934),
    ('42020', 1998): ('72c640cf48e926aba2fb5771fb1035ecb2e62318e276252a3e5a50160df6e28c', 144462),
    ('42020', 1999): ('52fdb70f4ec411a167a92969b967be7dd1dd77bfe2cc656636699a0fd074ae9a', 132895),
    ('42020', 2000): ('d07439d095e26814e371c98ad34db00f831b82f2cddf7170c4183b4457ef1834', 96645),
    ('42020', 2001): ('72c3caedb3a14b092f37c2e50e62bd92a3472116b29f61c011cb4afc199d1459', 169625),
    ('42020', 2002): ('b385cf410ca77d4b87013a8ac6edac5e5e6e0d4f11fb8ab64f5b2e00358fbb97', 165790),
    ('42020', 2003): ('5f76f4876c02470ecfd83574b63eab24086e47fe094b9d8b89497b3bf6741ca4', 173287),
    ('42020', 2004): ('1d352d31c17f2915288909db47f4d60adbdcf983a6f520152ae9db413c55b3b5', 164925),
    ('42020', 2005): ('f72c404633024d0fd751b31748240e326698a963091e069bce9025f3521f3af5', 165710),
    ('42020', 2006): ('08aadf1bf3567f98ddc3c55b146c56ccdbfddb6bb671fa703851e715a7136298', 173444),
    ('42020', 2007): ('25ff419d32c6725088f3ab00e29ca199f37be46068f757540b0397efa8991d5a', 125813),
    ('42020', 2008): ('bb661fde47aa340a5a57887814616e323d8fc7fe6afc5a35dd47a2ecc1adb6d4', 175906),
    ('42020', 2009): ('8704ef7b3442cfa64a41d4e8c083aa8b045579f0761f3f7c8d1c8ed783784e07', 174366),
    ('42020', 2010): ('2c2cbac6ac9d0324a568f0ae9f73add850db46366c42bf63f334352c8b0b7ca4', 165969),
    ('42020', 2011): ('5f369a4b96b0128d92efa8c750f7f11c4a21ddfc503da85d45dac2d59ea0c1df', 175450),
    ('42020', 2012): ('5d5f5054b458fff1b62225dcd72c7950ab7aa571259fc86b82a23fb3a471784b', 175728),
    ('42020', 2013): ('ce7799d84fea245f07fff73ee367d2c880141a5ff4c5b145a681afffa257cae8', 175034),
    ('42020', 2014): ('af4e286e6c808543df9ba5e7bf8763a903873be130186ee9e177971b75fd260e', 172206),
    ('42020', 2015): ('b32a3ae4c377439e9efeca8d954aadc4184530d7c7ddb83e6986fc29a268a5bb', 174983),
    ('42020', 2016): ('04d11e8fbd1e465d5fd66273b8b15c116cb14abf8055a33b6696f812daf21d03', 169520),
    ('42020', 2017): ('7a997fdb07bb4d995b0616db8b5abc84c65e8236151078a9e2bcf145d6c07f46', 130544),
    ('42020', 2018): ('d43ddbcbcef7fa0f8dbf56de710a79b5302645e47099ee75a19d8596e15c5e4b', 436550),
    ('42020', 2019): ('471f6915e16aa882812946a805fca12813e8ab7fcb2e9ef1ba79d7542fe32512', 675141),
    ('42020', 2020): ('3375fa302ccade3e87b45466f46cb5c989bde84f0b087adba0b5f351cd011912', 419656),
    ('42020', 2021): ('b51b09a9f1c8e3e83691191a1a321bdc4505ff2cf3690d183e179ad0e2e2fd3f', 299088),
    ('42020', 2022): ('63326c4037c79165b9503a307e83387a8c17de7b28006bf94da44694d25ec86d', 702596),
    ('42020', 2023): ('3b202ff0c77f380d490a44a422c7e7449b9834e88b7ebffd7d6dd7c87c8666d6', 566821),
    ('42020', 2024): ('5efde57140578b3db9092d095180287f70ed54d8746ce52951d4216aea1a3e33', 468549),
    ('42020', 2025): ('66540ed5757e222827f57b95c820b091b114b881d59254be2e6bb3772133ac6d', 671009),
    ('42045', 2004): ('9ecfbc9a9f9785118513f2a425e061177ba8a643b3dabb426c8d65d9320f6702', 49293),
    ('42045', 2005): ('8f279affbe31b28c8f8bf55a6fef406d6dab306ee744ff649be727ae0f357b55', 83411),
    ('42045', 2006): ('5019521bca01ffc53e9a9eed8acf076bc770ce3080b67ab740a545a494afe8d1', 89145),
    ('42045', 2007): ('d95d22b09c8de30c4dda1394a0d34ffa5f55c5a8309adcbe2e492e92c115b436', 122863),
    ('42045', 2008): ('2bc9c7f2c7bf8ad0dc4066171bf4598ce331bea24655b435c3fba6633ae0ef76', 122074),
    ('42045', 2009): ('a6728acb240f1167575059893b5e1364a88beeb0e11be0cf75db3ef283d7c3ce', 218571),
    ('42045', 2010): ('8ece931b543436aded7d1bbc40efb12bb0033d07f204bc3e0d822400db154c5e', 153117),
    ('42045', 2011): ('c95e85b8e2865ba709c485036fa26a9b213201cdc4344f23250a09f34d380cba', 193262),
    ('42045', 2012): ('660d16ee6c2b658799399c53c5235a78e919e25b03cb8702de25b00cc6c64107', 35375),
    ('42045', 2013): ('759221f166186209d2b22d4aa6e2e63a596c1737e93121b8571aca4a46456124', 93039),
    ('42045', 2014): ('d02340f70aaf18b998a33d0b386a573afb27ae0a9fe5dd79a543b48b308616eb', 30395),
    ('42045', 2015): ('b9cf9f003c3fabba6bc212f1269b0481ff3557dd59fb71bb95fb11240c87ec5c', 145384),
    ('42045', 2016): ('d3c44f4f2efbd5109936bcbf5b2de6c91a49893c2a55906d9fbeba3ed91cb88d', 75624),
    ('42045', 2017): ('479dd0deb1cab1a804ee746acd544ed2d4bf4dd38a41771f88b182ae3c616bca', 157670),
    ('42045', 2018): ('45c6c8bfb80bf27dad985ac95b2c179a9adf0775b9722961318605352388fd0d', 117276),
    ('42045', 2019): ('278f7e3d6006b847eae8adc14f769b2ab2635a83a48a1b7a2ff2d6abfad28a05', 49289),
    ('42045', 2020): ('60276f72affc8bfa3d41c198bb233622477037f487e2b92c2c389d348145d48b', 107701),
    ('42045', 2021): ('7b5b69782577baaa362753852af543bf6ba99c1aa8c6f33006f7508573ed9485', 78777),
}

# Starbase pad (data/vehicle.yaml: starbase_latitude / starbase_longitude,
# FAA OE/AAA 2021-ASW-4185-OE).
PAD = (25.996097, -97.154706)

# NDBC stations within 250 km of the pad that are not water-level-only
# stations, as listed in https://www.ndbc.noaa.gov/data/stations/station_table.txt
# (downloaded 2026-12-14, SHA-256 STATION_TABLE_SHA256; NDBC rewrites the file,
# so it is not fetched again). "history" is what the station page
# (https://www.ndbc.noaa.gov/station_page.php?station=ID, read 2026-12-14)
# lists under historical standard meteorological data.
STATION_TABLE_SHA256 = '5fd7d3997d90abe047ac6d23a5d141fde2e36169433847442459ff2371ed9cc9'
CANDIDATES = [
    {'id': '42044', 'name': 'TGLO TABS Buoy J', 'lat': 26.191, 'lon': -97.051,
     'history': None, 'verdict': 'no historical stdmet files on its station page'},
    {'id': '42045', 'name': 'TGLO TABS Buoy K', 'lat': 26.217, 'lon': -96.500,
     'history': [2004, 2021], 'verdict': 'historical files hold no valid WVHT, DPD or MWD (checked by this tool)'},
    {'id': 'kopm', 'name': 'North Padre Island 975 (Peregrine Oil & Gas), oil platform', 'lat': 26.833, 'lon': -96.940,
     'history': None, 'verdict': 'no historical stdmet files on its station page'},
    {'id': '42020', 'name': 'CORPUS CHRISTI, TX - 60NM SSE of Corpus Christi, TX (3-m discus buoy)', 'lat': 26.970, 'lon': -96.679,
     'history': [1990, 2025], 'verdict': 'selected'},
]
# Every other station within 250 km in the table is a water-level, NERRS,
# shore-based or Spotter station north of 27.2 N and farther than 42020;
# the 250 km list is in the README. 42006 (128 km) has 1979-1980 only.
# Water depth at 42020 (station page, read 2026-12-14; SHA-256 of the page
# as read: 63b80b81...2ae, see README). Used by the test's steepness check.
WATER_DEPTH_M = 86.0
# 【推導】 great-circle distance on a sphere of radius 6371 km, as
# tests/checkpoints/C96_flight7_event_times.test.ts does for the same pad. It
# only ranks stations, and the ranking does not depend on the radius.
EARTH_RADIUS_KM = 6371.0


def distance_km(a, b):
    p1, p2 = math.radians(a[0]), math.radians(b[0])
    dl = math.radians(b[1] - a[1])
    c = math.sin(p1) * math.sin(p2) + math.cos(p1) * math.cos(p2) * math.cos(dl)
    return EARTH_RADIUS_KM * math.acos(max(-1.0, min(1.0, c)))


def url(station, year):
    return f'{BASE_URL}{station}h{year}.txt.gz'


def sha256_bytes(b):
    return hashlib.sha256(b).hexdigest()


def load(directory, station, year):
    path = os.path.join(directory, f'{station}h{year}.txt.gz')
    with open(path, 'rb') as f:
        raw = f.read()
    want, size = PINS[(station, year)]
    if sha256_bytes(raw) != want or len(raw) != size:
        print(f'{path}: SHA-256 or size differs from the pin; NDBC may have reprocessed the file', file=sys.stderr)
        sys.exit(2)
    return gzip.decompress(raw).decode('ascii')


def parse(text, year):
    """Yield (month, day, hour, {WVHT, DPD, MWD: float or None}) in file order."""
    header = None
    for n, line in enumerate(text.split('\n'), 1):
        p = line.split()
        if not p:
            continue
        if p[0].lstrip('#') in ('YY', 'YYYY'):
            header = [h.lstrip('#') for h in p]
            continue
        if p[0].startswith('#'):
            continue
        if header is None:
            raise ValueError(f'line {n}: data before a header')
        # 2000-2003 files name a TIDE column that their lines do not carry.
        if len(p) != len(header) and not (len(p) == len(header) - 1 and header[-1] == 'TIDE'):
            raise ValueError(f'line {n}: {len(p)} fields, header has {len(header)}')
        d = dict(zip(header, p))
        y = int(d['YYYY'] if 'YYYY' in d else d['YY'])
        if y < 100:
            y += 1900
        if y != year:
            continue
        vals = {}
        for k, miss in MISSING.items():
            v = float(d[k]) if k in d else miss
            vals[k] = None if v >= miss - 0.5 else v
        # Chosen after the first run (disclosed in the README): 14 lines of the
        # complete years carry WVHT = DPD = APD = 0.00 and MWD = 0 under winds of
        # 6-10 m/s. DPD = 1/f_p cannot be 0, so such a line is a fill, and all
        # three wave values of a line with DPD = 0 count as missing.
        if vals['DPD'] == 0.0:
            vals = {k: None for k in MISSING}
        if vals['MWD'] is not None and not 0.0 <= vals['MWD'] <= 360.0:
            raise ValueError(f'line {n}: MWD {vals["MWD"]} outside 0..360')
        yield int(d['MM']), int(d['DD']), int(d['hh']), vals


def hourly(text, year):
    """Coverage per variable, and the joint hourly records."""
    seen = {k: set() for k in MISSING}
    joint = {}
    for mo, dd, hh, v in parse(text, year):
        key = (mo, dd, hh)
        for k in MISSING:
            if v[k] is not None:
                seen[k].add(key)
        if key not in joint and all(v[k] is not None for k in MISSING):
            joint[key] = v
    hours = (366 if calendar.isleap(year) else 365) * 24
    coverage = {k: len(s) / hours for k, s in seen.items()}
    return coverage, joint


def pct(sorted_x, p):
    h = (len(sorted_x) - 1) * p
    lo = math.floor(h)
    hi = min(lo + 1, len(sorted_x) - 1)
    return sorted_x[lo] + (h - lo) * (sorted_x[hi] - sorted_x[lo])


def scalar_summary(hist, scale):
    """hist: {integer value: count}; scale converts the integer to SI."""
    xs = sorted((k * scale, c) for k, c in hist.items())
    n = sum(c for _, c in xs)
    flat = [x for x, c in xs for _ in range(c)]
    mean = sum(flat) / n
    sd = math.sqrt(sum((x - mean) ** 2 for x in flat) / (n - 1))
    return {'n': n, 'mean': mean, 'sd': sd, 'max': flat[-1],
            'percentiles': {f'p{round(p * 100):02d}': pct(flat, p) for p in PERCENTILES}}


def direction_summary(hist):
    n = sum(hist.values())
    sector = [0] * 16
    sx = sy = 0.0
    for deg, c in hist.items():
        sector[int(((deg % 360) + 11.25) // 22.5) % 16] += c
        sx += c * math.sin(math.radians(deg))
        sy += c * math.cos(math.radians(deg))
    return {'n': n, 'sector_frequency': [s / n for s in sector],
            'vector_mean_from_deg': math.degrees(math.atan2(sx, sy)) % 360.0,
            'mean_resultant_length': math.hypot(sx, sy) / n}


def build(directory):
    years = sorted(y for (s, y) in PINS if s == STATION)
    files, complete = [], []
    hist = {m: {'wvht_cm': {}, 'dpd_cs': {}, 'mwd_deg': {}} for m in range(1, 13)}
    max_hs_by_dpd = {}
    for y in years:
        cov, joint = hourly(load(directory, STATION, y), y)
        ok = all(c >= COMPLETE_FRACTION for c in cov.values())
        files.append({'year': y, 'url': url(STATION, y), 'sha256': PINS[(STATION, y)][0],
                      'bytes': PINS[(STATION, y)][1], 'coverage': cov, 'complete': ok,
                      'joint_hours': len(joint)})
        if not ok:
            continue
        complete.append(y)
        for (mo, _, _), v in joint.items():
            h = hist[mo]
            hs, tp, md = round(v['WVHT'] * 100), round(v['DPD'] * 100), round(v['MWD']) % 360
            h['wvht_cm'][hs] = h['wvht_cm'].get(hs, 0) + 1
            h['dpd_cs'][tp] = h['dpd_cs'].get(tp, 0) + 1
            h['mwd_deg'][md] = h['mwd_deg'].get(md, 0) + 1
            max_hs_by_dpd[tp] = max(max_hs_by_dpd.get(tp, 0), hs)
    if len(complete) < MIN_COMPLETE_YEARS:
        raise SystemExit(f'{STATION}: only {len(complete)} complete years')

    other = []
    for y in sorted(y for (s, y) in PINS if s == '42045'):
        cov, joint = hourly(load(directory, '42045', y), y)
        other.append({'year': y, 'url': url('42045', y), 'sha256': PINS[('42045', y)][0],
                      'bytes': PINS[('42045', y)][1], 'coverage': cov, 'joint_hours': len(joint)})

    def merged(key):
        out = {}
        for m in hist.values():
            for k, c in m[key].items():
                out[k] = out.get(k, 0) + c
        return out

    def summary(h):
        return {'wvht_m': scalar_summary(h['wvht_cm'], 0.01),
                'dpd_s': scalar_summary(h['dpd_cs'], 0.01),
                'mwd': direction_summary(h['mwd_deg'])}

    def keyed(h):
        return {str(k): h[k] for k in sorted(h)}

    allm = {k: merged(k) for k in ('wvht_cm', 'dpd_cs', 'mwd_deg')}
    with open(os.path.abspath(__file__), 'rb') as f:
        gen = sha256_bytes(f.read())
    return {
        'checkpoint': 'C126',
        'dispatch': 'D-48',
        'use': 'appearance only (SPEC C126 note (e)); not a physics input',
        'dataset': {
            'publisher': 'NOAA National Data Buoy Center (NDBC)',
            'product': 'historical standard meteorological data (stdmet), annual files',
            'station': STATION,
            'base_url': BASE_URL,
            'downloaded': DOWNLOADED,
            'version': 'NDBC gives no version number; fixed by the SHA-256 of each file',
            'terms_of_use': 'see README.md (Terms of use)',
        },
        'generator': {'path': 'tools/c126_ndbc_sea_state.py', 'sha256': gen},
        'rules': {'complete_fraction': COMPLETE_FRACTION, 'min_complete_years': MIN_COMPLETE_YEARS,
                  'hourly_record': 'first line in file order within the UTC clock hour with WVHT, DPD and MWD all valid',
                  'percentile_definition': 'type 7, h = (n - 1) p',
                  'sectors': '16 sectors, sector k centred on 22.5 k deg from north, direction waves come from'},
        'selection': {
            'pad': {'lat': PAD[0], 'lon': PAD[1], 'source': 'data/vehicle.yaml'},
            'station_table_sha256': STATION_TABLE_SHA256,
            'earth_radius_km': EARTH_RADIUS_KM,
            'selected_water_depth_m': WATER_DEPTH_M,
            'candidates': [dict(c, distance_km=distance_km(PAD, (c['lat'], c['lon']))) for c in CANDIDATES],
            'rejected_42045_files': other,
        },
        'files': files,
        'complete_years': complete,
        'all_months': summary(allm),
        'monthly': [dict(month=m, **summary(hist[m])) for m in range(1, 13)],
        'histograms': [{'month': m, 'wvht_cm': keyed(hist[m]['wvht_cm']), 'dpd_cs': keyed(hist[m]['dpd_cs']),
                        'mwd_deg': keyed(hist[m]['mwd_deg'])} for m in range(1, 13)],
        'max_wvht_cm_by_dpd_cs': keyed(max_hs_by_dpd),
    }


def compare(a, b, path='$'):
    if isinstance(a, dict) and isinstance(b, dict):
        if set(a) != set(b):
            return [f'{path}: keys differ']
        return [e for k in a for e in compare(a[k], b[k], f'{path}.{k}')]
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return [f'{path}: lengths differ']
        return [e for i, (x, y) in enumerate(zip(a, b)) for e in compare(x, y, f'{path}[{i}]')]
    if isinstance(a, float) and isinstance(b, (int, float)) and not isinstance(b, bool):
        return [] if abs(a - b) <= TOLERANCE * max(1.0, abs(a)) else [f'{path}: {a} != {b}']
    return [] if a == b else [f'{path}: {a!r} != {b!r}']


def download(directory):
    os.makedirs(directory, exist_ok=True)
    for (station, year) in sorted(PINS):
        path = os.path.join(directory, f'{station}h{year}.txt.gz')
        if os.path.exists(path):
            continue
        with urllib.request.urlopen(url(station, year), timeout=120) as r:
            data = r.read()
        with open(path, 'wb') as f:
            f.write(data)


def main():
    ap = argparse.ArgumentParser()
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument('--dir')
    g.add_argument('--download')
    ap.add_argument('--write', action='store_true')
    a = ap.parse_args()
    directory = a.dir or a.download
    if a.download:
        download(directory)
    doc = build(directory)
    text = json.dumps(doc, indent=1, ensure_ascii=False) + '\n'
    if a.write:
        os.makedirs(os.path.dirname(OUT), exist_ok=True)
        with open(OUT, 'w', encoding='utf-8') as f:
            f.write(text)
        print(f'wrote {os.path.relpath(OUT, ROOT)}')
        return
    with open(OUT, encoding='utf-8') as f:
        old = json.load(f)
    errs = compare(json.loads(text), old)
    for e in errs[:20]:
        print(e)
    print('OK' if not errs else f'{len(errs)} differences')
    sys.exit(1 if errs else 0)


if __name__ == '__main__':
    main()
