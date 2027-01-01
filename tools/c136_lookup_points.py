"""2,000 fixed points of the belly range table read with `lookup` and `flags` of tools/c107_belly_body_range.py, for the check of the Rust reading (C136 part 1, check 6).

    python3 tools/c136_lookup_points.py            writes data/reference/c136/lookup_points.json
    python3 tools/c136_lookup_points.py --check    checks the stored file
"""
import json
import pathlib
import sys

import numpy as np

import c107_belly_body_range as belly

TARGET = pathlib.Path(__file__).resolve().parents[1] / 'data/reference/c136/lookup_points.json'
SEED, COUNT = 136, 2000
# borders of the flags and nodes of the table, asked for exactly
EXACT = ((1.2, 60.0), (1.2, 62.5), (1.2000001, 60.0), (0.4, 90.0), (0.3999, 90.0), (5.0, 30.0), (0.2, 90.0), (0.65, 60.0))


def build():
    record, rng = json.loads(belly.TARGET.read_text()), np.random.default_rng(SEED)
    machs, alphas = rng.uniform(belly.MACHS[0], belly.MACHS[-1], COUNT), rng.uniform(belly.ALPHAS[0], belly.ALPHAS[-1], COUNT)
    names = list(belly.REGIMES)
    points = [*((m, a, r) for m, a in EXACT for r in range(3)), *((float(m), float(a), i % 3) for i, (m, a) in enumerate(zip(machs, alphas)))]
    rows = []
    for mach, alpha, regime in points:
        found = belly.lookup(record, mach, alpha, names[regime])
        rows.append([mach, alpha, regime, *found['values'], 'report_only' in found['flags'], 'no_measurement' in found['flags']])
    return {'note': 'only a check of the program: the table read by the Python tool', 'columns': ['mach', 'alpha', 'regime', *belly.COLUMNS[2:8], 'report_only', 'no_measurement'], 'rows': rows}


if __name__ == '__main__':
    made = build()
    text = json.dumps({k: v for k, v in made.items() if k != 'rows'}, indent=1)[:-2] + ',\n "rows": [\n' + ',\n'.join(json.dumps(r) for r in made['rows']) + '\n ]\n}\n'
    if sys.argv[1:] == ['--check']:
        raise SystemExit(0 if TARGET.read_text() == text else 'the stored file is not what the program gives')
    TARGET.write_text(text)
