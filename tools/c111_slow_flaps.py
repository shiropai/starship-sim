"""Largest force of a pair of flaps below Mach 0.3, C111 (docs/findings/C111_ascent_control_method.md, section 2: 0 and "upper end of the plate x area").

    python3 tools/c111_slow_flaps.py            writes data/reference/c111/slow_flaps.json
    python3 tools/c111_slow_flaps.py --check    recomputes, compares, and runs the checks

The least is 0 and is not stored. One number for the three flap angles and both planes: a flap that is turned away from the stream carries less than
the plate square to its plane. The influence of the body on the flap is not in it. Nothing measured to compare with.
"""
import json
import sys
from pathlib import Path

import c107_ascent_starship as starship
import c107_plates as plates

TARGET = Path(__file__).resolve().parents[1] / 'data/reference/c111/slow_flaps.json'
MACHS = starship.SLOW_MACHS
ALPHAS = (0.0, *starship.SLOW_ALPHAS)


def largest(which, mach, alpha):
    """C_N of both flaps on 63.6 m2: every measured geometry, each flap alone or mirrored in the body, blown across or along its span."""
    if alpha == 0.0:
        return 0.0
    area = starship.stack('one')['area']
    out = 0.0
    for case in starship.flap_cases(which):
        panels, alone = starship.wing_of(case)['panels'], 2 * case['span'] / (case['chord'] + case['tip'])
        out = max(out, *(plates.plate(a, mach, alpha)[1] * panels / area for a in (alone, 2 * alone, 1 / alone, 1 / (2 * alone))))
    return out


def result():
    return {'note': 'Largest C_N of a pair of flaps on 63.6 m2 below Mach 0.3; the least is 0. Fixed before any trim or margin of C111.',
            'flags': ['nothing measured to compare with', 'flow of the body over the flap left out'], 'mach': list(MACHS), 'angle deg': list(ALPHAS),
            'C_N most': {which: [[round(largest(which, m, a), 4) for a in ALPHAS] for m in MACHS] for which in ('forward', 'aft')}}


def checks(found):
    for which, rows in found['C_N most'].items():
        yield f'{which}: nothing at 0 deg, something at every other angle', all(r[0] == 0.0 and min(r[1:]) > 0.0 for r in rows)
        case = max(starship.wing_of(c)['panels'] for c in starship.flap_cases(which))
        yield f'{which}: at 90 deg no more than an endless plate (2.1) and no less than a disc (1.1) on the area', all(1.1 < r[-1] * 63.617 / case < 2.1 for r in rows)
    yield 'the larger flaps carry more', all(a[-1] > f[-1] for f, a in zip(found['C_N most']['forward'], found['C_N most']['aft']))


if __name__ == '__main__':
    record = result()
    outcome = [(n, bool(ok)) for n, ok in checks(record)]
    print('\n'.join(f"{'ok ' if ok else 'NOT'} {n}" for n, ok in outcome))
    if '--check' in sys.argv:
        assert json.loads(TARGET.read_text()) == record, 'the stored result differs'
    else:
        TARGET.write_text(json.dumps(record, ensure_ascii=False, indent=1) + '\n')
    print(json.dumps(record['C_N most']))
    raise SystemExit(not all(ok for _, ok in outcome))
