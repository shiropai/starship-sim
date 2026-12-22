"""C105 (Duet D-106): ERA5 flight-day profiles against the IGRA radiosonde of the same day.

Usage:
  python3 -I tools/c105_era5_vs_sounding.py            recompute and compare with the committed report
  python3 -I tools/c105_era5_vs_sounding.py --write    recompute and overwrite it
  python3 -I tools/c105_era5_vs_sounding.py --digitize PNG
      redo the threshold digitization from page 7 of ECMWF Tech Memo 926
      rendered at 200 dpi (pdftoppm -f 7 -l 7 -r 200 -png TM926.pdf p7; needs PIL)
      and compare with SIGMA_T and SIGMA_U below

Standard library only (except --digitize). Inputs, both in git and read only:
  data/reference/era5/flight_day_profiles.csv        ERA5, Flights 7 - 14
  data/reference/flight_day_soundings/soundings.json IGRA v2.2, USM00072250 (Brownsville)
Output: data/reports/c105_era5_vs_sounding.json. Report only: nothing here is a pass/fail.

ERA5 assimilates this station's soundings, so the two are NOT independent: the
comparison is a consistency check (D-86 review 1 R1). Flights 12 - 14 may be
preliminary ERA5T (era5/manifest.yaml era5t_note) and carry the D-86 ERA5T flag.

Comparison rules, fixed before any difference was computed (D-106 PR text):
* Levels: the 37 ERA5 pressure levels. The sounding value at a level is the
  sounding's own level of that pressure when it has one (IGRA reports the
  mandatory levels), otherwise linear in ln p between the two sounding levels
  around it【推導】. ERA5 levels below the lowest or above the highest
  sounding level get a reason, not a difference.
* Time: ERA5 is linear in time between the two hourly analyses around liftoff,
  evaluated at the sounding release time when it falls between them, else the
  nearer analysis is used and the gap is reported【推導】. The extract has no
  other hours; the balloon's ascent time and drift are not modelled.
* Density: dry-air rho = p M0 / (R* T) for both (core/src/env/sounding.rs
  dry_density, US1976 constants); at the same pressure drho/rho = T_s/T_e - 1.
  The soundings file has no humidity, so moist density is not compared.
* Threshold sigma(p): standard deviation of first-guess (O-B) departures of
  Vaisala radiosondes, global, Nov 2016 - Feb 2017, ECMWF operational system:
  B. Ingleby, "Diagnostics of radiosonde uncertainties", ECMWF Technical
  Memorandum 926, May 2025, Fig. 2 (a) temperature, (b) zonal wind, p. 7,
  https://www.ecmwf.int/sites/default/files/elibrary/052025/81661-diagnostics-of-radiosonde-uncertainties.pdf
  (CC BY 4.0; PDF SHA-256 74b8f08993cc9f9d7ad2d1b6b57d46da4b11c160e7a8eda3a6e70f341dc286a7,
  read 2026-12-20). Values digitized from the dashed curve at the 14 standard
  levels【推導】, ±0.01. That system is the operational IFS of 2016/17, not
  ERA5, and the statistic is O-B, not ERA5's analysis fit【類比】. Meridional
  wind uses the zonal-wind sigma (TM926 p. 6: "zonal wind (and meridional
  wind, not shown)"). Between standard levels sigma is linear in ln p, at
  1000 - 950 hPa the 925 hPa value is used (Fig. 2 stops at 925 hPa)【推導】;
  above 20 hPa there is none. Density uses 3 sigma_T / T_sounding【推導】.
  Envelope: |difference| <= 3 sigma, and the report counts 1, 2, 3 sigma.
"""
import argparse
import csv
import json
import math
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, 'data', 'reports', 'c105_era5_vs_sounding.json')
ERA5 = os.path.join(ROOT, 'data', 'reference', 'era5', 'flight_day_profiles.csv')
SOUNDINGS = os.path.join(ROOT, 'data', 'reference', 'flight_day_soundings', 'soundings.json')

ERA5_FLIGHTS = [7, 8, 9, 10, 11, 12, 13, 14]
ERA5T_FLIGHTS = [12, 13, 14]
# core/src/env/sounding.rs ERA5_FLAG / ERA5T_FLAG / NO_LIFTOFF_FLAG
ERA5_FLAG = 'ERA5 (Contains modified Copernicus Climate Change Service information)'
ERA5T_FLAG = '【ERA5T 初步】 (Contains modified Copernicus Climate Change Service information)'
NO_LIFTOFF_FLAG = '【無升空時刻】 IGRA radiosonde (NOAA NCEI, doi:10.7289/V5X63K0Q)'

