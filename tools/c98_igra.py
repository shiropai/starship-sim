"""C98 (Duet D-09): Brownsville radiosonde statistics from NOAA IGRA v2.2.

Usage:
  python3 -I tools/c98_igra.py --zip PATH        recompute and compare with the committed file
  python3 -I tools/c98_igra.py --zip PATH --write  recompute and overwrite the committed file
  python3 -I tools/c98_igra.py --download DIR [--write]
                                                 fetch the zip from NCEI into DIR first

  python3 -I tools/c98_igra.py --zip PATH --monthly DIR [--write]
                                                 also extract the station's lines from
                                                 NCEI's monthly means (8 zips in DIR) and
                                                 recompute the same means from the soundings

Standard library only, so it runs without tools/.venv.

Source (pinned below, see data/atmosphere/starbase/README.md):
  Durre, I.; Yin, X.; Vose, R. S.; Applequist, S.; Arnfield, J.; Korzeniewski,
  B.; Hundermark, B. (2016) Integrated Global Radiosonde Archive (IGRA),
  Version 2 [station USM00072250, period-of-record file]. NOAA National
  Centers for Environmental Information. doi:10.7289/V5X63K0Q. Accessed
  2026-12-11. Record format: igra2-data-format.txt (IGRA v2.2, last updated
  19 January 2023).

NCEI rewrites the period-of-record file every day (format note 3), so the
SHA-256 of the zip changes as new soundings are appended. The tool therefore
pins two hashes:
  * ZIP_SHA256: the zip as downloaded on 2026-12-11;
  * WINDOW_SHA256: the raw text of every sounding (header and level records,
    in file order, each line ending in "\n") whose nominal date is inside the
    window. This is what the statistics are computed from; it stays the same
    when later soundings are appended. If NCEI reprocesses old soundings it
    changes, and the tool stops (exit 2) instead of silently drifting.

Statistics (window 2006-01-01 .. 2025-12-31, nominal 00 and 12 UTC pooled),
for the surface level and every standard pressure level (LVLTYP1 = 1):
  * geopotential height, temperature, dry-air density, wind speed, wind
    components, wind-direction frequency in 16 sectors;
  * all months together, and each calendar month.
Only values that are present and not removed by IGRA quality assurance are
used (not -9999 or -8888). The QA flags A and B and blank (not checked) are
all accepted, as in the format document a value other than -8888/-9999
"passed all other applicable checks".

Independent cross-check (C98 test): NCEI publishes its own monthly means
of the same soundings (igra2-monthly-format.txt: surface and mandatory
levels, nominal 00 and 12 UTC, "data within two hours of each nominal time",
a mean only from at least 10 observations). With --monthly the tool writes
  * MONTHLY_REF: NCEI's lines for this station and window, unchanged
    (prefixed with variable and hour), from the 8 pinned monthly-por zips;
  * MONTHLY_OUT: the same means computed here from the soundings with that
    rule (release time RELTIME within 120 min of the nominal hour; RELTIME
    9999 or HH99 falls back to the nominal HOUR), in NCEI's units.
The test compares the two; the comparison is not done here.

Definitions:
  * wind components, meteorological convention (WDIR = direction the wind
    blows FROM, degrees from north, 90 = east): u = -s sin(WDIR),
    v = -s cos(WDIR) [m/s], u positive toward east, v toward north;
  * direction sectors: sector k (0..15) is centred on 22.5 k degrees from
    north; calm reports (WSPD = 0) are left out of the direction counts;
  * percentiles: linear interpolation between order statistics, the
    definition h = (n - 1) p (Hyndman & Fan 1996, type 7);
  * standard deviation: sample (n - 1); null when n = 1;
  * dry-air density rho = p / (R T) with R = R* / M0 [derivation: ideal gas;
    water vapour neglected, flagged in the output]; R* = 8.31432e3
    N m/(kmol K) (U.S. Standard Atmosphere 1976, NOAA-S/T 76-1562, Table 2,
    p. 2) and M0 = 28.9644 kg/kmol (same report, section 1.2.4, p. 9).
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
OUT = os.path.join(ROOT, 'data', 'atmosphere', 'starbase', 'igra_usm00072250_stats.json')

STATION = 'USM00072250'
URL = 'https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/access/data-por/USM00072250-data.txt.zip'
ZIP_SHA256 = 'df40846968bd54953c833e8ee9ecd0e5f72b19fb63978153589665a6aa36cf2c'
ZIP_BYTES = 102854556
WINDOW = (2006, 2025)  # inclusive years of the nominal sounding date
WINDOW_SHA256 = '58b777243f9d4d16247062bb6de5d878e5910b79269feb5032cc0b31dc170834'

MONTHLY_REF = os.path.join(ROOT, 'data', 'atmosphere', 'starbase', 'igra_monthly_ncei_usm00072250.txt')
MONTHLY_OUT = os.path.join(ROOT, 'data', 'reports', 'c98_igra_monthly.json')
MONTHLY_URL = 'https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/access/monthly-por/'
# SHA-256 of the monthly-por zips as downloaded on 2026-12-11 (NCEI recomputes
# them once a month, format note 4; the extracted lines are pinned separately
# by MONTHLY_REF_SHA256).
MONTHLY_ZIPS = {
    ('ghgt', '00'): 'deebbbc19e16af0f39301aef9eab4593edf4a87a031d333acf0cb9e2939de9ad',
    ('ghgt', '12'): 'a3bbedd89af1739d825aaf1e93bc92331ff1af68652d669626df96669529b475',
    ('temp', '00'): '8c031dc746ca223c310446bc317479391cfc8929d5fcb506ac94d9f5a510c444',
    ('temp', '12'): 'a95915d90a93948f04333a5d8b90d20d5b8f2f56cca604c5d7c590b9fa6d116e',
    ('uwnd', '00'): '803b475d0888c04cf6968276c6628ca07da7df28abd60d731ec8153cfc6cb0b3',
    ('uwnd', '12'): 'f8ee3cb983ff4297e66ffcb7d5580abd81e207687461356721a40e199aa55e8e',
    ('vwnd', '00'): '8c61a69f0b2162fd68a9bfd9d371789e3cec7313e868edcc4b715546988f00de',
    ('vwnd', '12'): '837e44292cd3ce4e2970e5a262c7393a41ff44a39a2e286ddd1d5e83f1a281a9',
}
MONTHLY_LEVELS = [9999, 1000, 925, 850, 700, 500, 400, 300, 250, 200, 150, 100, 70, 50, 30, 20, 10, 7, 5, 3, 2, 1]

R_STAR = 8.31432e3  # N m/(kmol K), US 1976 Table 2
M0 = 28.9644  # kg/kmol, US 1976 section 1.2.4
R_DRY = R_STAR / M0  # J/(kg K)
KELVIN = 273.15  # K at 0 degC (SI definition of the Celsius scale)

MISSING = {-9999, -8888}
PERCENTILES = [0.05, 0.25, 0.5, 0.75, 0.95, 0.99]
TOLERANCE = 1e-9  # relative, for --check (same as tools/regenerate_offline.py)


def field(line, a, b):
    """Columns a..b, 1-based inclusive, as in the format document."""
    return line[a - 1:b]


def ival(s):
    s = s.strip()
    return int(s) if s else -9999


def soundings(text):
    """Yield (header, [level lines]) in file order."""
    lines = text.split('\n')
    i = 0
    while i < len(lines):
        h = lines[i]
        if not h.startswith('#'):
            if h.strip():
                raise ValueError(f'line {i + 1}: expected a header record')
            i += 1
            continue
        n = ival(field(h, 33, 36))
        yield h, lines[i + 1:i + 1 + n]
        i += 1 + n


def parse_header(h):
    return {
        'reltime': ival(field(h, 28, 31)),
        'id': field(h, 2, 12).strip(),
        'year': ival(field(h, 14, 17)),
        'month': ival(field(h, 19, 20)),
        'day': ival(field(h, 22, 23)),
        'hour': ival(field(h, 25, 26)),
    }


def parse_level(line):
    return {
        'lt1': ival(field(line, 1, 1)),
        'lt2': ival(field(line, 2, 2)),
        'press': ival(field(line, 10, 15)),
        'gph': ival(field(line, 17, 21)),
        'temp': ival(field(line, 23, 27)),
        'wdir': ival(field(line, 41, 45)),
        'wspd': ival(field(line, 47, 51)),
    }


class Acc:
    """Samples of one level, all months and per month."""

    def __init__(self):
        self.v = {k: [] for k in ('gph', 't', 'rho', 's', 'u', 'v')}
        self.sector = [0] * 16
        self.press = []

    def add(self, lv):
        if lv['gph'] not in MISSING:
            self.v['gph'].append(float(lv['gph']))
        if lv['temp'] not in MISSING:
            t = lv['temp'] / 10.0 + KELVIN
            self.v['t'].append(t)
            if lv['press'] not in MISSING:
                self.v['rho'].append(lv['press'] / (R_DRY * t))
        if lv['press'] not in MISSING:
            self.press.append(float(lv['press']))
        if lv['wspd'] not in MISSING and lv['wdir'] not in MISSING:
            s = lv['wspd'] / 10.0
            d = math.radians(lv['wdir'])
            self.v['s'].append(s)
            self.v['u'].append(-s * math.sin(d))
            self.v['v'].append(-s * math.cos(d))
            if s > 0.0:
                self.sector[int(((lv['wdir'] % 360) + 11.25) // 22.5) % 16] += 1


def pct(sorted_x, p):
    h = (len(sorted_x) - 1) * p
    lo = math.floor(h)
    hi = min(lo + 1, len(sorted_x) - 1)
    return sorted_x[lo] + (h - lo) * (sorted_x[hi] - sorted_x[lo])


def moments(x):
    n = len(x)
    if n == 0:
        return None
    m = math.fsum(x) / n
    if n == 1:
        return {'n': 1, 'mean': m, 'sd': None}
    sd = math.sqrt(math.fsum((a - m) ** 2 for a in x) / (n - 1))
    return {'n': n, 'mean': m, 'sd': sd}


def summarize(acc, full):
    out = {k: moments(acc.v[k]) for k in ('gph', 't', 'rho', 'u', 'v')}
    sp = moments(acc.v['s'])
    if sp is not None:
        xs = sorted(acc.v['s'])
        sp['percentiles'] = {f'p{round(p * 100):02d}': pct(xs, p) for p in PERCENTILES}
        sp['max'] = xs[-1]
    out['speed'] = sp
    if full:
        tot = sum(acc.sector)
        out['direction'] = {'n_not_calm': tot, 'frequency': [c / tot if tot else None for c in acc.sector]}
    return out


def reduce(text):
    levels = {}  # key -> (Acc all months, [Acc per month])
    window_hash = hashlib.sha256()
    counts = {'soundings': 0, 'by_hour': {}}
    for h, body in soundings(text):
        hd = parse_header(h)
        if hd['id'] != STATION:
            raise ValueError(f'unexpected station {hd["id"]}')
        if not WINDOW[0] <= hd['year'] <= WINDOW[1]:
            continue
        window_hash.update((h + '\n').encode())
        for line in body:
            window_hash.update((line + '\n').encode())
        counts['soundings'] += 1
        hk = f'{hd["hour"]:02d}'
        counts['by_hour'][hk] = counts['by_hour'].get(hk, 0) + 1
        for line in body:
            lv = parse_level(line)
            if lv['lt2'] == 1:
                key = 'surface'
            elif lv['lt1'] == 1 and lv['press'] not in MISSING:
                key = str(lv['press'])
            else:
                continue
            if key not in levels:
                levels[key] = (Acc(), [Acc() for _ in range(12)])
            a, months = levels[key]
            a.add(lv)
            months[hd['month'] - 1].add(lv)
    order = sorted((k for k in levels if k != 'surface'), key=lambda k: -int(k))
    if 'surface' in levels:
        order = ['surface'] + order
    result = []
    for k in order:
        a, months = levels[k]
        entry = {'level': k if k == 'surface' else f'{int(k) / 100:g} hPa', 'pressure_pa': None if k == 'surface' else int(k)}
        if k == 'surface':
            entry['surface_pressure_pa'] = moments(a.press)
        entry['all_months'] = summarize(a, True)
        entry['by_month'] = [summarize(m, False) for m in months]
        result.append(entry)
    counts['by_hour'] = dict(sorted(counts['by_hour'].items()))
    return result, counts, window_hash.hexdigest()


def nominal(hd):
    """Nominal hour 0 or 12 the sounding counts for, or None (NCEI rule)."""
    rt = hd['reltime']
    if rt != 9999 and rt % 100 != 99:
        minute = (rt // 100) * 60 + rt % 100
    elif rt != 9999 and rt // 100 <= 23:
        minute = (rt // 100) * 60
    elif 0 <= hd['hour'] <= 23:
        minute = hd['hour'] * 60
    else:
        return None
    for h in (0, 12):
        d = abs(minute - h * 60) % 1440
        if min(d, 1440 - d) <= 120:
            return h
    return None


def monthly_means(text):
    """NCEI-style monthly means: {var|HH|YYYY|MM|LEVEL: [mean in NCEI units, n]}."""
    acc = {}
    for h, body in soundings(text):
        hd = parse_header(h)
        if not WINDOW[0] <= hd['year'] <= WINDOW[1]:
            continue
        nh = nominal(hd)
        if nh is None:
            continue
        for line in body:
            lv = parse_level(line)
            if lv['lt2'] == 1:
                lev = 9999
            elif lv['lt1'] == 1 and lv['press'] not in MISSING and lv['press'] % 100 == 0:
                lev = lv['press'] // 100
            else:
                continue
            vals = {}
            if lv['gph'] not in MISSING:
                vals['ghgt'] = float(lv['gph'])
            if lv['temp'] not in MISSING:
                vals['temp'] = float(lv['temp'])
            if lv['wspd'] not in MISSING and lv['wdir'] not in MISSING:
                d = math.radians(lv['wdir'])
                vals['uwnd'] = -lv['wspd'] * math.sin(d)
                vals['vwnd'] = -lv['wspd'] * math.cos(d)
            for var, x in vals.items():
                acc.setdefault(f'{var}|{nh:02d}|{hd["year"]}|{hd["month"]:02d}|{lev}', []).append(x)
    return {k: [math.fsum(v) / len(v), len(v)] for k, v in sorted(acc.items()) if len(v) >= 10}


def extract_monthly(directory):
    out = []
    for (var, hh), pin in MONTHLY_ZIPS.items():
        path = os.path.join(directory, f'{var}_{hh}z-mly.txt.zip')
        got = sha256(path)
        if got != pin:
            print(f'note: {os.path.basename(path)} SHA-256 {got} differs from the 2026-12-11 copy; '
                  'the extracted lines are still checked against MONTHLY_REF', file=sys.stderr)
        with zipfile.ZipFile(path) as z:
            (name,) = z.namelist()
            for line in z.read(name).decode('ascii').splitlines():
                if line.startswith(STATION) and WINDOW[0] <= int(line[12:16]) <= WINDOW[1]:
                    out.append(f'{var} {hh} {line}')
    return '\n'.join(out) + '\n'


def sha256(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for b in iter(lambda: f.read(1 << 20), b''):
            h.update(b)
    return h.hexdigest()


def build(zip_path):
    zsha = sha256(zip_path)
    with zipfile.ZipFile(zip_path) as z:
        name = f'{STATION}-data.txt'
        text = z.read(name).decode('ascii')
    levels, counts, wsha = reduce(text)
    pinned = WINDOW_SHA256
    if wsha != pinned:
        print(f'window SHA-256 {wsha} differs from the pinned {pinned}: NCEI changed soundings inside the window', file=sys.stderr)
        sys.exit(2)
    with open(os.path.abspath(__file__), 'rb') as f:
        tool_sha = hashlib.sha256(f.read()).hexdigest()
    return {
        'meta': {
            'checkpoint': 'C98',
            'dispatch': 'Duet D-09',
            'generator': 'tools/c98_igra.py',
            'generator_sha256': tool_sha,
            'dataset': 'NOAA NCEI Integrated Global Radiosonde Archive (IGRA) v2.2, station USM00072250 (BROWNSVILLE/INT., TX; 25.9167 N, 97.4192 W, 7.1 m), period-of-record file',
            'citation': 'Durre, I.; Yin, X.; Vose, R. S.; Applequist, S.; Arnfield, J.; Korzeniewski, B.; Hundermark, B. (2016) Integrated Global Radiosonde Archive (IGRA), Version 2 [station USM00072250]. NOAA National Centers for Environmental Information. doi:10.7289/V5X63K0Q. Accessed 2026-12-11.',
            'url': URL,
            'zip_sha256_used': zsha,
            'zip_sha256_pinned': ZIP_SHA256,
            'window_years': list(WINDOW),
            'window_sha256': wsha,
            'units': {'gph': 'm (geopotential height above sea level)', 't': 'K', 'rho': 'kg/m^3', 'u': 'm/s toward east', 'v': 'm/s toward north', 'speed': 'm/s', 'pressure': 'Pa'},
            'density_flag': '【推導】 dry-air density p/(R T), R = R*/M0 from U.S. Standard Atmosphere 1976 (Table 2 p. 2; section 1.2.4 p. 9); water vapour neglected',
            'direction_sectors': 'sector k centred on 22.5 k deg from north (direction the wind blows from); calm reports excluded',
            'percentiles': 'linear interpolation, Hyndman & Fan (1996) type 7',
            'by_month': 'index 0 = January',
        },
        'counts': counts,
        'levels': levels,
    }


def compare(a, b, path='$'):
    if isinstance(a, dict) and isinstance(b, dict):
        if a.keys() != b.keys():
            return [f'{path}: keys differ']
        return [d for k in a for d in compare(a[k], b[k], f'{path}.{k}')]
    if isinstance(a, list) and isinstance(b, list):
        if len(a) != len(b):
            return [f'{path}: length {len(a)} vs {len(b)}']
        return [d for i, (x, y) in enumerate(zip(a, b)) for d in compare(x, y, f'{path}[{i}]')]
    if isinstance(a, float) or isinstance(b, float):
        if not (isinstance(a, (int, float)) and isinstance(b, (int, float))):
            return [f'{path}: {a!r} vs {b!r}']
        return [] if abs(a - b) <= TOLERANCE * max(abs(a), abs(b), 1e-12) else [f'{path}: {a!r} vs {b!r}']
    return [] if a == b else [f'{path}: {a!r} vs {b!r}']


def main():
    ap = argparse.ArgumentParser()
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument('--zip')
    g.add_argument('--download')
    ap.add_argument('--monthly')
    ap.add_argument('--write', action='store_true')
    args = ap.parse_args()
    path = args.zip
    if args.download:
        os.makedirs(args.download, exist_ok=True)
        path = os.path.join(args.download, os.path.basename(URL))
        urllib.request.urlretrieve(URL, path)
    doc = build(path)
    text = json.dumps(doc, indent=1, ensure_ascii=False) + '\n'
    if args.monthly:
        ref = extract_monthly(args.monthly)
        with zipfile.ZipFile(path) as z:
            mm = monthly_means(z.read(f'{STATION}-data.txt').decode('ascii'))
        mdoc = {
            'meta': {
                'checkpoint': 'C98', 'dispatch': 'Duet D-09', 'generator': 'tools/c98_igra.py',
                'generator_sha256': doc['meta']['generator_sha256'],
                'what': 'monthly means recomputed from the USM00072250 soundings with the NCEI rule (igra2-monthly-format.txt notes 3 and 7), to compare with NCEI\'s own means in data/atmosphere/starbase/igra_monthly_ncei_usm00072250.txt',
                'key': 'variable|nominal hour|year|month|level (hPa; 9999 = surface)',
                'units': 'NCEI units: ghgt whole m, temp tenths degC, uwnd and vwnd tenths m/s; value is [mean, number of observations]',
                'window_years': list(WINDOW),
                'window_sha256': doc['meta']['window_sha256'],
                'ncei_reference_sha256': hashlib.sha256(ref.encode()).hexdigest(),
                'ncei_reference_source': MONTHLY_URL,
                'ncei_zip_sha256': {f'{v}_{h}z-mly.txt.zip': p for (v, h), p in MONTHLY_ZIPS.items()},
            },
            'means': mm,
        }
        mtext = json.dumps(mdoc, separators=(',', ':'), ensure_ascii=False) + '\n'
        if args.write:
            with open(MONTHLY_REF, 'w', encoding='ascii') as f:
                f.write(ref)
            with open(MONTHLY_OUT, 'w', encoding='utf-8') as f:
                f.write(mtext)
            print(f'wrote {os.path.relpath(MONTHLY_REF, ROOT)} and {os.path.relpath(MONTHLY_OUT, ROOT)}')
        else:
            with open(MONTHLY_REF, encoding='ascii') as f:
                if f.read() != ref:
                    print('NCEI monthly lines differ from the committed extract', file=sys.stderr)
                    sys.exit(1)
            with open(MONTHLY_OUT, encoding='utf-8') as f:
                d = compare(json.load(f), json.loads(mtext))
            if d:
                print('\n'.join(d[:20]), file=sys.stderr)
                sys.exit(1)
    if args.write:
        with open(OUT, 'w', encoding='utf-8') as f:
            f.write(text)
        print(f'wrote {os.path.relpath(OUT, ROOT)}')
        return
    with open(OUT, encoding='utf-8') as f:
        old = json.load(f)
    new = json.loads(text)
    diffs = compare(old, new)
    # A newer download of the same window is fine: only the zip hash differs.
    diffs = [d for d in diffs if not d.startswith('$.meta.zip_sha256_used')]
    if diffs:
        print('\n'.join(diffs[:20]), file=sys.stderr)
        sys.exit(1)
    print('ok: committed statistics follow from the pinned data and this tool')


if __name__ == '__main__':
    main()
