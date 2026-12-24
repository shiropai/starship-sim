"""Rehearsal of c107_belly_body with made-up points only: python3 -B tools/c107_belly_body_rehearsal.py"""
import math

import c107_belly_body as body

MACHS = {'V': (0.4, 0.6, 0.8, 0.9, 1.2, 1.96, 2.74, 3.48, 4.45), 'V2': (0.4, 0.6, 0.8, 1.0, 1.2, 2.0, 3.5), 'X': (2.37, 2.98, 3.90), 'K': (0.6, 0.9, 1.2, 2.0)}
SHAPE = {'V': 'V clean', 'V2': 'V2', 'X': 'X 1+3', 'K': 'K N1C1'}
RE = {'V': 4.2e5, 'V2': 5e6, 'X': 1e6, 'K': 4e5}
LOW, SUPERSONIC = body.MACH_BANDS[0], body.MACH_BANDS[2]
STEEP = body.ALPHA_BANDS[1]


def points(group, factor=lambda i: 1.0, end=1, move=0.0, re=None, sigma=0.03):
    """Points on one end of the formula times `factor`, centre moved by `move`."""
    out = []
    for mach in MACHS[group]:
        for i, alpha in enumerate((35.0, 45.0, 55.0, 65.0, 80.0, 90.0)):
            pair, stations = body.calculated(SHAPE[group], mach, alpha, re or RE[group])
            out.append({'group': group, 'shape': SHAPE[group], 'mach': mach, 'alpha': alpha, 're': re or RE[group], 'cn': pair[end] * factor(i), 'sigma': sigma,
                        'x': stations[end] + move})
    return out


def everything(**how):
    return [p for g in MACHS for p in points(g, **how)]


def refuses(point):
    try:
        body.analyse([point])
    except ValueError:
        return True
    return False


def cases():
    release = lambda found: body.released(body.analyse(found))
    exact = release(everything())
    yield 'on the formula: every cell usable, ratios 1', all(v['verdict'] == 'usable' and all(abs(q - 1) < 1e-9 for q in v['ratios']) for v in exact.values())
    yield 'sources: SRB is one shape', exact[SUPERSONIC, STEEP]['sources'] == ['K', 'SRB', 'X'] or exact[SUPERSONIC, STEEP]['sources'] == ['SRB', 'X']
    yield 'whole set 1.5 times: stop', all(v['verdict'] == 'stop' for v in release(everything(factor=lambda i: 1.5)).values())
    yield 'whole set 2.5 times: unusable', all(v['verdict'] == 'unusable' for v in release(everything(factor=lambda i: 2.5)).values())
    spread = release(points('V2', factor=lambda i: 1.25 if i % 2 else 1.0))
    yield 'points that disagree: range keeps both', abs(spread[LOW, STEEP]['ratios'][1] - 1.25) < 1e-9
    yield 'opposite errors do not hide a stop', release(points('V2', factor=lambda i: 1.9))[LOW, STEEP]['verdict'] == 'stop'
    yield 'centre moved .05: stop', all(v['verdict'] == 'stop' for v in release(everything(move=0.05)).values())
    yield 'centre moved .15: unusable', all(v['verdict'] == 'unusable' for v in release(everything(move=0.15)).values())
    low = points('V2', factor=lambda i: 1.9, re=1e6)
    mixed = body.analyse(points('V2') + low)
    yield 'low Reynolds numbers set no range', body.released(mixed)[LOW, STEEP]['ratios'][1] < 1 + 1e-9 and mixed['V2 low Re', LOW, STEEP]['report_only']
    yield 'one stopped report closes the cell', release(points('V2') + points('X', factor=lambda i: 1.5))[SUPERSONIC, STEEP]['stopped_by'] == ['X']
    yield 'two points: nothing to compare', release(points('X')[4:6])[SUPERSONIC, STEEP]['verdict'] == 'nothing to compare'
    yield 'refused: 95 deg, Mach .3, Mach 5.5, other report', all(refuses({**points('V')[0], **bad}) for bad in ({'alpha': 95.0}, {'mach': 0.3}, {'mach': 5.5}, {'group': 'N1'}))
    yield 'crossflow drag: rough end beyond the critical range', body.drag(0.26, math.log10(5e7))[1] == body.ROUGH
    lo, hi = body.drag(0.26, math.log10(1e6))
    yield 'crossflow drag: critical range has both ends', lo <= body.critical_floor() and hi == body.SUBCRITICAL
    joint = max(abs(a - b) for a, b in zip(body.drag(0.4999999, 6.5), body.drag(0.5, 6.5)))
    yield 'crossflow drag: no jump at .5', joint < 1e-5
    axial = [{**p, 'ca_zero': 0.5, 'ca': 0.5 * math.cos(math.radians(p['alpha']))**2 + 0.02, 'sigma_ca': 0.01} for p in points('V')]
    yield 'axial force: difference listed', all(abs(d - 0.02) < 1e-9 for v in body.analyse(axial, body.axial_row).values() for d in v['differences'])


if __name__ == '__main__':
    results = list(cases())
    for name, ok in results:
        print('ok  ' if ok else 'NOT ', name)
    raise SystemExit(0 if all(ok for _, ok in results) else 1)
