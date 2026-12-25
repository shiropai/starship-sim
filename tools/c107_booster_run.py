"""Compares the readings of V, W, X and G1 to G4 with the method of part 2c.

    python3 tools/c107_booster_run.py [points.json comparison.json]
"""
import hashlib
import json
import sys
from pathlib import Path

import c107_booster as booster
import c107_booster_shapes as shapes

FOLDER = Path(__file__).resolve().parent.parent / 'data/reference/c107/booster'


def named(key):
    return ' | '.join(str(k) if not isinstance(k, tuple) else '-'.join(f'{v:g}' for v in k) for k in key) if isinstance(key, tuple) else str(key)


def plain(value):
    if isinstance(value, float):
        return None if value != value or abs(value) == float('inf') else round(value, 4)
    if isinstance(value, dict):
        return {named(k): plain(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [plain(v) for v in value]
    return value if value is None or isinstance(value, (str, int, bool)) else plain(float(value))


def run(readings):
    body = readings['body']
    results = booster.body_results(body)
    record = {'body': {'errors': {g: booster.errors_of(g, p) for g, p in body.items()}, 'verdicts': results, 'support': booster.body_support(results)},
              'axial': booster.axial(body), 'fins': {}}
    for with_body in (True, False):
        stations, broken, notes = {}, [], {}
        for group, points in readings['fins'].items():
            cells, bad, extra = booster.fin_station(group, points, with_body)
            stations.update(cells)
            broken += [{'group': group, **p} for p in bad]
            notes[group] = extra
        table = {f'{mach:g} | {low:g}-{high:g}': booster.fin_range(stations, mach, (low + high) / 2, readings['G4']['dip'])
                 for mach in (0.5, 0.65, 0.8, 0.85, 0.9, 0.95, 1.0, 1.1, 1.2, 1.6, 2.0, 2.25, 2.5) for low, high in booster.FIN_ANGLES}
        record['fins'][f'upwash {with_body}'] = {'stations': stations, 'broken': broken, 'notes': notes, 'booster': table}
    record['fins']['frame factor of the booster'] = {m: booster.frame_factor(shapes.BOOSTER_FINS['main'], m) for m in (0.5, 0.9, 1.2, 2.0, 2.5)}
    return plain(record)


if __name__ == '__main__':
    source, target = map(Path, sys.argv[1:3]) if len(sys.argv) > 2 else (FOLDER / 'points.json', FOLDER / 'comparison.json')
    text = source.read_bytes()
    record = {'ratio': 'measured / calculated', 'points_sha256': hashlib.sha256(text).hexdigest(), **run(json.loads(text))}
    target.write_text(json.dumps(record, indent=1, ensure_ascii=False) + '\n')
    print(f'written {target}')