# US1976 (NASA-TM-X-74335) as in core/src/env/us1976.rs: Table 3 composition of sea-level
# dry air (kg/kmol, fractional volume), M0 = sum F_i M_i, and R* J/(kmol K) (Table 2)
COMPOSITION = [(28.0134, 0.78084), (31.9988, 0.209476), (39.948, 0.00934), (44.00995, 0.000314),
               (20.183, 0.00001818), (4.0026, 0.00000524), (83.80, 0.00000114), (131.30, 0.000000087),
               (16.04303, 0.000002), (2.01594, 0.0000005)]
M0 = 0.0
for _m, _f in COMPOSITION:
    M0 += _m * _f
R_STAR = 8.31432e3

# TM926 Fig. 2, dashed "Stdev(FG departures)", digitized【推導】 (see docstring)
STD_LEVELS = [20, 30, 50, 70, 100, 150, 200, 250, 300, 400, 500, 700, 850, 925]
SIGMA_T = [1.437, 1.388, 1.370, 1.342, 1.067, 0.901, 0.888, 0.745, 0.649, 0.600, 0.642, 0.797, 1.046, 1.086]
SIGMA_U = [2.914, 2.812, 2.858, 2.852, 2.754, 2.614, 2.490, 2.421, 2.412, 2.267, 2.170, 2.184, 2.344, 2.291]
K_ENVELOPE = 3

# Pixel calibration of the 200 dpi rendering of TM926 p. 7 (1654 x 2339 px), read off the
# tick marks: x of 0 and px per axis unit, y of each standard level, legend boxes left out.
DIGITIZE = {
    'T': {'x0': 324.5, 'px_per_unit': 136.6 / 0.2,
          'y': [438.0, 479.0, 520.0, 560.5, 601.5, 643.0, 683.5, 724.5, 765.5, 806.5, 847.5, 888.5, 929.0, 970.0],
          'x_range': [330, 1340], 'legend_rows': [750, 855], 'keep': 'x<900'},
    'U': {'x0': 324.5, 'px_per_unit': 168.4 / 0.5,
          'y': [1204.5, 1245.0, 1286.0, 1327.0, 1368.5, 1409.0, 1450.5, 1491.0, 1532.0, 1573.0, 1614.0, 1655.0, 1695.5, 1736.5],
          'x_range': [520, 1340], 'legend_rows': [1250, 1350], 'keep': 'x>820'},
}


def dry_density(p_pa, t_k):
    return p_pa * M0 / (R_STAR * t_k)


