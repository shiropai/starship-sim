"""The one comparison of the bodies alone at 30 to 90 deg (C107 part 2b, method section 10).

    python3 tools/c107_belly_body_run.py OUT.json [POINTS.json]        the second argument is for the rehearsal with made-up points

Blunt nose X7 at 90 deg: listed, not in the verdict (method, section 4); `with_blunt_nose` says what the verdict of its cells would be with it.
`wide` repeats everything with the upper ends of ruling 70: report only."""
import json
import sys
from pathlib import Path

import c107_belly_body as body
import c107_belly_body_points as readings


def name(key):
    return ' '.join(str(part) if isinstance(part, str) else f'{part[0]:g}-{part[1]:g}' for part in key)


def named(table):
    return {name(k): v for k, v in table.items()}


def short(row):
    keep = ('group', 'shape', 'mach', 'alpha', 're', 'value', 'sigma', 'sigma_small', 'pair', 'inside', 'clear', 'ratio', 'differs', 'x', 'shift')
    return {k: [round(x, 4) for x in row[k]] if isinstance(row[k], tuple) else round(row[k], 4) if isinstance(row[k], float) else row[k] for k in keep if k in row}


def compare(points):
    used, aside = [p for p in points if not readings.report_only(p)], [p for p in points if readings.report_only(p)]
    axial = [p for p in used if 'ca' in p]
    normal = body.analyse(used)
    along = body.analyse_axial(axial)
    return {'normal': named(normal), 'released': named(body.released(normal)), 'axial': named(along), 'released_axial': named(body.released_axial(along)),
            'with_blunt_nose': named(body.released(body.analyse(points))), 'wide': {'normal': named(body.analyse(used, body.wide_row)), 'released': named(body.released(body.analyse(used, body.wide_row)))},
            'blunt_nose_at_90': [short(body.normal_row(p)) for p in aside], 'points': [short(body.normal_row(p)) for p in used]}


if __name__ == '__main__':
    source = Path(sys.argv[2]) if len(sys.argv) > 2 else readings.FOLDER / 'points.json'
    result = compare(json.loads(source.read_text()))
    head = json.dumps({k: v for k, v in result.items() if k != 'points'}, indent=1)
    Path(sys.argv[1]).write_text(head[:-2] + ',\n "points": [\n' + ',\n'.join(json.dumps(r) for r in result['points']) + '\n ]\n}\n')
    for part in ('normal', 'released', 'axial', 'released_axial'):
        print(f'== {part}')
        for key, v in result[part].items():
            print(key, {k: ([round(x, 3) for x in w] if isinstance(w, tuple) else round(w, 3) if isinstance(w, float) else w) for k, w in v.items() if k != 'by_mach'})
