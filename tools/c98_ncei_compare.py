"""C98 (Duet D-09): compare the recomputed monthly means with NCEI's own.

Usage:
  python3 -I tools/c98_ncei_compare.py           recompute and compare with the committed report
  python3 -I tools/c98_ncei_compare.py --write   recompute and overwrite the committed report

Standard library only. Reads two committed files and writes one report:
  * data/atmosphere/starbase/igra_monthly_ncei_usm00072250.txt: NCEI's own
    monthly means for station USM00072250, 2006-2025, unchanged (written by
    tools/c98_igra.py --monthly from the 8 pinned monthly-por zips);
  * data/reports/c98_igra_monthly.json: the same means recomputed from the
    soundings by tools/c98_igra.py;
  * data/reports/c98_ncei_comparison.json: the four rows (one per variable)
    the C98 test reports, the systematic direction of the difference by
    level, the largest differences and the investigation log.

Why this report exists (supervisor review D-09-review-1, 2026-12-11): the
thresholds fixed before the first run (95 % of means within 1 NCEI unit,
median |difference| at most 0.5 unit) are not met. The review asked first
for the cause to be found with the IGRA derived product and the QC flags
(option c); only if no rule reproduces NCEI's means exactly does the test
report the comparison instead of failing on it (option b), with the flag
UNEXPLAINED below. Option c did not find such a rule (INVESTIGATION), so
this is option b. The thresholds are unchanged; they are reported as not
met, not relaxed.

Definitions (the same as in tests/checkpoints/C98_starbase_igra.test.ts):
  * difference = recomputed mean - NCEI mean, in NCEI units (ghgt whole m,
    temp tenths degC, uwnd and vwnd tenths m/s);
  * matched = share of NCEI's station-month-level means (both hours) that the
    recomputation also has;
  * within1 = share of the matched means with |difference| <= 1 unit;
  * median = the element floor(n/2) of the sorted |differences|;
  * same_count = share of the matched means built from as many observations
    as NCEI's (NCEI's NUMOBS column);
  * signed median by level: the same element of the sorted signed
    differences, both hours and all months pooled.
"""
import argparse
import collections
import hashlib
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
REF = os.path.join(ROOT, 'data', 'atmosphere', 'starbase', 'igra_monthly_ncei_usm00072250.txt')
MINE = os.path.join(ROOT, 'data', 'reports', 'c98_igra_monthly.json')
OUT = os.path.join(ROOT, 'data', 'reports', 'c98_ncei_comparison.json')
VARS = ('ghgt', 'temp', 'uwnd', 'vwnd')
UNITS = {'ghgt': 'm', 'temp': '0.1 degC', 'uwnd': '0.1 m/s', 'vwnd': '0.1 m/s'}

UNEXPLAINED = '未解釋的系統差'

# Derived product used in step 4 of the investigation (not committed, not
# needed to run this tool or the test).
DERIVED_URL = 'https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/access/derived-por/USM00072250-drvd.txt.zip'
DERIVED_SHA256 = 'ab935c232a6d7be59377f63c5d1b63a90c9c50749132af81263fbbf87dc37cec'
DERIVED_BYTES = 169843729

# What was tried, in order. Numbers are from exploration scripts run on
# 2026-12-12 against the pinned data-por file (tools/c98_igra.py ZIP_SHA256)
# and the derived-por file above; "exact" = |difference| <= 0.5 unit,
# "count" = same number of observations as NCEI, both over all four
# variables unless named.
INVESTIGATION = [
    {
        'step': 'NCEI rule as documented',
        'source': 'IGRA 2 product description supplement (igra2-product-description-supplement.pdf, NCEI), p. 81, section 4.1.2: '
                  'values within 2 hours of the nominal time; if more than one value on a date and time, the one closest to the nominal hour, '
                  'the earlier one if two are equally close; a mean needs at least 10 values; ghgt and temp averaged as in the sounding files; '
                  'u = -V sin D, v = -V cos D. https://www.ncei.noaa.gov/data/integrated-global-radiosonde-archive/doc/',
        'tried': 'release time within 120 min of 00 or 12 UTC, with and without per-date de-duplication (closest, earlier on a tie), '
                 'month keyed by the header date or by the nominal date',
        'result': 'count 0.9998 (no de-duplication) and 0.9918 (with); exact 0.2265 and 0.226; within 1 unit 0.399. '
                  'The selection reproduces NCEI\'s observation counts; the values do not.',
    },
    {
        'step': 'QC flags (igra2-data-format.txt, GPH flag column 22, TEMP flag column 28)',
        'tried': 'accept only flag A; only flag B; only A or B (blank = not checked left out)',
        'result': 'A only: coverage 0.4997, exact 0.158. B only and A or B: coverage 0.9855, exact 0.215. '
                  'Every restriction agrees worse than accepting blank, A and B.',
    },
    {
        'step': 'IGRA derived product',
        'source': f'{DERIVED_URL}, downloaded 2026-12-12, {DERIVED_BYTES} bytes, SHA-256 {DERIVED_SHA256}; '
                  'format igra2-derived-format.txt (same doc directory)',
        'tried': 'the same selection applied to the derived sounding values: reported height REPGPH, calculated height CALCGPH, '
                 'temperature (tenths K - 2731.5), UWND, VWND',
        'result': 'REPGPH count 0.692, exact 0.237, within 1 unit 0.382; CALCGPH 0.692 / 0.208 / 0.343; temperature 0.717 / 0.260 / 0.457; '
                  'u 0.692 / 0.146 / 0.273; v 0.692 / 0.133 / 0.260. The derived product matches NCEI\'s counts far worse than the '
                  'sounding file, so NCEI\'s monthly means are not computed from it.',
    },
    {
        'step': 'By year',
        'tried': 'exact share for each year 2006-2025 with the documented rule',
        'result': 'between 0.204 and 0.247 in every year, with no trend; counts agree in every year (0.998-1.000). '
                  'A revision of recent soundings only would show as a trend; there is none.',
    },
    {
        'step': 'Month boundary',
        'tried': 'the largest difference, u at 7 hPa, 00 UTC, January 2023: recomputed 39.9 against NCEI -46 (0.1 m/s), '
                 'both from 10 observations; checked whether keying 00 UTC soundings by their release date (23 UTC the day before) '
                 'could explain it',
        'result': 'no: the 1 February 2023 00 UTC sounding (released 23:11 on 31 January) has no 7 hPa level, so moving soundings '
                  'across the month boundary cannot reproduce NCEI\'s value with the same count.',
    },
]

