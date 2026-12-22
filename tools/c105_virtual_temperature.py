"""C105 / C98 (Duet D-105): water vapour in the flight-day truth atmosphere.

Usage:
  python3 -I tools/c105_virtual_temperature.py --zip PATH           recompute and compare with the committed report
  python3 -I tools/c105_virtual_temperature.py --zip PATH --write   recompute and overwrite it

Standard library only. Writes data/reports/c105_virtual_temperature.json:

* Flight 15 (IGRA radiosonde, data/reference/flight_day_soundings/
  soundings.json, both soundings): the mixing ratio w of every kept level,
  from the dewpoint depression DPDP of the same level record (IGRA v2 record
  format, columns 35-39, tenths of degC). Dewpoint TD = T - DPDP [K];
  vapour pressure from NASA/TM-2008-215633 eq. (6.3), p. 6-4 (PDF p. 340):
      log10 e = -2949.1/TD - 5.028 log10 TD + 23.832     (e in mb = hPa)
  mixing ratio from eq. (6.5), same page:
      r = 621.97 e / (p - e)                              (g/kg; w = r/1000)
  A level with no DPDP gets w linear in geopotential height between the
  nearest levels that have one; above the highest such level w = 0 (dry)
  【推導】. The raw text of each sounding is pinned by the raw_sha256 of
  soundings.json (tools/c105_flight_soundings.py), checked here.
* Flights 7 - 14 (ERA5, data/reference/era5/flight_day_profiles.csv): w =
  q / (1 - q) of every level of both analyses.

For each profile it reports the largest relative density change of the
virtual temperature, (rho_dry - rho_moist) / rho_dry = 1 - (1 + w)/(1 + w/eps),
the exact form of the definition of TM-2008-215633 eq. (3.1), p. 3-4, with
eps = 0.62197 from the coefficient of eq. (6.5), p. 6-4 (D-105 review 1), where it occurs, and the w at the top of
the humidity (the dry-air edge). Report only.

Source of the zip: NOAA NCEI IGRA v2.2, station USM00072250, doi:10.7289/V5X63K0Q,
https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/access/data-por/USM00072250-data.txt.zip
(the zip is rewritten daily; read 2026-12-20 with SHA-256
cc6f80a789bdb7f1789be4f5d6a8e2db8d6ca1c17efa8e57f9f08b8f927d7789).
"""
import argparse
import csv
import hashlib
import io
import json
import math
import os
import sys
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, 'data', 'reports', 'c105_virtual_temperature.json')
SOUNDINGS = os.path.join(ROOT, 'data', 'reference', 'flight_day_soundings', 'soundings.json')
ERA5 = os.path.join(ROOT, 'data', 'reference', 'era5', 'flight_day_profiles.csv')
KELVIN = 273.15
MISSING = {-9999, -8888}
A63, B63, C63 = 2949.1, 5.028, 23.832  # eq. (6.3)
K65 = 621.97                          # eq. (6.5)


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


def vapour_pressure_hpa(td):
    return 10.0 ** (-A63 / td - B63 * math.log10(td) + C63)


def mixing_ratio(p_hpa, e_hpa):
    return K65 * e_hpa / (p_hpa - e_hpa) / 1000.0


def rel_change(w):
    eps = K65 / 1000.0
    return 1.0 - (1.0 + w) / (1.0 + w / eps)


def r9(x):
    return None if x is None else float(f'{x:.9g}')


