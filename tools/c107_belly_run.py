"""Compares the points of N1, N2, N3 and O with the method of part 2b, once with each error rule of ruling 76.

    python3 tools/c107_belly_run.py [points.json comparison.json]
"""
import hashlib
import json
import sys
from pathlib import Path

import c107_belly_compare as compare

FOLDER = Path(__file__).resolve().parent.parent / 'data/reference/c107/belly'
RULES = {'assumed': True, 'reading only': False}


def named(key):
    group, mach, alpha = key
    return f'{group} | Mach {mach[0]:g}-{mach[1]:g} | alpha {alpha[0]:g}-{alpha[1]:g}'


def plain(value):
    if isinstance(value, float):
        return None if value != value or abs(value) == float('inf') else round(value, 4)
    if isinstance(value, dict):
        return {k: plain(v) for k, v in value.items()}
    return [plain(v) for v in value] if isinstance(value, (list, tuple)) else value


def run(points):
    record = {}
    for name, assumed in RULES.items():
        marked = compare.with_errors(points, assumed)
        result = compare.analyse(marked)
        rows = [compare.judged(p) for p in marked]
        record[name] = {'groups': {named(k): plain(v) for k, v in result.items()}, 'consequences': plain(compare.consequences(result)),
                        'points': [plain({k: r[k] for k in ('panel', 'mach', 'alpha', 'value', 'sigma', 'pair', 'ratio', 'shift')}) for r in rows]}
    return record


if __name__ == '__main__':
    source, target = map(Path, sys.argv[1:3]) if len(sys.argv) > 2 else (FOLDER / 'points.json', FOLDER / 'comparison.json')
    text = source.read_bytes()
    record = {'ratio': 'measured / calculated', 'points_sha256': hashlib.sha256(text).hexdigest(), **run(json.loads(text))}
    target.write_text(json.dumps(record, indent=1) + '\n')
    for name in RULES:
        print(name, record[name]['consequences'])
        for key, v in record[name]['groups'].items():
            print(' ', key, {k: v.get(k) for k in ('verdict', 'points', 'used', 'inside', 'without_ratio', 'mean', 'whole', 'range', 'shift', 'width')})