CONCLUSION = (
    'No rule tried reproduces NCEI\'s monthly means exactly. The documented selection reproduces NCEI\'s observation counts '
    '(99.98 %) but not the values, so NCEI averaged different values for the same soundings. '
    '【推導】 The likeliest cause is that NCEI computed the monthly-por files from an earlier processing state of the soundings than '
    'the data-por file of 2026-11-17; NCEI\'s documentation does not say which state it used, so this is not confirmed. '
    'The differences are 3 to 4 orders of magnitude smaller than a misread column or unit would give, and test 3 (hypsometric '
    'equation, independent of NCEI) confirms the parsing; but an unexplained difference is not a pass. C98 carries the flag '
    f'{UNEXPLAINED} when ticked (D-09-review-1).'
)


def sha256_text(s):
    return hashlib.sha256(s.encode()).hexdigest()


def read_ncei(text):
    ncei = {}
    for line in text.split('\n'):
        if not line:
            continue
        v, hh = line.split(' ')[:2]
        rec = line[len(v) + len(hh) + 2:]
        if rec[0:11] != 'USM00072250':
            raise SystemExit(f'unexpected station in {line!r}')
        year = rec[12:16].strip()
        month = rec[17:19].strip().zfill(2)
        level = int(rec[20:24])
        ncei[f'{v}|{hh}|{year}|{month}|{level}'] = (int(rec[25:31]), int(rec[31:].split()[0]))
    return ncei


def mid(sorted_x):
    return sorted_x[len(sorted_x) // 2]


def build():
    with open(REF, encoding='ascii') as f:
        ref_text = f.read()
    with open(MINE, encoding='utf-8') as f:
        mine = json.load(f)
    with open(os.path.abspath(__file__), encoding='utf-8') as f:
        tool_sha = sha256_text(f.read())
    ncei = read_ncei(ref_text)
    rows = {}
    by_level = {}
    largest = []
    for v in VARS:
        keys = [k for k in ncei if k.startswith(v + '|')]
        absd, same = [], 0
        lev = collections.defaultdict(list)
        for k in keys:
            if k not in mine['means']:
                continue
            m, n = mine['means'][k]
            val, num = ncei[k]
            d = m - val
            absd.append(abs(d))
            same += n == num
            lev[int(k.split('|')[4])].append(d)
            largest.append((abs(d), k, m, n, val, num))
        absd.sort()
        rows[v] = {
            'unit': UNITS[v],
            'ncei_means': len(keys),
            'matched': len(absd) / len(keys),
            'within1': sum(1 for x in absd if x <= 1) / len(absd),
            'median_abs': mid(absd),
            'max_abs': absd[-1],
            'same_count': same / len(absd),
            'threshold_met': {
                'matched >= 0.95': len(absd) / len(keys) >= 0.95,
                'within1 >= 0.95': sum(1 for x in absd if x <= 1) / len(absd) >= 0.95,
                'median_abs <= 0.5': mid(absd) <= 0.5,
            },
        }
        by_level[v] = {str(l): mid(sorted(lev[l])) for l in sorted(lev, reverse=True)}
    largest.sort(key=lambda e: (-e[0], e[1]))
    return {
        'meta': {
            'checkpoint': 'C98', 'dispatch': 'Duet D-09', 'generator': 'tools/c98_ncei_compare.py',
            'generator_sha256': tool_sha,
            'ruling': 'docs/duet-review/D-09-review-1.md (2026-12-11): thresholds unchanged; (c) did not find an exact rule, so (b)',
            'flag': UNEXPLAINED,
            'ncei_reference_sha256': sha256_text(ref_text),
            'recomputed_generator_sha256': mine['meta']['generator_sha256'],
            'difference': 'recomputed mean - NCEI mean, NCEI units',
            'level_key': 'hPa; 9999 = surface',
        },
        'rows': rows,
        'signed_median_by_level': by_level,
        'largest': [
            {'key': k, 'recomputed': [m, n], 'ncei': [val, num]} for _, k, m, n, val, num in largest[:10]
        ],
        'investigation': INVESTIGATION,
        'derived_product': {'url': DERIVED_URL, 'accessed': '2026-12-12', 'bytes': DERIVED_BYTES, 'sha256': DERIVED_SHA256},
        'conclusion': CONCLUSION,
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--write', action='store_true')
    args = ap.parse_args()
    text = json.dumps(build(), indent=1, ensure_ascii=False) + '\n'
    if args.write:
        with open(OUT, 'w', encoding='utf-8') as f:
            f.write(text)
        print(f'wrote {os.path.relpath(OUT, ROOT)}')
        return
    with open(OUT, encoding='utf-8') as f:
        if f.read() != text:
            print(f'{os.path.relpath(OUT, ROOT)} does not follow from the committed files and this tool', file=sys.stderr)
            sys.exit(1)
    print('ok')


if __name__ == '__main__':
    main()