def flight15(text, entries):
    want = {}
    for e in entries:
        if e['flight'] != 15:
            continue
        d, h = e['nominal_utc'][:10], int(e['nominal_utc'][11:13])
        want[(int(d[:4]), int(d[5:7]), int(d[8:10]), h)] = e
    out = []
    for hd, lines in soundings(text):
        if field(hd, 2, 12).strip() != 'USM00072250':
            continue
        key = (ival(field(hd, 14, 17)), ival(field(hd, 19, 20)), ival(field(hd, 22, 23)), ival(field(hd, 25, 26)))
        if key not in want:
            continue
        e = want[key]
        raw = ''.join(x + '\n' for x in [hd] + lines)
        if hashlib.sha256(raw.encode()).hexdigest() != e['raw_sha256']:
            sys.exit(f"sounding {e['nominal_utc']}: raw text differs from soundings.json")
        rows = []
        for ln in lines:
            p, z, t = ival(field(ln, 10, 15)), ival(field(ln, 17, 21)), ival(field(ln, 23, 27))
            if p in MISSING or z in MISSING or t in MISSING:
                continue
            dp = ival(field(ln, 35, 39))
            rows.append({'p_pa': p, 'zh_m': z, 't_k': round(t / 10.0 + KELVIN, 2), 'dpdp_k': None if dp in MISSING else dp / 10.0})
        rows.sort(key=lambda r: r['zh_m'])
        kept = [(l['p_pa'], l['zh_m'], l['t_k']) for l in e['levels']]
        if [(r['p_pa'], r['zh_m'], r['t_k']) for r in rows] != kept:
            sys.exit(f"sounding {e['nominal_utc']}: levels differ from soundings.json")
        meas = [i for i, r in enumerate(rows) if r['dpdp_k'] is not None]
        for i, r in enumerate(rows):
            if r['dpdp_k'] is not None:
                td = r['t_k'] - r['dpdp_k']
                e_h = vapour_pressure_hpa(td)
                r.update(td_k=round(td, 2), e_hpa=r9(e_h), w=r9(mixing_ratio(r['p_pa'] / 100.0, e_h)), w_source='dewpoint')
        top = meas[-1] if meas else -1
        for i, r in enumerate(rows):
            if r['dpdp_k'] is not None:
                continue
            r.update(td_k=None, e_hpa=None)
            if i > top:
                r.update(w=0.0, w_source='dry above the highest dewpoint')
            else:
                lo = max(j for j in meas if j < i) if any(j < i for j in meas) else None
                hi = min(j for j in meas if j > i)
                if lo is None:
                    r.update(w=rows[hi]['w'], w_source='below the lowest dewpoint: that level')
                else:
                    a, b = rows[lo], rows[hi]
                    f = (r['zh_m'] - a['zh_m']) / (b['zh_m'] - a['zh_m'])
                    r.update(w=r9(a['w'] + f * (b['w'] - a['w'])), w_source='interpolated in height')
        best = max(range(len(rows)), key=lambda i: rel_change(rows[i]['w']))
        out.append({
            'nominal_utc': e['nominal_utc'],
            'raw_sha256': e['raw_sha256'],
            'n_levels': len(rows),
            'n_dewpoint': len(meas),
            'highest_dewpoint_p_pa': rows[top]['p_pa'] if meas else None,
            'w_at_highest_dewpoint': rows[top]['w'] if meas else None,
            'dry_edge_rel_density_change': r9(rel_change(rows[top]['w'])) if meas else None,
            'max_rel_density_change': r9(rel_change(rows[best]['w'])),
            'at_p_pa': rows[best]['p_pa'],
            'levels': rows,
        })
    if len(out) != len(want):
        sys.exit('a Flight 15 sounding is missing from the zip')
    return sorted(out, key=lambda s: s['nominal_utc'])


def era5():
    by = {}
    with open(ERA5, newline='') as f:
        for r in csv.DictReader(f):
            by.setdefault((int(r['flight']), r['valid_time_utc']), []).append(r)
    out = []
    for (fl, vt), rows in sorted(by.items()):
        rows.sort(key=lambda r: float(r['zh_m']))
        ws = [float(r['q_kgkg']) / (1.0 - float(r['q_kgkg'])) for r in rows]
        i = max(range(len(ws)), key=lambda k: ws[k])
        out.append({
            'flight': fl,
            'valid_time_utc': vt,
            'n_levels': len(rows),
            'max_rel_density_change': r9(rel_change(ws[i])),
            'at_level_hpa': int(rows[i]['level_hPa']),
            'w_top': r9(ws[-1]),
            'top_rel_density_change': r9(rel_change(ws[-1])),
        })
    return out


def build(text):
    entries = json.load(open(SOUNDINGS))['soundings']
    return {
        'note': ('C105 / C98 (Duet D-105), report only: relative density change of the virtual temperature, '
                 '(rho_dry - rho_moist)/rho_dry = 1 - (1 + w)/(1 + w/eps), exact form of NASA/TM-2008-215633 eq. (3.1) p. 3-4, eps = 0.62197 from eq. (6.5) p. 6-4; Flight 15 w from '
                 'the IGRA dewpoint with eqs. (6.3), (6.5) p. 6-4; Flights 7-14 w = q/(1 - q) from ERA5 specific humidity. '
                 'Generated by tools/c105_virtual_temperature.py; do not edit.'),
        'era5': era5(),
        'flight15_igra': flight15(text, entries),
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--zip', required=True)
    ap.add_argument('--write', action='store_true')
    a = ap.parse_args()
    z = zipfile.ZipFile(a.zip)
    text = z.read('USM00072250-data.txt').decode('ascii')
    rep = build(text)
    s = json.dumps(rep, indent=1, ensure_ascii=False) + '\n'
    if a.write:
        open(OUT, 'w').write(s)
        print('wrote', OUT)
    else:
        old = open(OUT).read() if os.path.exists(OUT) else ''
        print('report matches' if old == s else 'report differs')
        sys.exit(0 if old == s else 1)


if __name__ == '__main__':
    main()