def minutes(stamp):
    """'2025-01-16T22:37Z' -> minutes since 2000-01-01 (proleptic Gregorian)."""
    d, t = stamp.rstrip('Z').split('T')
    y, m, dd = (int(x) for x in d.split('-'))
    hh, mm = (int(x) for x in t.split(':'))
    days = 0
    for yy in range(2000, y):
        days += 366 if (yy % 4 == 0 and yy % 100 != 0) or yy % 400 == 0 else 365
    ml = [31, 29 if (y % 4 == 0 and y % 100 != 0) or y % 400 == 0 else 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    days += sum(ml[:m - 1]) + dd - 1
    return days * 1440 + hh * 60 + mm


def release_stamp(s):
    """Release clock time of a sounding as an ISO stamp; IGRA gives HHMM only, on the
    day of the nominal time or the day before when HHMM is later than nominal."""
    nom = s['nominal_utc']
    day, hh = nom[:10], int(nom[11:13])
    rh, rm = int(s['release_hhmm_utc'][:2]), int(s['release_hhmm_utc'][2:])
    t = minutes(f'{day}T{rh:02d}:{rm:02d}Z')
    if rh * 60 + rm > hh * 60 + 12 * 60:
        t -= 1440
    return t


def sigma_at(p_hpa, table):
    if p_hpa < STD_LEVELS[0]:
        return None, 'none above 20 hPa (Fig. 2 range)'
    if p_hpa > STD_LEVELS[-1]:
        return table[-1], '925 hPa value【推導】'
    for i, lev in enumerate(STD_LEVELS):
        if p_hpa == lev:
            return table[i], 'Fig. 2 level'
    for i in range(len(STD_LEVELS) - 1):
        a, b = STD_LEVELS[i], STD_LEVELS[i + 1]
        if a < p_hpa < b:
            f = (math.log(p_hpa) - math.log(a)) / (math.log(b) - math.log(a))
            return table[i] + f * (table[i + 1] - table[i]), 'ln p between Fig. 2 levels【推導】'
    raise ValueError(p_hpa)


def era5_rows():
    rows = {}
    with open(ERA5, newline='') as fh:
        for r in csv.DictReader(fh):
            rows.setdefault(int(r['flight']), []).append(r)
    return rows


def sounding_at(levels, p_pa):
    """(T, u, v, method) of the sounding at pressure p_pa, or (None, reason)."""
    ps = [l['p_pa'] for l in levels]            # decreasing with height
    if p_pa > ps[0]:
        return None, f'below the lowest sounding level ({ps[0] / 100:g} hPa, the surface)'
    if p_pa < ps[-1]:
        return None, f'above the highest sounding level ({ps[-1] / 100:g} hPa, burst)'
    for l in levels:
        if l['p_pa'] == p_pa:
            return (l['t_k'], l['u_ms'], l['v_ms'], 'sounding level'), None
    for a, b in zip(levels, levels[1:]):
        if a['p_pa'] > p_pa > b['p_pa']:
            f = (math.log(p_pa) - math.log(a['p_pa'])) / (math.log(b['p_pa']) - math.log(a['p_pa']))
            if a['u_ms'] is None or b['u_ms'] is None:
                return (a['t_k'] + f * (b['t_k'] - a['t_k']), None, None, 'ln p interpolation【推導】'), None
            return (a['t_k'] + f * (b['t_k'] - a['t_k']), a['u_ms'] + f * (b['u_ms'] - a['u_ms']),
                    a['v_ms'] + f * (b['v_ms'] - a['v_ms']), 'ln p interpolation【推導】'), None
    raise ValueError(p_pa)


def band(ratio):
    a = abs(ratio)
    return 1 if a <= 1 else 2 if a <= 2 else 3 if a <= 3 else 4


def compute():
    era = era5_rows()
    snd = json.load(open(SOUNDINGS))
    flights = []
    totals = {k: [0, 0, 0, 0] for k in ('t', 'u', 'v', 'rho')}
    for f in ERA5_FLIGHTS:
        s = [x for x in snd['soundings'] if x['flight'] == f]
        assert len(s) == 1, f
        s = s[0]
        rows = era[f]
        times = sorted({r['valid_time_utc'] for r in rows})
        assert len(times) == 2, (f, times)
        ta, tb = minutes(times[0]), minutes(times[1])
        tr = release_stamp(s)
        if ta <= tr <= tb:
            w, gap = (tr - ta) / (tb - ta), 0
        elif tr < ta:
            w, gap = 0.0, tr - ta
        else:
            w, gap = 1.0, tr - tb
        a = {int(r['level_hPa']): r for r in rows if r['valid_time_utc'] == times[0]}
        b = {int(r['level_hPa']): r for r in rows if r['valid_time_utc'] == times[1]}
        levels = []
        counts = {k: [0, 0, 0, 0] for k in totals}
        for lev in sorted(a, reverse=True):
            def blend(key):
                return float(a[lev][key]) + w * (float(b[lev][key]) - float(a[lev][key]))
            p_pa = lev * 100.0
            te, ue, ve = blend('t_K'), blend('u_ms'), blend('v_ms')
            rec = {'level_hPa': lev, 'era5': {'t_K': te, 'u_ms': ue, 'v_ms': ve, 'rho_kgm3': dry_density(p_pa, te)}}
            got, reason = sounding_at(s['levels'], p_pa)
            if got is None:
                rec['missing'] = reason
                levels.append(rec)
                continue
            ts, us, vs, method = got
            st, st_src = sigma_at(lev, SIGMA_T)
            su, _ = sigma_at(lev, SIGMA_U)
            rec['sounding'] = {'t_K': ts, 'u_ms': us, 'v_ms': vs, 'rho_kgm3': dry_density(p_pa, ts), 'method': method}
            d = {'t_K': te - ts, 'rho_rel': ts / te - 1.0}
            if us is None:
                rec['wind_missing'] = 'sounding has no wind at the bracketing levels'
            else:
                d['u_ms'] = ue - us
                d['v_ms'] = ve - vs
            rec['difference'] = d
            rec['sigma_source'] = st_src
            if st is not None:
                rec['sigma'] = {'t_K': st, 'uv_ms': su, 'rho_rel': st / ts}
                r = {'t': d['t_K'] / st, 'rho': d['rho_rel'] / (st / ts)}
                if 'u_ms' in d:
                    r['u'] = d['u_ms'] / su
                    r['v'] = d['v_ms'] / su
                rec['n_sigma'] = r
                for k, x in r.items():
                    counts[k][band(x) - 1] += 1
                    totals[k][band(x) - 1] += 1
            levels.append(rec)
        flights.append({
            'flight': f,
            'flag': ERA5T_FLAG if f in ERA5T_FLIGHTS else ERA5_FLAG,
            'era5_analyses_utc': times,
            'sounding_nominal_utc': s['nominal_utc'],
            'sounding_release_hhmm_utc': s['release_hhmm_utc'],
            'era5_time_weight': w,
            'time_gap_min': gap,
            'counts_within_1_2_3_sigma_and_beyond': counts,
            'levels': levels,
        })
    f15 = [x for x in snd['soundings'] if x['flight'] == 15]
    return {
        'what': 'C105 (Duet D-106): ERA5 flight-day profiles against the IGRA radiosonde (USM00072250) of the same day, '
                'per ERA5 pressure level: temperature, wind components and dry-air density. Report only.',
        'tool': 'tools/c105_era5_vs_sounding.py',
        'inputs': ['data/reference/era5/flight_day_profiles.csv', 'data/reference/flight_day_soundings/soundings.json'],
        'not_independent': 'ERA5 assimilates this station\'s soundings, so this is a consistency check, not an '
                           'independent one (D-86 review 1 R1).',
        'difference_sign': 'ERA5 minus sounding; rho_rel = rho_era5 / rho_sounding - 1 at the same pressure',
        'threshold': {
            'source': 'B. Ingleby, Diagnostics of radiosonde uncertainties, ECMWF Technical Memorandum 926, May 2025, '
                      'Fig. 2 (a), (b), p. 7, dashed Stdev(FG departures), global Vaisala, Nov 2016 - Feb 2017; '
                      'https://www.ecmwf.int/sites/default/files/elibrary/052025/81661-diagnostics-of-radiosonde-uncertainties.pdf; '
                      'PDF SHA-256 74b8f08993cc9f9d7ad2d1b6b57d46da4b11c160e7a8eda3a6e70f341dc286a7; CC BY 4.0',
            'flags': '【推導】 digitized ±0.01; 【類比】 operational IFS 2016/17 O-B, not ERA5 analysis fit',
            'envelope': f'|difference| <= {K_ENVELOPE} sigma; meridional wind uses the zonal sigma; '
                        'density 3 sigma_T / T_sounding【推導】',
            'levels_hPa': STD_LEVELS, 'sigma_t_K': SIGMA_T, 'sigma_uv_ms': SIGMA_U,
        },
        'counts_within_1_2_3_sigma_and_beyond': totals,
        'flights': flights,
        'flight15': {'missing': 'no ERA5 profile: Flight 15 has no public liftoff clock time (D-86 NO_LIFTOFF_FLAG); '
                                'its IGRA soundings are its profile, nothing to compare with',
                     'flag': NO_LIFTOFF_FLAG, 'soundings_nominal_utc': [x['nominal_utc'] for x in f15]},
    }


def digitize(png):
    from PIL import Image  # noqa: only for --digitize
    im = Image.open(png).convert('RGB')
    W, H = im.size
    px = im.load()
    out = {}
    for name, c in DIGITIZE.items():
        vals = []
        for y in c['y']:
            y = int(round(y))
            xs = []
            for yy in range(y - 2, y + 3):
                for x in range(c['x_range'][0], c['x_range'][1]):
                    r, g, b = px[x, yy]
                    if r < 90 and g < 90 and b < 90:
                        if c['legend_rows'][0] <= yy <= c['legend_rows'][1]:
                            if (c['keep'] == 'x<900' and x >= 900) or (c['keep'] == 'x>820' and x <= 820):
                                continue
                        xs.append(x)
            xs.sort()
            n = len(xs)
            med = xs[n // 2] if n % 2 else (xs[n // 2 - 1] + xs[n // 2]) / 2
            vals.append(round((med - c['x0']) / c['px_per_unit'], 3))
        out[name] = vals
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--write', action='store_true')
    ap.add_argument('--digitize')
    a = ap.parse_args()
    if a.digitize:
        got = digitize(a.digitize)
        ok = all(abs(x - y) <= 0.0015 for x, y in zip(got['T'], SIGMA_T)) and \
            all(abs(x - y) <= 0.0015 for x, y in zip(got['U'], SIGMA_U))
        print(json.dumps(got))
        print('ok: digitization matches SIGMA_T and SIGMA_U' if ok else 'DIFFERS from SIGMA_T / SIGMA_U')
        return 0 if ok else 1
    rep = compute()
    text = json.dumps(rep, ensure_ascii=False, indent=1) + '\n'
    if a.write:
        open(OUT, 'w').write(text)
        print('wrote', OUT)
        return 0
    old = open(OUT).read() if os.path.exists(OUT) else ''
    if old == text:
        print('ok: matches the committed report')
        return 0
    print('DIFFERS from the committed report')
    return 1


if __name__ == '__main__':
    sys.exit(main())
