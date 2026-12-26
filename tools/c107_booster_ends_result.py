"""The one comparison of the last body method (rules: docs/findings/C107_2c_booster_method.md, section 14.4) with every report.

    python3 tools/c107_booster_ends_result.py [--check]      writes data/reference/c107/booster/ends_result.json
"""
import json
import sys
from pathlib import Path

import c107_booster as booster
import c107_booster_ends as last

FOLDER = Path(__file__).resolve().parents[1] / 'data/reference/c107/booster'
TARGET = FOLDER / 'ends_result.json'


def rounded(value):
    if isinstance(value, float):
        return round(value, 4)
    if isinstance(value, dict):
        return {k if isinstance(k, str) else str(k): rounded(v) for k, v in value.items()}
    return [rounded(v) for v in value] if isinstance(value, (list, tuple)) else value


def keyed(table):
    return {f'{group} {part[0]}-{part[1]}' if isinstance(part, tuple) else f'{group} {part}': v for (group, part), v in table.items()}


def result():
    seen = json.loads((FOLDER / 'points.json').read_text())['body']
    sets = {**{g: seen[g] for g in last.SEEN}, **json.loads((FOLDER / 'ends_points.json').read_text())}
    bands, single, slope = last.judged(sets), last.by_mach(sets), last.slopes(sets)
    return rounded({
        'released': {f'{a}-{b}': v for (a, b), v in last.released(bands, single, slope).items()},
        'largest shift': {f'{a}-{b}': v for (a, b), v in last.largest_shifts(sets).items()},
        'errors': {g: booster.errors_of(g, p) for g, p in sets.items()},
        'by band': keyed(bands), 'by Mach': keyed(single), 'slopes': keyed(slope), 'lowest angle checked': keyed(last.lowest_checked(sets))})


if __name__ == '__main__':
    found = result()
    if '--check' in sys.argv:
        assert json.loads(TARGET.read_text()) == json.loads(json.dumps(found))
        print('same as the stored result')
    else:
        TARGET.write_text(json.dumps(found, indent=1) + '\n')
        for name, part in found.items():
            print('##', name)
            for key, value in part.items():
                print('  ', key, value)
